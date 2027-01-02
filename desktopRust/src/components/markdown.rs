/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */
//! Markdown as the notes of a release bring it, drawn as com.mikepenz' renderer draws it for App.kt:1157: headings,
//! paragraphs, lists, quotes, code and rules. Pictures and HTML show nothing there either.

use super::{
    Follow,
    description::{DescriptionView, Mark, addresses},
    text::Text,
};
use crate::theme::{Theme, metrics::MEDIA_CARD_RADIUS, typography::Role};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use pulldown_cmark::{
    CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeWithOffset,
};
use std::rc::Rc;

// MarkdownPadding.kt
const BLOCK: f32 = 2.;
const LIST: f32 = 4.;
const ITEM: f32 = 4.;
const INDENT: f32 = 8.;
const BULLET: &str = "• ";

#[derive(Clone, Debug, Default, PartialEq)]
struct Line {
    text: String,
    marks: Vec<Mark>,
}

impl Line {
    fn push(&mut self, text: &str, mark: &Mark) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        self.marks.push(Mark {
            bytes: start..self.text.len(),
            ..mark.clone()
        });
    }

    /// Text in which an address is a link by itself.
    fn push_linking(&mut self, text: &str, mark: &Mark) {
        let mut from = 0;
        for found in addresses(text) {
            self.push(&text[from..found.start], mark);
            let link = Mark {
                to: Some(text[found.clone()].to_owned().into()),
                ..mark.clone()
            };
            self.push(&text[found.clone()], &link);
            from = found.end;
        }
        self.push(&text[from..], mark);
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Block {
    Heading(u8, Line),
    Paragraph(Line),
    /// The number of its first item, when they are numbered.
    List(Option<u64>, Vec<Vec<Block>>),
    Quote(Vec<Block>),
    Code(String),
    Rule,
}

/// The blocks of `source`, each with the room over it: the renderer puts 2 before every node, and the end of a line
/// and an empty one are nodes too.
fn blocks(source: &str) -> Vec<(f32, Block)> {
    /// What is open around the text being read.
    enum Open {
        Root(Vec<(f32, Block)>),
        List(Option<u64>, Vec<Vec<Block>>),
        Item(Vec<Block>),
        Quote(Vec<Block>),
    }
    let mut open = vec![Open::Root(Vec::new())];
    let mut line = Line::default();
    let mut mark = Mark::default();
    let (mut bold, mut italic) = (0, 0);
    let mut code: Option<String> = None;
    let mut unseen = 0;
    let mut ended = 0;
    let mut started = 0;

    fn put(open: &mut [Open], block: Block, over: f32) {
        match open.last_mut() {
            Some(Open::Root(blocks)) => blocks.push((over, block)),
            Some(Open::Item(blocks) | Open::Quote(blocks)) => blocks.push(block),
            Some(Open::List(..)) | None => {}
        }
    }

    // The parser stops at every `_`, which would cut an address there.
    let events = Parser::new_ext(source, Options::ENABLE_STRIKETHROUGH).into_offset_iter();
    for (event, range) in TextMergeWithOffset::new(events) {
        if open.len() == 1
            && matches!(event, Event::Start(ref tag) if !is_inline(tag))
                | matches!(event, Event::Rule)
        {
            started = range.start;
        }
        // Items without room between them hold their text without a paragraph round it.
        if matches!(event, Event::Start(Tag::List(_)) | Event::End(TagEnd::Item))
            && !line.text.is_empty()
        {
            put(&mut open, Block::Paragraph(std::mem::take(&mut line)), 0.);
        }
        let over = |from: usize| {
            let ends = source[ended.min(from)..from].matches('\n').count();
            BLOCK * (ends + 1) as f32
        };
        let mut done = None;
        match event {
            Event::Start(tag) => match tag {
                Tag::List(first) => open.push(Open::List(first, Vec::new())),
                Tag::Item => open.push(Open::Item(Vec::new())),
                Tag::BlockQuote(_) => open.push(Open::Quote(Vec::new())),
                Tag::CodeBlock(CodeBlockKind::Fenced(_) | CodeBlockKind::Indented) => {
                    code = Some(String::new());
                }
                Tag::Strong => {
                    bold += 1;
                    mark.bold = true;
                }
                Tag::Emphasis => {
                    italic += 1;
                    mark.italic = true;
                }
                Tag::Strikethrough => mark.struck = true,
                Tag::Link { dest_url, .. } => {
                    mark.to = on_the_web(&dest_url).then(|| dest_url.to_string().into())
                }
                Tag::Image { .. } | Tag::HtmlBlock => unseen += 1,
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(level) => {
                    done = Some(Block::Heading(number(level), std::mem::take(&mut line)));
                }
                TagEnd::Paragraph => {
                    let line = std::mem::take(&mut line);
                    done = (!line.text.is_empty()).then_some(Block::Paragraph(line));
                }
                TagEnd::CodeBlock => {
                    let text = code.take().unwrap_or_default();
                    done = Some(Block::Code(text.trim_end_matches('\n').to_owned()));
                }
                TagEnd::List(_) => {
                    if let Some(Open::List(first, items)) = open.pop() {
                        done = Some(Block::List(first, items));
                    }
                }
                TagEnd::Item => {
                    if let Some(Open::Item(blocks)) = open.pop()
                        && let Some(Open::List(_, items)) = open.last_mut()
                    {
                        items.push(blocks);
                    }
                }
                TagEnd::BlockQuote(_) => {
                    if let Some(Open::Quote(blocks)) = open.pop() {
                        done = Some(Block::Quote(blocks));
                    }
                }
                TagEnd::Strong => {
                    bold -= 1;
                    mark.bold = bold > 0;
                }
                TagEnd::Emphasis => {
                    italic -= 1;
                    mark.italic = italic > 0;
                }
                TagEnd::Strikethrough => mark.struck = false,
                TagEnd::Link => mark.to = None,
                TagEnd::Image | TagEnd::HtmlBlock => unseen -= 1,
                _ => {}
            },
            _ if unseen > 0 => {}
            Event::Text(text) => match &mut code {
                Some(code) => code.push_str(&text),
                None if mark.to.is_none() => line.push_linking(&text, &mark),
                None => line.push(&text, &mark),
            },
            Event::Code(text) => {
                let code = Mark {
                    code: true,
                    ..mark.clone()
                };
                line.push(&format!(" {text} "), &code);
            }
            Event::SoftBreak => line.push(" ", &mark),
            Event::HardBreak => line.push("\n", &mark),
            Event::Rule => done = Some(Block::Rule),
            _ => {}
        }
        if let Some(block) = done {
            put(&mut open, block, over(started));
            if open.len() == 1 {
                // The end of its last line is a node of its own.
                ended = range.start + source[range].trim_end().len();
            }
        }
    }
    match open.into_iter().next() {
        Some(Open::Root(blocks)) => blocks,
        _ => Vec::new(),
    }
}

/// What is read here can be written by anybody, and Windows starts whatever a link names.
fn on_the_web(link: &str) -> bool {
    let link = link.to_ascii_lowercase();
    link.starts_with("https://") || link.starts_with("http://")
}

fn is_inline(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
    )
}

fn number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// `source` in a column this wide. Its links are given to `open`.
#[derive(IntoElement)]
pub struct Markdown {
    pub id: SharedString,
    pub source: SharedString,
    pub width: f32,
    /// What its text is written in, and with what, if not in the colour of that.
    pub role: Role,
    pub ink: Option<Hsla>,
    pub open: Follow,
}

/// What every block is drawn with, and how many of them have been, for their ids.
struct Pen<'a> {
    id: SharedString,
    role: Role,
    ink: Option<Hsla>,
    open: Follow,
    theme: Theme,
    rtl: bool,
    drawn: usize,
    window: &'a Window,
}

impl RenderOnce for Markdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let source = self.source.clone();
        // Read once, not on every frame the dialog fades in.
        let blocks = window.use_keyed_state(self.id.clone(), cx, |_, _| {
            (source.clone(), Rc::new(blocks(&source)))
        });
        if blocks.read(cx).0 != self.source {
            let read = Rc::new(self::blocks(&self.source));
            blocks.update(cx, |blocks, _| *blocks = (self.source.clone(), read));
        }
        let blocks = blocks.read(cx).1.clone();
        let mut pen = Pen {
            id: self.id.clone(),
            role: self.role,
            ink: self.ink,
            open: self.open,
            theme: Theme::current(cx),
            rtl: LayoutDirection::global(cx).is_rtl(),
            drawn: 0,
            window,
        };
        div()
            .id(self.id)
            .test_support()
            .w(px(self.width))
            .flex()
            .flex_col()
            .children(
                blocks.iter().map(|(over, block)| {
                    div().pt(px(*over)).child(pen.block(block, self.width, 0))
                }),
            )
    }
}

impl Pen<'_> {
    fn next(&mut self) -> ElementId {
        self.drawn += 1;
        ElementId::NamedInteger(self.id.clone(), self.drawn as u64)
    }

    fn line(&mut self, line: &Line, role: Role, width: f32) -> AnyElement {
        let open = self.open.clone();
        DescriptionView::new(self.next(), line.text.clone(), width)
            .role(role)
            .when_some(self.ink, DescriptionView::color)
            .marked(line.marks.clone())
            .on_url(move |url, window, cx| open(url, window, cx))
            .into_any_element()
    }

    fn block(&mut self, block: &Block, width: f32, depth: usize) -> AnyElement {
        let colors = self.theme.scheme.clone();
        match block {
            Block::Heading(level, line) => {
                // App.kt:1160 gives the first three their roles, and Material the others.
                let role = match level {
                    1 => Role::LabelLarge,
                    2 => Role::LabelMedium,
                    3 => Role::LabelSmall,
                    4 => Role::HeadlineMedium,
                    5 => Role::HeadlineSmall,
                    _ => Role::TitleLarge,
                };
                self.line(line, role, width)
            }
            Block::Paragraph(line) => self.line(line, self.role, width),
            Block::List(first, items) => {
                let indent = INDENT * depth as f32;
                let rows = items.iter().enumerate().map(|(index, item)| {
                    let (marker, role) = match first {
                        // The renderer writes the numbers of a small text a step larger.
                        Some(first) if self.role == Role::BodySmall => {
                            (format!("{}. ", first + index as u64), Role::BodyLarge)
                        }
                        Some(first) => (format!("{}. ", first + index as u64), self.role),
                        None => (BULLET.to_owned(), self.role),
                    };
                    let style = role.resolve(&self.theme, None, None);
                    let taken = f32::from(style.shape(marker.clone().into(), self.window).width());
                    let taken = taken.ceil();
                    let room = (width - indent - taken).max(1.);
                    // Read from the right, the point and the space come after the number, on its left.
                    let marker = match first {
                        Some(first) if self.rtl => format!(".{}", first + index as u64),
                        None if self.rtl => BULLET.trim_end().to_owned(),
                        _ => marker,
                    };
                    div()
                        .py(px(ITEM))
                        .flex()
                        .when(self.rtl, |row| row.flex_row_reverse())
                        .child(
                            div()
                                .w(px(taken))
                                .flex_shrink_0()
                                .child(self.ink.map_or_else(
                                    || Text::new(marker.clone()).role(role),
                                    |ink| Text::new(marker.clone()).role(role).color(ink),
                                )),
                        )
                        .child(
                            div().w(px(room)).children(
                                item.iter().map(|block| self.block(block, room, depth + 1)),
                            ),
                        )
                });
                let rows: Vec<_> = rows.collect();
                div()
                    .py(px(LIST))
                    .when(self.rtl, |list| list.pr(px(indent)))
                    .when(!self.rtl, |list| list.pl(px(indent)))
                    .children(rows)
                    .into_any_element()
            }
            Block::Quote(blocks) => {
                let bar = Role::BodyMedium.resolve(&self.theme, None, None).color;
                let room = (width - 32.).max(1.);
                let blocks: Vec<_> = blocks
                    .iter()
                    .map(|block| self.block(block, room, depth))
                    .collect();
                div()
                    .relative()
                    .px(px(16.))
                    .py(px(4.))
                    .child(
                        div()
                            .absolute()
                            .left(px(3.))
                            .top(px(2.))
                            .bottom(px(2.))
                            .w(px(2.))
                            .bg(bar),
                    )
                    .children(blocks)
                    .into_any_element()
            }
            Block::Code(code) => div()
                .py(px(8.))
                .child(
                    div()
                        .id(self.next())
                        .w_full()
                        .rounded(px(MEDIA_CARD_RADIUS))
                        .bg(colors.on_background.opacity(0.1))
                        .overflow_x_scroll()
                        .child(
                            div().p(px(8.)).child(
                                Text::new(code.clone())
                                    .role(Role::BodyMedium)
                                    .monospace()
                                    .align(TextAlign::Left)
                                    .unwrapped(),
                            ),
                        ),
                )
                .into_any_element(),
            Block::Rule => div()
                .w_full()
                .h(px(1.))
                .bg(colors.outline_variant)
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Line, blocks};

    /// The text with its marks written out: bold in stars, a link with where it leads.
    fn written(line: &Line) -> String {
        let marks = line.marks.iter().map(|mark| {
            let text = &line.text[mark.bytes.clone()];
            match (&mark.to, mark.bold, mark.code) {
                (Some(to), ..) => format!("<{text}|{to}>"),
                (_, true, _) => format!("*{text}*"),
                (_, _, true) => format!("`{text}`"),
                _ => text.to_owned(),
            }
        });
        marks.collect()
    }

    fn only_line(blocks: &[Block]) -> String {
        match blocks {
            [Block::Paragraph(line)] => written(line),
            other => panic!("one paragraph and not {other:?}"),
        }
    }

    #[test]
    fn the_notes_of_a_release_become_headings_and_lists() {
        let notes = "# SimpMusic 2.9.0\n\n## New\n- **Block songs**: out of `radio`. ([#2915](https://e/2915))\n- You and <artist>: plays\n\n## Fixed\n1. One\n2. Two\n   - under it\n";
        let read = blocks(notes);
        let [
            (first, Block::Heading(1, title)),
            (second, Block::Heading(2, new)),
            (third, Block::List(None, news)),
            (_, Block::Heading(2, _)),
            (_, Block::List(Some(1), fixes)),
        ] = &read[..]
        else {
            panic!("{read:?}");
        };
        // 2 before each node, and an empty line and the end of one are nodes too.
        assert_eq!((*first, *second, *third), (2., 6., 4.));
        assert_eq!(
            (written(title), written(new)),
            ("SimpMusic 2.9.0".into(), "New".into())
        );
        assert_eq!(
            only_line(&news[0]),
            "*Block songs*: out of ` radio `. (<#2915|https://e/2915>)"
        );
        // HTML shows nothing, as in the Compose app.
        assert_eq!(only_line(&news[1]), "You and : plays");
        assert_eq!(only_line(&fixes[0]), "One");
        let [Block::Paragraph(two), Block::List(None, under)] = &fixes[1][..] else {
            panic!("{fixes:?}");
        };
        assert_eq!(
            (two.text.as_str(), only_line(&under[0])),
            ("Two", "under it".into())
        );
    }

    #[test]
    fn an_address_is_a_link_without_being_written_as_one() {
        let read = blocks("**Full Changelog**: https://e/v1...v2 and [so](https://e/so)");
        let [(_, Block::Paragraph(line))] = &read[..] else {
            panic!("{read:?}");
        };
        assert_eq!(
            written(line),
            "*Full Changelog*: <https://e/v1...v2|https://e/v1...v2> and <so|https://e/so>"
        );
    }

    #[test]
    fn addresses_in_a_row_keep_what_is_theirs_and_leave_the_commas() {
        let read =
            blocks("Sources: https://e/ovsky, https://e/Queen_(band)_live, **https://e/a_b**.");
        let [(_, Block::Paragraph(line))] = &read[..] else {
            panic!("{read:?}");
        };
        assert_eq!(
            written(line),
            "Sources: <https://e/ovsky|https://e/ovsky>, <https://e/Queen_(band)_live|https://e/Queen_(band)_live>, <https://e/a_b|https://e/a_b>."
        );
    }

    #[test]
    fn a_link_leads_to_the_web_or_nowhere() {
        let read = blocks("[a](file:///C:/a.exe) [b](ms-settings:home) [c](HTTPS://e/c)");
        let [(_, Block::Paragraph(line))] = &read[..] else {
            panic!("{read:?}");
        };
        assert_eq!(written(line), "a b <c|HTTPS://e/c>");
    }

    #[test]
    fn code_quotes_and_rules_stand_by_themselves_and_pictures_do_not_show() {
        let read =
            blocks("> said\n\n```sh\na  b\nc\n```\n\n---\n![logo](https://e/l.png)\n\nafter\nthat");
        let kinds: Vec<_> = read.into_iter().map(|(_, block)| block).collect();
        let [Block::Quote(said), Block::Code(code), Block::Rule, after] = &kinds[..] else {
            panic!("{kinds:?}");
        };
        assert_eq!(only_line(said), "said");
        assert_eq!(code, "a  b\nc");
        assert_eq!(only_line(std::slice::from_ref(after)), "after that");
        assert!(blocks("").is_empty());
    }
}

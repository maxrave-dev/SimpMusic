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

use super::{
    button::Clickable,
    guard,
    text::{MONOSPACE, Text},
};
use crate::{
    t,
    theme::{
        Theme,
        motion::{Motion, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        Button as Behavior, LayoutDirection,
        motion::{Easing, transition},
    },
    prelude::*,
    *,
};
use std::{ops::Range, rc::Rc};

type LinkAction = Rc<dyn Fn(&str, &mut Window, &mut App)>;

#[derive(Clone)]
struct Link {
    bytes: Range<usize>,
    time: bool,
    /// Where it leads, when that is not what it says.
    to: Option<SharedString>,
}

/// How a part of a text is written, for a text that brings its own marks (Markdown).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Mark {
    pub bytes: Range<usize>,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub struck: bool,
    pub to: Option<SharedString>,
}

/// No `_`, in which the address of a video can end.
const ENDS_A_SENTENCE: [char; 11] = ['.', ',', ':', ';', '!', '?', '"', '\'', '*', ']', '`'];

/// The addresses in a text.
pub(super) fn addresses(text: &str) -> impl Iterator<Item = Range<usize>> {
    links(text)
        .into_iter()
        .filter(|link| !link.time)
        .map(|link| link.bytes)
}

fn links(text: &str) -> Vec<Link> {
    let mut result = Vec::new();
    let mut offset = 0;
    while offset < text.len() {
        let rest = &text[offset..];
        let digit_count = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let mut end = 0;
        let mut time = false;
        if let Some(scheme) = ["https://", "http://"]
            .into_iter()
            .find(|p| rest.starts_with(p))
        {
            end = scheme.len();
            while end < rest.len() {
                let ch = rest[end..].chars().next().unwrap();
                if ch == ')' || ch.is_whitespace() {
                    break;
                }
                if ch == '(' {
                    let after = &rest[end + 1..];
                    let Some(close) = after
                        .find(|c: char| c.is_whitespace() || c == ')' || c == '(')
                        .filter(|&i| after.as_bytes()[i] == b')')
                    else {
                        break;
                    };
                    end += close + 2;
                } else {
                    end += ch.len_utf8();
                }
            }
            // What ends the sentence an address stands in is not a part of it.
            end = rest[..end].trim_end_matches(ENDS_A_SENTENCE).len();
            if end <= scheme.len() {
                end = 0;
            }
        } else {
            let first = digit_count(rest);
            if first > 0 && rest.as_bytes().get(first) == Some(&b':') {
                let second = digit_count(&rest[first + 1..]);
                if second > 0 {
                    end = first + 1 + second;
                    if rest.as_bytes().get(end) == Some(&b':') {
                        let third = digit_count(&rest[end + 1..]);
                        if third > 0 {
                            end += third + 1;
                        }
                    }
                    time = true;
                }
            }
            if first > 0 && end == 0 {
                offset += first;
                continue;
            }
        }
        if end == 0 {
            offset += rest.chars().next().unwrap().len_utf8();
        } else {
            result.push(Link {
                bytes: offset..offset + end,
                time,
                to: None,
            });
            offset += end;
        }
    }
    result
}

pub(crate) fn first_timestamp(text: &str) -> Option<&str> {
    links(text)
        .into_iter()
        .find(|link| link.time)
        .map(|link| &text[link.bytes])
}

#[derive(IntoElement)]
pub struct DescriptionView {
    id: ElementId,
    value: SharedString,
    width: f32,
    lines: Option<usize>,
    role: Role,
    color: Option<Hsla>,
    link: Hsla,
    marks: Option<Vec<Mark>>,
    time: Option<LinkAction>,
    url: Option<LinkAction>,
}
impl DescriptionView {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>, width: f32) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            width,
            lines: Some(3),
            role: Role::BodyMedium,
            color: None,
            link: rgb(0x00b0ff).into(),
            marks: None,
            time: None,
            url: None,
        }
    }
    pub fn collapsed_lines(mut self, lines: usize) -> Self {
        self.lines = Some(lines.max(1));
        self
    }
    /// Written as these say, one after another over the whole text, and only their links are links: underlined, and
    /// neither in a colour of their own nor bold.
    pub(super) fn marked(mut self, marks: Vec<Mark>) -> Self {
        self.marks = Some(marks);
        self.whole()
    }
    /// All of it, with nothing to unfold.
    pub fn whole(mut self) -> Self {
        self.lines = None;
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
    pub fn link_color(mut self, color: Hsla) -> Self {
        self.link = color;
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn on_time(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.time = Some(Rc::new(f));
        self
    }
    pub fn on_url(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.url = Some(Rc::new(f));
        self
    }
}

impl Mark {
    fn is_heavy(&self) -> bool {
        self.bold && self.to.is_none()
    }

    fn run(&self, style: &crate::theme::typography::Type, text: &str, ink: Hsla) -> TextRun {
        let mut run = style.run(&text[self.bytes.clone()]);
        if self.is_heavy() && run.font.family.as_ref() != crate::theme::typography::FAMILY {
            run.font.weight = FontWeight::BOLD;
        }
        if self.italic {
            run.font.style = FontStyle::Italic;
        }
        if self.code {
            run.font.family = MONOSPACE.into();
            run.background_color = Some(ink.opacity(0.1));
        }
        if self.struck {
            run.strikethrough = Some(StrikethroughStyle {
                thickness: px(1.),
                ..StrikethroughStyle::default()
            });
        }
        run
    }
}

fn measurements(
    value: &SharedString,
    style: &crate::theme::typography::Type,
    runs: &[TextRun],
    width: Pixels,
    line_height: Pixels,
    window: &Window,
) -> (Vec<WrappedLine>, Pixels) {
    let layout = window
        .text_system()
        .shape_text(value.clone(), style.size, runs, Some(width), None)
        .unwrap_or_default();
    let height = layout
        .iter()
        .map(|line| line.size(line_height).height)
        .sum();
    (layout.into_vec(), height)
}

impl RenderOnce for DescriptionView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let style = self.role.resolve(&theme, None, self.color);
        let line_height = style.line_height(&self.value, window, cx);
        let width = px(self.width.max(1.));
        let expanded = window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| false);
        let showing = *expanded.read(cx);
        let mut found = Vec::new();
        let mut runs = Vec::new();
        if let Some(marks) = &self.marks {
            for mark in marks {
                runs.push(mark.run(&style, &self.value, theme.scheme.on_background));
                if mark.to.is_some() {
                    found.push(Link {
                        bytes: mark.bytes.clone(),
                        time: false,
                        to: mark.to.clone(),
                    });
                }
            }
        } else {
            found = links(&self.value);
            let mut index = 0;
            for link in &found {
                if index < link.bytes.start {
                    runs.push(style.run(&self.value[index..link.bytes.start]));
                }
                let mut run = style.run(&self.value[link.bytes.clone()]);
                run.color = self.link;
                runs.push(run);
                index = link.bytes.end;
            }
            if index < self.value.len() {
                runs.push(style.run(&self.value[index..]));
            }
        }
        let (layout, full_height) =
            measurements(&self.value, &style, &runs, width, line_height, window);
        // The app's type has one weight. Bold is the same letters, drawn again round themselves.
        let strokes = self.marks.iter().flatten().any(Mark::is_heavy).then(|| {
            let marks = self.marks.iter().flatten();
            let heavy: Vec<_> = marks
                .zip(&runs)
                .map(|(mark, run)| {
                    let mut run = run.clone();
                    if !mark.is_heavy() {
                        run.color = transparent_black();
                    }
                    (run.background_color, run.strikethrough) = (None, None);
                    run
                })
                .collect();
            let (lines, _) = measurements(&self.value, &style, &heavy, width, line_height, window);
            let mut bold = self.role.resolve(&theme, None, self.color);
            bold.set_weight(FontWeight::BOLD);
            (lines, bold.edge())
        });
        let collapsed = self
            .lines
            .map_or(full_height, |lines| full_height.min(line_height * lines));
        let easing = Easing::cubic_bezier(0.4, 0., 0.2, 1.).expect("Compose FastOutSlowIn");
        let height = transition(
            (self.id.clone(), "height"),
            f32::from(if showing { full_height } else { collapsed }),
            tween(250, move |t| easing.sample(t)),
            window,
            cx,
        );
        let rtl = LayoutDirection::global(cx).is_rtl();
        let align = if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let mut hitboxes = Vec::new();
        // Drawn here: the engine begins a second line's at the left edge, wherever its text stands.
        let mut underlines = Vec::new();
        let mut byte_start = 0;
        let mut y = px(0.);
        for line in &layout {
            let mut start = 0;
            let segments = line
                .wrap_boundaries()
                .iter()
                .map(|b| line.runs()[b.run_ix].glyphs[b.glyph_ix].index)
                .chain(std::iter::once(line.len()));
            for end in segments {
                let line_y = y;
                y += line_height;
                // At a wrap the engine answers with the end of the line before.
                let boundary_x = |i| {
                    if i == start {
                        return px(0.);
                    }
                    line.position_for_index(i, line_height)
                        .map_or(px(0.), |p| p.x)
                };
                let last = end.saturating_sub(1);
                let last_start = if end == 0 {
                    0
                } else {
                    line.text[..=last]
                        .char_indices()
                        .last()
                        .map_or(0, |(i, _)| i)
                };
                let line_width = if end == line.len() {
                    boundary_x(end)
                } else {
                    boundary_x(last_start)
                        + style
                            .shape(line.text[last_start..end].to_owned().into(), window)
                            .width()
                };
                let margin = if rtl {
                    (width - line_width).max(px(0.))
                } else {
                    px(0.)
                };
                for (id, link) in found.iter().enumerate() {
                    let visible_start = link.bytes.start.max(byte_start + start);
                    let visible_end = link.bytes.end.min(byte_start + end);
                    if visible_start >= visible_end || line_y >= px(height) {
                        continue;
                    }
                    let x = boundary_x(visible_start - byte_start);
                    let right = if visible_end == byte_start + end {
                        line_width
                    } else {
                        boundary_x(visible_end - byte_start)
                    };
                    if link.to.is_some() {
                        let under = underline_y_offset(line_height, line.ascent(), line.descent());
                        let from = point(margin + x.min(right), line_y + under);
                        underlines.push((from, (right - x).abs()));
                    }
                    let action = if link.time {
                        self.time.clone()
                    } else {
                        self.url.clone()
                    };
                    if let Some(action) = action {
                        let value: SharedString = self.value[link.bytes.clone()].to_owned().into();
                        let to = link.to.clone().unwrap_or_else(|| value.clone());
                        hitboxes.push(
                            Behavior::new((
                                self.id.clone(),
                                format!("link-{id}-{}", start + byte_start),
                            ))
                            .role(gpui_kit::Role::Link)
                            .accessibility_label(value.clone())
                            .absolute()
                            .left(margin + x.min(right))
                            .top(line_y)
                            .w((right - x).abs())
                            .h(line_height)
                            .cursor_pointer()
                            .on_click(guard(Box::new(move |_, w, cx| action(&to, w, cx)))),
                        );
                    }
                }
                start = end;
            }
            byte_start += line.len() + 1;
        }
        let ink = style.color;
        let paint = canvas(
            |_, _, _| (),
            move |bounds, (), w, cx| {
                let mut draw = |layout: &[WrappedLine], by: Point<Pixels>| {
                    let mut y = bounds.top();
                    for line in layout {
                        if y >= bounds.bottom() {
                            break;
                        }
                        let area = Bounds::new(
                            point(bounds.left(), y) + by,
                            size(bounds.size.width, line.size(line_height).height),
                        );
                        let _ = line.paint(area.origin, line_height, align, Some(area), w, cx);
                        y += area.size.height;
                    }
                };
                if let Some((heavy, edge)) = &strokes {
                    let (edge, none) = (*edge, px(0.));
                    for (x, y) in [(edge, none), (-edge, none), (none, edge), (none, -edge)] {
                        draw(heavy, point(x, y));
                    }
                }
                draw(&layout, Point::default());
                let line = UnderlineStyle {
                    color: Some(ink),
                    thickness: px(1.),
                    wavy: false,
                };
                for (from, width) in underlines {
                    w.paint_underline(bounds.origin + from, width, &line);
                }
            },
        )
        .absolute()
        .inset_0();
        div()
            .w(width)
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(height))
                    .overflow_hidden()
                    .child(paint)
                    .children(hitboxes),
            )
            .pb(px(if self.lines.is_none() || collapsed < full_height {
                0.
            } else {
                8.
            }))
            .children((collapsed < full_height).then(|| {
                let label = if showing { t!(less) } else { t!(more) };
                let ink: Hsla = rgb(0xd3d3d3).into();
                div()
                    .mt(px(8.))
                    .flex()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        Clickable {
                            id: (self.id, "expand").into(),
                            label: label.into(),
                            ink,
                            radius: 4.,
                            dense: true,
                            disabled: false,
                            glass: false,
                            checked: None,
                            face: div()
                                .relative()
                                .child(Text::new(label).role(Role::LabelSmall).color(ink)),
                            click: Some(Box::new(move |_, _, cx| {
                                expanded.update(cx, |expanded, cx| {
                                    *expanded = !*expanded;
                                    cx.notify();
                                })
                            })),
                        }
                        .render(window, cx),
                    )
            }))
    }
}

#[derive(IntoElement)]
pub struct ExpandableText {
    id: ElementId,
    value: SharedString,
    width: f32,
    limit: usize,
    role: Role,
}
impl ExpandableText {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>, width: f32) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            width,
            limit: 3,
            role: Role::BodyMedium,
        }
    }
    pub fn collapsed_lines(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
}
impl RenderOnce for ExpandableText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.role.resolve(&Theme::current(cx), None, None);
        let line_height = style.line_height(&self.value, window, cx);
        let width = px(self.width.max(1.));
        let expanded = window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| false);
        let showing = *expanded.read(cx);
        let (_, height) = measurements(
            &self.value,
            &style,
            &[style.run(&self.value)],
            width,
            line_height,
            window,
        );
        if height <= line_height * self.limit {
            return div()
                .w(width)
                .child(Text::new(self.value).role(self.role))
                .into_any_element();
        }
        let suffix = if showing {
            format!(" {}", t!(less))
        } else {
            format!("... {}", t!(more))
        };
        let value = if showing {
            format!("{}{suffix}", self.value)
        } else {
            let words: Vec<_> = self.value.char_indices().map(|(i, _)| i).collect();
            let fits = |&end: &usize| {
                let prefix =
                    self.value[..end].trim_end_matches(|c: char| c == '.' || c.is_whitespace());
                let candidate: SharedString = format!("{prefix}{suffix}").into();
                measurements(
                    &candidate,
                    &style,
                    &[style.run(&candidate)],
                    width,
                    line_height,
                    window,
                )
                .1 <= line_height * self.limit
            };
            let at = words.partition_point(fits).saturating_sub(1);
            format!(
                "{}{suffix}",
                self.value[..words.get(at).copied().unwrap_or(0)]
                    .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
            )
        };
        let value: SharedString = value.into();
        let (_, wanted) = measurements(
            &value,
            &style,
            &[style.run(&value)],
            width,
            line_height,
            window,
        );
        let height = transition(
            (self.id.clone(), "size"),
            f32::from(wanted),
            Motion::Default.settle(),
            window,
            cx,
        );
        Clickable {
            id: self.id,
            label: value.clone(),
            ink: style.color,
            face: div()
                .relative()
                .w(width)
                .h(px(height))
                .overflow_hidden()
                .child(Text::new(value).role(self.role)),
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, _, cx| {
                expanded.update(cx, |expanded, cx| {
                    *expanded = !*expanded;
                    cx.notify();
                })
            })),
        }
        .render(window, cx)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn links_keep_balanced_parentheses_and_classify_timestamps() {
        let text = "(https://example.org/Queen_(band)) at 1:02:03";
        let addresses: Vec<_> = links(text)
            .into_iter()
            .map(|l| (&text[l.bytes], l.time))
            .collect();
        assert_eq!(
            addresses,
            [
                ("https://example.org/Queen_(band)", false),
                ("1:02:03", true)
            ]
        );
    }

    #[::core::prelude::v1::test]
    fn what_ends_a_sentence_is_not_a_part_of_the_address_before_it() {
        let text = "See https://e.org/a, https://e.org/b?c=1.5; \"https://e.org/Queen_(band)!\" https://youtu.be/dQw4w9WgXc_ https://...";
        let found: Vec<_> = addresses(text).map(|bytes| &text[bytes]).collect();
        assert_eq!(
            found,
            [
                "https://e.org/a",
                "https://e.org/b?c=1.5",
                "https://e.org/Queen_(band)",
                "https://youtu.be/dQw4w9WgXc_"
            ]
        );
    }
}

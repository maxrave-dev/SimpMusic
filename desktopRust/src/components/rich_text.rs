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

//! One line of Markdown with `**bold**` and `[links](url)`. Every word is laid out by itself, so that a link can be
//! pressed and a bold word drawn bold; that holds for text read from left to right, as the legal text always is.

use super::{Click, Follow, guard, text::Text};
use crate::theme::{Theme, typography::Role};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection},
    prelude::*,
    *,
};
use std::rc::Rc;

#[derive(Clone, Default, Debug, PartialEq)]
struct Span {
    text: String,
    bold: bool,
    link: Option<String>,
}

#[derive(IntoElement)]
pub struct RichText {
    id: SharedString,
    spans: Vec<Span>,
    role: Role,
    open: Option<Follow>,
}

impl RichText {
    pub fn new(id: impl Into<SharedString>, role: Role, line: &str) -> Self {
        Self {
            id: id.into(),
            spans: markdown(line),
            role,
            open: None,
        }
    }
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(open));
        self
    }
}

fn markdown(line: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut bold = false;
    for (i, part) in line.split("**").enumerate() {
        if i > 0 {
            bold = !bold;
        }
        let mut rest = part;
        while let Some((before, name, url, after)) =
            rest.split_once('[').and_then(|(before, tail)| {
                let (name, tail) = tail.split_once("](")?;
                let (url, after) = tail.split_once(')')?;
                Some((before, name, url, after))
            })
        {
            spans.push(Span {
                text: before.into(),
                bold,
                link: None,
            });
            spans.push(Span {
                text: name.into(),
                bold,
                link: Some(url.into()),
            });
            rest = after;
        }
        spans.push(Span {
            text: rest.into(),
            bold,
            link: None,
        });
    }
    spans.retain(|span| !span.text.is_empty());
    spans
}

/// Splits at spaces, keeping together what no space parts, whatever it is made of.
fn words(spans: &[Span]) -> Vec<Vec<Span>> {
    let mut words = vec![Vec::new()];
    for span in spans {
        for (i, piece) in span.text.split(' ').enumerate() {
            if i > 0 {
                words.push(Vec::new());
            }
            if !piece.is_empty() {
                words.last_mut().expect("one word at least").push(Span {
                    text: piece.into(),
                    ..span.clone()
                });
            }
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

impl RenderOnce for RichText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let style = self.role.resolve(&theme, None, None);
        let space = style.shape(" ".into(), window).width();
        let line = style.line_height("x", window, cx);
        let page_rtl = LayoutDirection::global(cx).is_rtl();
        let mut index = 0;
        let mut piece = |span: Span| {
            index += 1;
            let mut text = Text::new(span.text).role(self.role).align(TextAlign::Left);
            if span.bold {
                text = text.bold();
            }
            let Some(url) = span.link else {
                return text.into_any_element();
            };
            let open = self.open.clone();
            let target = url.clone();
            let click: Click = Box::new(move |_, window, cx| {
                if let Some(open) = &open {
                    open(&target, window, cx);
                }
            });
            Behavior::new(format!("{}-{index}", self.id))
                .role(gpui_kit::Role::Link)
                .accessibility_label(url)
                .cursor_pointer()
                .on_click(guard(click))
                .child(div().underline().child(text))
                .into_any_element()
        };
        let words: Vec<_> = words(&self.spans)
            .into_iter()
            .map(|word| {
                div()
                    .flex()
                    .flex_shrink_0()
                    .max_w_full()
                    .children(word.into_iter().map(&mut piece))
            })
            .collect();
        div()
            .id(self.id)
            .w_full()
            .min_h(line)
            .flex()
            .flex_wrap()
            .gap_x(space)
            .when(page_rtl, |el| el.justify_end())
            .children(words)
    }
}

#[cfg(test)]
mod tests {
    use super::{markdown, words};

    #[test]
    fn a_word_stays_whole_across_what_it_is_made_of() {
        let spans = markdown("Please **subscribe to [YouTube Premium](https://x.y/p).** Thanks");
        let words: Vec<Vec<(String, bool, bool)>> = words(&spans)
            .into_iter()
            .map(|word| {
                word.into_iter()
                    .map(|span| (span.text, span.bold, span.link.is_some()))
                    .collect()
            })
            .collect();
        let plain = |text: &str| vec![(text.to_owned(), false, false)];
        assert_eq!(words[0], plain("Please"));
        assert_eq!(words[1], [("subscribe".to_owned(), true, false)]);
        assert_eq!(words[3], [("YouTube".to_owned(), true, true)]);
        assert_eq!(
            words[4],
            [
                ("Premium".to_owned(), true, true),
                (".".to_owned(), true, false)
            ],
            "the full stop is not left alone on the next line"
        );
        assert_eq!(words[5], plain("Thanks"));
    }
}

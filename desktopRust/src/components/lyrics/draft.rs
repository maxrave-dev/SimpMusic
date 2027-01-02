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

//! Lyrics typed or pasted by hand, their times coloured as they are typed (AddLyricsSheet.kt).

use super::Choose;
use crate::{
    components::{
        Act,
        button::{Button, ButtonKind},
        divider::Divider,
        icon_button::IconButton,
        menu_parts::SheetGrip,
        pad_inline,
        text::Text,
    },
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        input::{
            InputAccessibility, InputEditorStyle, InputEvent, TextDecoration, Textarea,
            TextareaState,
        },
    },
    prelude::FluentBuilder as _,
    *,
};
use std::ops::Range;

/// What a piece of the text is, which gives it its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    LineTime,
    WordTime,
    Tag,
    Problem,
}

type Typed = Choose<SharedString>;

/// The title, what the lyrics are for, and the way to keep them once nothing is left to put right.
#[derive(IntoElement)]
pub struct DraftHeader {
    pub song: SharedString,
    pub can_save: bool,
    pub save: Act,
    pub close: Act,
}

impl RenderOnce for DraftHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (save, close) = (self.save, self.close);
        div()
            .w_full()
            .flex_shrink_0()
            .child(SheetGrip::new(32., 8., 6.))
            .child(
                pad_inline(div(), 20., 8., rtl)
                    .flex()
                    .items_center()
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(t!(add_lyrics))
                                .role(Role::TitleMedium)
                                .color(colors.content),
                        ),
                    )
                    .child(
                        Button::new("add-lyrics-save", t!(save))
                            .kind(ButtonKind::Text)
                            .disabled(!self.can_save)
                            .on_click(move |_, window, cx| save(window, cx)),
                    )
                    .child(
                        IconButton::new("sheet-close", Icon::Close, t!(cancel))
                            .color(colors.content)
                            .on_click(move |_, window, cx| close(window, cx)),
                    ),
            )
            .child(
                div().px(px(20.)).pb(px(8.)).child(
                    Text::new(self.song)
                        .role(Role::BodyMedium)
                        .color(colors.subtitle)
                        .lines(1),
                ),
            )
            .child(div().px(px(20.)).child(Divider::horizontal()))
    }
}

/// The text itself, as high as the room it is given.
#[derive(IntoElement)]
pub struct LyricsDraft {
    pub text: SharedString,
    pub marks: Vec<(Range<usize>, Ink)>,
    pub on_type: Typed,
}

struct Editor {
    text: Entity<TextareaState>,
    on_type: Typed,
    _events: Subscription,
}

impl RenderOnce for LyricsDraft {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let style = Role::BodyMedium.resolve(&theme, None, Some(colors.content));
        let editor = window.use_keyed_state("lyrics-draft", cx, |window, cx| {
            let text =
                cx.new(|cx| TextareaState::new(window, cx).placeholder(t!(add_lyrics_placeholder)));
            let events = cx.subscribe_in(
                &text,
                window,
                |this: &mut Editor, text, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        let typed = text.read(cx).value();
                        (this.on_type.clone())(typed, window, cx);
                    }
                    window.refresh();
                },
            );
            Editor {
                text,
                on_type: self.on_type.clone(),
                _events: events,
            }
        });
        let text = editor.update(cx, |editor, _| {
            editor.on_type = self.on_type;
            editor.text.clone()
        });
        let scheme = &theme.scheme;
        let paint = |ink| match ink {
            Ink::LineTime => scheme.primary,
            Ink::WordTime => scheme.tertiary,
            Ink::Tag => colors.subtitle,
            Ink::Problem => scheme.error,
        };
        let marks = self.marks.into_iter().map(|(range, ink)| {
            let color = paint(ink);
            let underline = (ink == Ink::Problem).then_some(UnderlineStyle {
                thickness: px(1.),
                color: Some(color),
                wavy: false,
            });
            TextDecoration::new(
                range,
                HighlightStyle {
                    color: Some(color),
                    underline,
                    ..HighlightStyle::default()
                },
            )
        });
        let marks = marks.collect();
        text.update(cx, |text, cx| {
            // The marks were read off this very text, or they would stand at other letters.
            if text.value() == self.text {
                text.set_decorations(marks, cx);
            }
            text.set_text_align(
                if rtl {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
                cx,
            );
            text.set_accessibility(
                InputAccessibility::new(Some(gpui_kit::Role::TextInput))
                    .with_label(Some(t!(add_lyrics).into())),
            );
            text.set_editor_style(InputEditorStyle {
                foreground: colors.content,
                muted_foreground: colors.disabled,
                caret: colors.content,
                selection: scheme.primary.opacity(0.4),
                ..InputEditorStyle::default()
            });
        });
        let focus = text.read(cx).focus_handle(cx);
        div()
            .id("lyrics-draft-body")
            .test_support()
            .flex_1()
            .min_h_0()
            .w_full()
            .px(px(20.))
            .py(px(12.))
            .font(style.font.clone())
            .text_size(style.size)
            .line_height(style.line_height("", window, cx))
            .text_color(style.color)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // A drag in here selects text; the sheet around it must not follow.
                cx.stop_propagation();
                focus.focus(window, cx);
            })
            .child(div().size_full().child(Textarea::new(&text)))
    }
}

/// How the lyrics stand: what to write, what to put right, or what they come to.
pub enum DraftState {
    Empty,
    /// How many problems there are, and the first of them with the line each is on.
    Problems(usize, Vec<(Option<SharedString>, SharedString)>),
    Good(SharedString),
}

#[derive(IntoElement)]
pub struct DraftFooter(pub DraftState);

impl RenderOnce for DraftFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let status = |symbol, tint, text: SharedString| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .when(rtl, |row| row.flex_row_reverse())
                .child(icon(symbol, 16., tint))
                .child(Text::new(text).role(Role::BodyMedium).color(colors.content))
        };
        let foot = div()
            .id("lyrics-draft-state")
            .test_support()
            .w_full()
            .flex_shrink_0()
            .px(px(20.))
            .pt(px(4.))
            .pb(px(16.));
        match self.0 {
            DraftState::Empty => foot.child(
                Text::new(t!(add_lyrics_hint))
                    .role(Role::BodyMedium)
                    .color(colors.subtitle),
            ),
            DraftState::Good(text) => foot.child(status(Icon::Check, theme.scheme.primary, text)),
            DraftState::Problems(count, first) => {
                let title = crate::tn!(add_lyrics_problems, count, count);
                foot.child(status(Icon::Error, theme.scheme.error, title.into()))
                    .children(first.into_iter().map(|(line, problem)| {
                        let text =
                            |text, color| Text::new(text).role(Role::BodyMedium).color(color);
                        pad_inline(div(), 24., 0., rtl)
                            .flex()
                            .when(rtl, |row| row.flex_row_reverse())
                            .children(line.map(|line| {
                                pad_inline(div(), 0., 8., rtl)
                                    .flex_shrink_0()
                                    .child(text(line, theme.scheme.error))
                            }))
                            .child(div().min_w_0().child(text(problem, colors.subtitle)))
                    }))
            }
        }
    }
}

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

//! What the app's log is drawn with (AppLogScreen.kt).

use super::{
    Act, Click,
    button::Clickable,
    circle,
    divider::Divider,
    icon_button::IconButton,
    pad_inline,
    setting::group_fill,
    stats::row,
    strip::{Strip, StripScroll},
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

// Warn has no Material role. Amber by convention.
const WARN_DARK: u32 = 0xffcf6b;
const WARN_LIGHT: u32 = 0x8c5e00;

fn mono(text: impl Into<SharedString>, size: f32, ink: Hsla) -> Text {
    Text::new(text)
        .role(Role::BodyLarge)
        .space_mono()
        .size(size)
        .color(ink)
}

fn level_ink(level: char, theme: &Theme) -> Hsla {
    match level {
        'E' | 'A' => theme.scheme.error,
        'W' if theme.dark => rgb(WARN_DARK).into(),
        'W' => rgb(WARN_LIGHT).into(),
        'I' => theme.scheme.primary,
        _ => theme.scheme.on_surface_variant,
    }
}

fn level_badge(level: char, theme: &Theme) -> Div {
    let ink = level_ink(level, theme);
    div()
        .size(px(16.))
        .flex_shrink_0()
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .bg(ink.opacity(0.18))
        .child(mono(level.to_string(), 10., ink))
}

/// The mode that keeps the newest line in view, lit while it is on.
#[derive(IntoElement)]
pub struct FollowButton {
    pub on: bool,
    pub toggle: Act,
}
impl RenderOnce for FollowButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let toggle = self.toggle;
        div()
            .rounded(px(10.))
            .when(self.on, |el| el.bg(c.primary.opacity(0.18)))
            .child(
                IconButton::new(
                    "log-follow",
                    Icon::KeyboardDoubleArrowDown,
                    "Scroll to the End",
                )
                .color(if self.on { c.primary } else { c.on_surface })
                .on_click(move |_, window, cx| toggle(window, cx)),
            )
    }
}

/// Told whether the errors alone are to be shown.
pub type SelectTab = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The whole log, or the errors alone with how many there are.
#[derive(IntoElement)]
pub struct LogTabs {
    pub errors_only: bool,
    pub errors: usize,
    pub select: SelectTab,
}
impl RenderOnce for LogTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        // SecondaryTabRow.kt: the line under the tabs glides from one to the other.
        let at = spring(
            "log-tab-line",
            if self.errors_only { 0.5_f32 } else { 0. },
            Motion::Spatial.spring(),
            window,
            cx,
        );
        let mut tab = |errors: bool, label: &'static str, count: Option<usize>| {
            let selected = self.errors_only == errors;
            let ink = if selected {
                c.on_surface
            } else {
                c.on_surface_variant
            };
            let select = self.select.clone();
            let face = row(cx)
                .relative()
                .w_full()
                .h(px(48.))
                .items_center()
                .justify_center()
                .gap(px(6.))
                .child(Text::new(label).role(Role::TitleSmall).color(ink))
                .children(count.filter(|count| *count > 0).map(|count| {
                    // Badge.kt: 16 at the least each way, 4 at its sides.
                    div()
                        .min_w(px(16.))
                        .min_h(px(16.))
                        .px(px(4.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(c.error)
                        .child(
                            Text::new(count.to_string())
                                .role(Role::LabelSmall)
                                .size(11.)
                                .color(c.on_error),
                        )
                }));
            let click: Click = Box::new(move |_, window, cx| select(errors, window, cx));
            div().flex_1().min_w_0().child(
                Clickable {
                    id: ("log-tab", usize::from(errors)).into(),
                    label: label.into(),
                    face,
                    ink,
                    radius: 0.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: Some(selected),
                    click: Some(click),
                }
                .render(window, cx)
                .w_full(),
            )
        };
        let (all, errors) = (
            tab(false, t!(all), None),
            tab(true, t!(log_errors), Some(self.errors)),
        );
        div()
            .relative()
            .w_full()
            .child(row(cx).w_full().child(all).child(errors))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .child(Divider::horizontal()),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .when(rtl, |el| el.right(relative(at)))
                    .when(!rtl, |el| el.left(relative(at)))
                    .w(relative(0.5))
                    .h(px(2.))
                    .bg(c.primary),
            )
    }
}

/// How many lines show, and whether more come in by themselves.
#[derive(IntoElement)]
pub struct LogMeta {
    pub paused: bool,
    pub lines: usize,
}
impl RenderOnce for LogMeta {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = if self.paused {
            t!(log_paused, self.lines)
        } else {
            t!(log_live, self.lines)
        };
        row(cx)
            .flex_shrink_0()
            .items_center()
            .gap(px(6.))
            .child(
                circle(3., 3., 6.)
                    .relative()
                    .left_0()
                    .top_0()
                    .bg(Theme::current(cx).scheme.primary),
            )
            .child(Text::new(text).role(Role::BodySmall))
    }
}

/// One line of the log; a press copies it.
#[derive(IntoElement)]
pub struct LogRow {
    pub id: u64,
    pub clock: String,
    pub level: char,
    pub tag: String,
    pub message: String,
    /// Everything on one line instead of the message under the rest.
    pub wide: bool,
    /// A line over it, between it and the one before.
    pub divided: bool,
    pub copy: Act,
}
impl RenderOnce for LogRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let badge = level_badge(self.level, &theme);
        let label = SharedString::from(self.tag.clone());
        let face = if self.wide {
            row(cx)
                .px(px(20.))
                .py(px(7.))
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(108.))
                        .flex_shrink_0()
                        .child(mono(self.clock, 12., c.on_surface_variant).line_height(18.)),
                )
                .child(div().pt(px(1.)).child(badge))
                .child(
                    div()
                        .w(px(230.))
                        .flex_shrink_0()
                        .child(mono(self.tag, 12., c.on_surface).line_height(18.).lines(1)),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        mono(self.message, 12.5, c.on_surface)
                            .line_height(18.)
                            .lines(8),
                    ),
                )
        } else {
            div()
                .px(px(16.))
                .py(px(8.))
                .child(
                    row(cx)
                        .w_full()
                        .items_center()
                        .gap(px(8.))
                        .child(div().flex_shrink_0().child(mono(
                            self.clock,
                            11.,
                            c.on_surface_variant,
                        )))
                        .child(badge)
                        .child(
                            div()
                                .min_w_0()
                                .child(mono(self.tag, 11., c.on_surface).lines(1)),
                        ),
                )
                .child(
                    div().pt(px(3.)).child(
                        mono(self.message, 12., c.on_surface)
                            .line_height(17.)
                            .lines(8),
                    ),
                )
        };
        let failed = matches!(self.level, 'E' | 'A');
        let copy = self.copy;
        let line = Clickable {
            id: ("log-line", self.id).into(),
            label,
            face: face
                .relative()
                .w_full()
                .when(failed, |el| el.bg(c.error.opacity(0.09))),
            ink: theme.content,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| copy(window, cx))),
        }
        .render(window, cx)
        .w_full();
        let inset = if self.wide { 20. } else { 16. };
        div()
            .w_full()
            .children(self.divided.then(|| {
                pad_inline(div(), inset, 0., rtl).child(Divider::horizontal().thickness(0.5))
            }))
            .child(line)
    }
}

/// An error with its stack trace folded away under it.
#[derive(IntoElement)]
pub struct ErrorCard {
    pub id: u64,
    pub clock: String,
    pub tag: String,
    pub message: String,
    /// The stack trace. Without one there is nothing to unfold.
    pub detail: String,
    pub expanded: bool,
    pub toggle: Act,
    pub copy: Act,
}
impl RenderOnce for ErrorCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const RADIUS: f32 = 20.;
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let traced = !self.detail.is_empty();
        let copy = self.copy;
        let head = row(cx)
            .w_full()
            .items_center()
            .child(icon(Icon::Error, 18., c.error).flex_shrink_0())
            .child(
                pad_inline(div(), 8., 0., rtl).flex_1().min_w_0().child(
                    Text::new(self.tag.clone())
                        .role(Role::TitleSmall)
                        .color(c.on_surface)
                        .lines(1),
                ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .child(mono(self.clock, 11., c.on_surface_variant)),
            )
            .child(
                IconButton::new(("log-copy", self.id), Icon::ContentCopy, "Copy")
                    .color(c.on_surface_variant)
                    .on_click(move |_, window, cx| {
                        super::take_click(cx);
                        copy(window, cx);
                    }),
            );
        let trace = (traced && self.expanded).then(|| {
            // A frame stays on its line and the box scrolls sideways: a package name broken in the middle is what
            // makes a trace unreadable.
            let id = ElementId::from(("log-trace", self.id));
            let scroll = window
                .use_keyed_state((id.clone(), "scroll"), cx, |_, _| StripScroll::default())
                .read(cx)
                .clone();
            let words = div().px(px(12.)).py(px(10.)).child(
                mono(self.detail.clone(), 10.5, c.on_surface_variant)
                    .line_height(15.5)
                    .align(TextAlign::Left)
                    .unwrapped(),
            );
            pad_inline(div(), 0., 12., rtl).pt(px(10.)).child(
                div()
                    .w_full()
                    .overflow_hidden()
                    .rounded(px(12.))
                    .bg(c.surface_container_high)
                    .child(Strip::new(id, words, scroll).left_to_right()),
            )
        });
        let foot = if traced {
            let (symbol, label) = if self.expanded {
                (Icon::UnfoldLess, t!(log_hide_stack_trace).to_owned())
            } else {
                let lines = self.detail.lines().count();
                (Icon::UnfoldMore, t!(log_stack_trace_lines, lines))
            };
            row(cx)
                .pt(px(10.))
                .items_center()
                .gap(px(6.))
                .child(icon(symbol, 20., c.primary))
                .child(Text::new(label).role(Role::TitleSmall).color(c.primary))
        } else {
            div()
                .pt(px(8.))
                .child(Text::new(t!(log_no_stack_trace)).role(Role::BodySmall))
        };
        let face = pad_inline(div(), 16., 4., rtl)
            .relative()
            .w_full()
            .pt(px(4.))
            .pb(px(14.))
            .rounded(px(RADIUS))
            .bg(group_fill(&theme))
            .child(head)
            .child(
                pad_inline(div(), 0., 12., rtl)
                    .child(mono(self.message, 12., c.on_surface).line_height(17.)),
            )
            .children(trace)
            .child(foot);
        let toggle = self.toggle;
        Clickable {
            id: ("log-error", self.id).into(),
            label: self.tag.into(),
            face,
            ink: theme.content,
            radius: RADIUS,
            dense: true,
            disabled: !traced,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| toggle(window, cx))),
        }
        .render(window, cx)
        .w_full()
    }
}

/// In the middle when nothing is left to show.
#[derive(IntoElement)]
pub struct EmptyLog;
impl RenderOnce for EmptyLog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("log-empty")
            .test_support()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Text::new(t!(log_empty)).role(Role::BodyMedium))
    }
}

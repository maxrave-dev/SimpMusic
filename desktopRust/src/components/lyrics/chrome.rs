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

//! What floats over the lyrics: the way out with the volume, the timing, and the line of the remote config
//! (FullscreenLyricsContent.kt, LyricsOffsetControl.kt, LyricsPromoLine.kt).

use super::Choose;
use crate::{
    components::{
        Act, icon_button::IconButton, pad_inline, slider::Slider, take_click, text::Text,
        window_bar,
    },
    effects::{ControlInteraction, Glass, glass},
    icons::{Icon, icon},
    t,
    theme::{Theme, motion::compose_tween, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};

const PILL: f32 = 48.;
/// The round buttons over the lyrics in the panel, and what they and their bars stand on.
const ROUND: f32 = 38.;
const FLAT: f32 = 0.24;
/// One tap moves the lyrics by this much.
pub const OFFSET_STEP: i32 = 100;

/// What floats over the lyrics keeps the mouse from the lines under it.
fn pill(theme: &Theme) -> Div {
    let row = div().occlude().h(px(PILL)).flex().items_center();
    glass(row, Glass::Pill, theme, PILL / 2.)
}

/// Over the lyrics that have the whole window: the way out and into the mini player at one end, the volume at the
/// other, since the page covers the bar that has them.
#[derive(IntoElement)]
pub struct PageChrome {
    pub volume: f32,
    pub close: Act,
    pub mini_player: Act,
    pub mute: Act,
    pub set_volume: Choose<f32>,
}

impl RenderOnce for PageChrome {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        // The window's own buttons stay over the page.
        let [left, right] = window_bar::taken(window, cx).map(|taken| px(12. + taken));
        let button = |id, symbol, label: SharedString, act: Act| {
            IconButton::new(id, symbol, label)
                .color(white())
                .on_click(move |_, window, cx| act(window, cx))
        };
        let (symbol, label) = if self.volume > 0. {
            (Icon::VolumeUp, "Mute")
        } else {
            (Icon::VolumeOff, "Unmute")
        };
        let set = self.set_volume;
        let slider = Slider::new("fullscreen-lyrics-volume", "Volume", self.volume)
            .length(120.)
            .dense()
            .track(4., white(), white().opacity(0.3), 2.)
            .thumb(None)
            .on_release(move |value, window, cx| set(value, window, cx));
        div()
            .w_full()
            .relative()
            .py(px((window_bar::HEIGHT - PILL) / 2.))
            .pl(left)
            .pr(right)
            .flex()
            .items_center()
            .justify_between()
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                pill(&theme)
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(button(
                        "fullscreen-lyrics-close",
                        Icon::Close,
                        t!(customactivityoncrash_error_activity_error_details_close).into(),
                        self.close,
                    ))
                    .child(button(
                        "fullscreen-lyrics-mini",
                        Icon::PictureInPictureAlt,
                        "Mini Player".into(),
                        self.mini_player,
                    )),
            )
            // A level fills from the left whichever way the app reads.
            .child(
                pill(&theme)
                    .pr(px(16.))
                    .child(button(
                        "fullscreen-lyrics-mute",
                        symbol,
                        label.into(),
                        self.mute,
                    ))
                    .child(slider),
            )
    }
}

/// One of the round buttons that stand over the lyrics in the panel.
fn round(id: &'static str, symbol: Icon, label: SharedString, act: Act) -> impl IntoElement {
    div()
        .occlude()
        .rounded_full()
        .bg(white().opacity(FLAT))
        .child(
            IconButton::new(id, symbol, label)
                .size(ROUND)
                .icon_size(18.)
                .dense()
                .color(white())
                .on_click(move |_, window, cx| act(window, cx)),
        )
}

type Step = Choose<Option<i32>>;

/// `[−] +200 ms [+] [↺]`: how much later the lyrics run. `step` gets None for the way back to nothing.
#[derive(IntoElement)]
pub struct OffsetBar {
    pub offset_ms: i64,
    pub step: Step,
    pub ink: Hsla,
}

impl RenderOnce for OffsetBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let button = |id, symbol, label, by: Option<i32>| {
            let step = self.step.clone();
            IconButton::new(id, symbol, label)
                .dense()
                .color(self.ink)
                .on_click(move |_, window, cx| step(by, window, cx))
        };
        let signed = match self.offset_ms {
            offset if offset > 0 => format!("+{offset}"),
            offset => offset.to_string(),
        };
        let reset = transition(
            "lyrics-offset-moved",
            f32::from(self.offset_ms != 0),
            compose_tween(300),
            window,
            cx,
        );
        div()
            .id("lyrics-offset-bar")
            .test_support()
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .child(button(
                "lyrics-offset-less",
                Icon::Remove,
                "Show the lyrics earlier",
                Some(-OFFSET_STEP),
            ))
            .child(
                div().min_w(px(72.)).flex().justify_center().child(
                    Text::new(t!(lyrics_offset_value, signed.as_str()))
                        .role(Role::LabelSmall)
                        .color(self.ink)
                        .align(TextAlign::Center)
                        .lines(1),
                ),
            )
            .child(button(
                "lyrics-offset-more",
                Icon::Add,
                "Show the lyrics later",
                Some(OFFSET_STEP),
            ))
            .children((reset > 0.).then(|| {
                div()
                    .w(px(40. * reset))
                    .overflow_hidden()
                    .opacity(reset)
                    .child(button(
                        "lyrics-offset-reset",
                        Icon::RestartAlt,
                        "Reset the lyrics timing",
                        None,
                    ))
            }))
    }
}

/// [`OffsetBar`] on the white the Apple Music pages put their controls on.
pub fn flat_offset_bar(offset_ms: i64, step: Step) -> Div {
    div()
        .occlude()
        .rounded_full()
        .bg(white().opacity(FLAT))
        .child(OffsetBar {
            offset_ms,
            step,
            ink: white(),
        })
}

/// The button that opens the timing bar beside itself, for a page of lyrics that has no header to put one in.
#[derive(IntoElement)]
pub struct OffsetControl {
    pub offset_ms: i64,
    pub open: bool,
    /// Of glass, for the page that has the whole window.
    pub glass: bool,
    pub toggle: Act,
    pub step: Step,
}

impl RenderOnce for OffsetControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let shown = transition(
            "lyrics-offset-shown",
            f32::from(self.open),
            compose_tween(300),
            window,
            cx,
        );
        let label: SharedString = t!(lyrics_offset).into();
        let toggle = self.toggle;
        let button = if self.glass {
            let button = IconButton::new("lyrics-offset-open", Icon::AvTimer, label)
                .glass()
                .size(PILL)
                .color(white())
                .on_click(move |_, window, cx| toggle(window, cx));
            div().occlude().child(button).into_any_element()
        } else {
            round("lyrics-offset-open", Icon::AvTimer, label, toggle).into_any_element()
        };
        let bar = (shown > 0.).then(|| {
            let bar = if self.glass {
                pill(&theme).px(px(4.)).child(OffsetBar {
                    offset_ms: self.offset_ms,
                    step: self.step,
                    ink: white(),
                })
            } else {
                flat_offset_bar(self.offset_ms, self.step)
            };
            pad_inline(div(), 0., 8., rtl)
                .when(shown < 1., |el| el.layer_opacity(shown))
                .child(bar)
        });
        div()
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .children(bar)
            .child(button)
    }
}

/// The words the remote config puts under the lyrics. A press opens their link, the cross puts them away.
#[derive(IntoElement)]
pub struct PromoLine {
    pub text: SharedString,
    pub glass: bool,
    pub open: Act,
    pub close: Act,
}

impl RenderOnce for PromoLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let height = if self.glass { PILL } else { ROUND };
        let radius = height / 2.;
        let press = ControlInteraction::new("lyrics-promo".into(), window, cx);
        let layer = press.layer(
            div().absolute().inset_0().rounded(px(radius)),
            white(),
            window,
            cx,
        );
        let row = pad_inline(div(), 14., 0., rtl)
            .occlude()
            .h(px(height))
            .max_w_full()
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse());
        let row = if self.glass {
            press.glass(row, Glass::Pill, radius, true, 1., window, cx)
        } else {
            row.relative().rounded(px(radius)).bg(white().opacity(FLAT))
        };
        let (open, close) = (self.open, self.close);
        let row = row
            .child(layer)
            .child(icon(Icon::MicOff, 18., white()))
            .child(
                pad_inline(div(), 8., 6., rtl).min_w_0().child(
                    Text::new(self.text)
                        .role(Role::BodyMedium)
                        .color(white())
                        .lines(1),
                ),
            )
            .child(icon(Icon::ArrowOutward, 16., white()))
            .child(
                IconButton::new(
                    "lyrics-promo-close",
                    Icon::Close,
                    t!(customactivityoncrash_error_activity_error_details_close),
                )
                .size(height)
                .icon_size(16.)
                .dense()
                .color(white().opacity(0.7))
                .on_click(move |_, window, cx| {
                    take_click(cx);
                    close(window, cx);
                }),
            );
        press
            .bind(row.id("lyrics-promo").test_support())
            .on_click(super::super::guard(Box::new(move |_, window, cx| {
                open(window, cx)
            })))
    }
}

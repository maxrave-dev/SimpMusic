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

use crate::components::{Act, guard, pad_inline, reveal::Reveal};
use crate::theme::motion::Motion;
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};

const GUTTER: f32 = 20.;

/// The lyrics between the header and the dock. They have the page to themselves once the listener leaves it alone: the
/// dock goes, they grow into its place, and a touch brings it back.
#[derive(IntoElement)]
pub struct LyricsPage {
    pub header: AnyElement,
    pub lyrics: AnyElement,
    /// The round buttons over the lyrics, from the top down, and how far the last of them stands off the foot.
    pub buttons: Vec<AnyElement>,
    pub lift: f32,
    /// None under a style that has only borrowed the page.
    pub dock: Option<AnyElement>,
    pub controls: bool,
    /// A click on the page and not on a line of it.
    pub tap: Act,
    /// The lyrics were scrolled, which counts as reaching for the player.
    pub scrolled: Act,
}

impl RenderOnce for LyricsPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let shown = spring(
            "apple-lyrics-controls",
            f32::from(self.controls),
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let (tap, scrolled) = (self.tap, self.scrolled);
        let watch = canvas(
            |bounds, _, _| bounds,
            move |_, bounds, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    let moved = match event.delta {
                        ScrollDelta::Pixels(by) => by.y != px(0.),
                        ScrollDelta::Lines(by) => by.y != 0.,
                    };
                    if phase.capture() && moved && bounds.contains(&event.position) {
                        scrolled(window, cx);
                    }
                });
            },
        )
        .absolute()
        .inset_0();
        // Their column opens to the side reading starts on.
        let buttons = (shown > 0. && !self.buttons.is_empty()).then(|| {
            pad_inline(div(), 0., GUTTER, rtl)
                .absolute()
                .bottom(px(self.lift))
                .when(rtl, |el| el.left_0().items_start())
                .when(!rtl, |el| el.right_0().items_end())
                .flex()
                .flex_col()
                .gap(px(10.))
                .when(shown < 1., |el| el.layer_opacity(shown))
                .children(self.buttons)
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_shrink_0().pt(px(20.)).child(self.header))
            .child(
                div()
                    .id("apple-lyrics-area")
                    .test_support()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .on_click(guard(Box::new(move |_, window, cx| tap(window, cx))))
                    .child(watch)
                    .child(
                        div()
                            .size_full()
                            .fade_edges(px(28.), px(18.))
                            .child(self.lyrics),
                    )
                    .children(buttons),
            )
            .children(self.dock.map(|dock| {
                let dock = Reveal::new("apple-lyrics-dock", self.controls, dock);
                div().flex_shrink_0().child(dock)
            }))
    }
}

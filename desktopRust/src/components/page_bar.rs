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

//! The bar of a page that was opened from another: its name and the way back (SettingScreen.kt:3977 SettingTopBar).

use super::{Act, icon_button::IconButton, top_bar::TopBar};
use crate::{
    icons::Icon,
    theme::{Theme, motion::Motion},
};
use gpui_kit::{base::motion::transition, prelude::*, *};
use std::rc::Rc;

pub const HEIGHT: f32 = 64.;

#[derive(Clone, Copy, PartialEq)]
enum Ground {
    /// Rides in the page and scrolls away with it.
    Bare,
    /// Slides in over the page once its first part has gone.
    Pinned(bool),
    /// Always there, always frosted.
    Frosted,
}

#[derive(IntoElement)]
pub struct PageBar {
    id: SharedString,
    title: SharedString,
    ground: Ground,
    back: Act,
}

impl PageBar {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        back: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            ground: Ground::Bare,
            back: Rc::new(back),
        }
    }
    pub fn pinned(mut self, shown: bool) -> Self {
        self.ground = Ground::Pinned(shown);
        self
    }
    pub fn frosted(mut self) -> Self {
        self.ground = Ground::Frosted;
        self
    }
}

impl RenderOnce for PageBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let shown = match self.ground {
            Ground::Pinned(shown) => transition(
                (ElementId::from(self.id.clone()), "pinned"),
                if shown { 1. } else { 0. },
                Motion::Visibility.settle(),
                window,
                cx,
            )
            .clamp(0., 1.),
            _ => 1.,
        };
        if shown == 0. {
            return div().into_any_element();
        }
        let back = self.back;
        let button = IconButton::new(
            SharedString::from(format!("{}-back", self.id)),
            Icon::ArrowBackIosNew,
            "Back",
        )
        .size(32.)
        .fill()
        .color(c.on_surface)
        .on_click(move |_, window, cx| back(window, cx));
        let mut bar = TopBar::new(self.id, self.title).navigation(div().px(px(5.)).child(button));
        bar = match self.ground {
            Ground::Bare => bar,
            Ground::Pinned(_) => bar.tint(c.background, 0.3).scrolled(true),
            Ground::Frosted => bar.scrolled(true).marquee(),
        };
        div()
            .relative()
            .w_full()
            .h(px(HEIGHT))
            // slideInVertically: from half its own height above.
            .top(px(-(1. - shown) * HEIGHT / 2.))
            .when(shown < 1., |el| el.layer_opacity(shown))
            .child(bar)
            .into_any_element()
    }
}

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

use super::{progress::Progress, surface::Surface};
use crate::{
    t,
    theme::{Theme, motion::Motion},
};
use gpui_kit::{base::motion::spring, prelude::*, *};

/// The ring a PullToRefreshBox lowers from under a page's bar while it loads. A wheel cannot pull it down, so on
/// Desktop loading is the only time it shows.
#[derive(IntoElement)]
pub struct RefreshIndicator {
    id: ElementId,
    top: f32,
    reach: f32,
    refreshing: bool,
}

impl RefreshIndicator {
    /// `top` is where the bar ends and `reach` how far below that the ring ends.
    pub fn new(id: impl Into<ElementId>, top: f32, reach: f32, refreshing: bool) -> Self {
        Self {
            id: id.into(),
            top,
            reach,
            refreshing,
        }
    }
}

impl RenderOnce for RefreshIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lowered = spring(
            (self.id.clone(), "lowered"),
            if self.refreshing { 1_f32 } else { 0. },
            Motion::Default.spring(),
            window,
            cx,
        );
        let c = Theme::current(cx).scheme;
        // Nothing of it shows above where it comes from (PullToRefresh.kt IndicatorBox).
        div()
            .absolute()
            .top(px(self.top))
            .left_0()
            .right_0()
            .h(px(self.reach + 8.))
            .overflow_hidden()
            .children((lowered > 0.01).then(|| {
                div()
                    .absolute()
                    .top(px(self.reach * lowered - 40.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        Surface::new()
                            .size(40., 40.)
                            .radius(20.)
                            .fill(c.surface_container_high)
                            .elevation(3.)
                            .child(
                                div()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Progress::circular(self.id, t!(loading))
                                            .extent(16.)
                                            .stroke(2.5)
                                            .color(c.on_surface_variant),
                                    ),
                            ),
                    )
            }))
    }
}

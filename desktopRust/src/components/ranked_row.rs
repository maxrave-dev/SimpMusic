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

use super::{Click, button::Clickable, text::Text};
use crate::{
    artwork::Picture,
    theme::{
        Theme,
        metrics::{ARTWORK_RADIUS, MEDIA_CARD_RADIUS},
        typography::Role,
    },
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::time::Duration;

const PICTURE: f32 = 60.;

/// One row of a ranking (AdapterItems.kt ItemArtistChart): an artist with a round picture, or a show with a cover.
#[derive(IntoElement)]
pub struct RankedRow {
    id: ElementId,
    rank: SharedString,
    title: SharedString,
    detail: SharedString,
    picture: Picture,
    round: bool,
    width: f32,
    click: Click,
}

impl RankedRow {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        title: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            rank: SharedString::default(),
            title: title.into(),
            detail: SharedString::default(),
            picture: Picture::None,
            round: false,
            width,
            click: Box::new(click),
        }
    }
    pub fn rank(mut self, rank: impl Into<SharedString>) -> Self {
        self.rank = rank.into();
        self
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = detail.into();
        self
    }
    pub fn picture(mut self, picture: Picture, round: bool) -> Self {
        self.picture = picture;
        self.round = round;
        self
    }
}

impl RenderOnce for RankedRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let face = div()
            .relative()
            .w(px(self.width))
            .h(px(80.))
            .p(px(10.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                super::pad_inline(div(), 0., 20., rtl)
                    .flex_shrink_0()
                    .child(
                        Text::new(self.rank)
                            .role(Role::TitleLarge)
                            .align(TextAlign::Center),
                    ),
            )
            .child(
                div()
                    .size(px(PICTURE))
                    .flex_shrink_0()
                    .child(self.picture.paint(
                        "ranked-picture",
                        if self.round {
                            PICTURE / 2.
                        } else {
                            ARTWORK_RADIUS
                        },
                    )),
            )
            .child(
                super::pad_inline(div(), 15., 0., rtl).min_w_0().child(
                    div()
                        .w(px(160.))
                        .max_w_full()
                        .child(
                            Text::new(self.title.clone())
                                .role(Role::TitleSmall)
                                .lines(2),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .when(rtl, |d| d.flex_row_reverse())
                                .child(
                                    Text::new(self.detail).role(Role::BodySmall).marquee_timing(
                                        "ranked-detail",
                                        3,
                                        25.,
                                        Duration::from_millis(2000),
                                    ),
                                ),
                        ),
                ),
            );
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: Theme::current(cx).scheme.on_surface,
            radius: MEDIA_CARD_RADIUS,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
    }
}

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
    artwork::{Artwork, Lean, Picture, playlist_gradient},
    effects,
    theme::{
        Theme,
        color::{
            CHART_BORDER, CHART_BORDER_LIGHT, CHART_FILL, CHART_FILL_LIGHT, CHART_INK,
            CHART_INK_LIGHT,
        },
        metrics::ARTWORK_RADIUS,
        typography::Role,
    },
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

const COVER: f32 = 64.;
const LEAN: Lean = Lean {
    degrees: 25., // MoodCategoryCard.kt:115
    radius: ARTWORK_RADIUS,
};

/// A mood or a genre: its own two colours, and a cover leaning out of the corner once there is one.
#[derive(IntoElement)]
pub struct CategoryCard {
    id: ElementId,
    title: SharedString,
    artwork: Entity<Artwork>,
    cover: Option<SharedString>,
    action: Click,
}

impl CategoryCard {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        artwork: Entity<Artwork>,
        cover: Option<SharedString>,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            artwork,
            cover,
            action: Box::new(action),
        }
    }
}

impl RenderOnce for CategoryCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (from, to) = playlist_gradient(&self.title);
        let cover = self.cover.and_then(|url| {
            self.artwork
                .update(cx, |art, cx| art.tilted(&url, COVER, LEAN, window, cx))
        });
        let scale = window.scale_factor();
        // The corner opposite the title; every measure is a share of the tile's height, half its width.
        let badge = div()
            .absolute()
            .top(relative(0.09))
            .when(rtl, |d| d.left(relative(0.045)))
            .when(!rtl, |d| d.right(relative(0.045)))
            .w(relative(0.09))
            .aspect_ratio(1.)
            .rounded_full()
            .bg(white())
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("playlist-monochrome")
                    .size(relative(1.5))
                    .text_color(black().opacity(0.2)),
            );
        let cover = cover.map(|image| {
            // Its middle stands 8 further out and 12 further down than a cover in the corner would have it.
            let side = image.size(0).width.0 as f32 / scale;
            let (across, down) = (COVER / 2. - 8. - side / 2., COVER / 2. - 12. - side / 2.);
            div()
                .absolute()
                .bottom(px(down))
                .when(rtl, |d| d.left(px(across)))
                .when(!rtl, |d| d.right(px(across)))
                .size(px(side))
                .child(Picture::Image(image).paint("cover", 0.))
        });
        let title = super::pad_inline(div(), 12., 72., rtl).pt(px(12.)).child(
            Text::new(self.title.clone())
                .role(Role::TitleSmall)
                .color(white())
                .lines(2),
        );
        let face = effects::clip_corners(div().relative().w_full().aspect_ratio(2.), 10.)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(effects::angled_tint(from, to, 45.)),
            )
            .child(badge)
            .children(cover)
            .child(title);
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: Theme::current(cx).content,
            radius: 10.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.action),
        }
        .render(window, cx)
        .w_full()
    }
}

/// The way to SimpMusic's own chart, on the web. Its words are not in the app's strings.
#[derive(IntoElement)]
pub struct ChartButton;

impl RenderOnce for ChartButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const LABEL: &str = "Introducing SimpMusic Chart";
        let theme = Theme::current(cx);
        let [fill, border, ink] = if theme.dark {
            [CHART_FILL, CHART_BORDER, CHART_INK]
        } else {
            [CHART_FILL_LIGHT, CHART_BORDER_LIGHT, CHART_INK_LIGHT]
        }
        .map(|color| Hsla::from(rgb(color)));
        let face = div()
            .relative()
            .px(px(20.))
            .py(px(12.))
            .rounded(px(24.))
            .bg(fill)
            .flex()
            .items_center()
            .gap(px(8.))
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(super::state_shape(24.).border_1().border_color(border))
            .child(Text::new("✨").role(Role::BodyMedium))
            .child(Text::new(LABEL).role(Role::BodyMedium).color(ink));
        Clickable {
            id: "simpmusic-chart".into(),
            label: LABEL.into(),
            face,
            ink: theme.content,
            radius: 24.,
            dense: false,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(|_, _, cx| {
                cx.open_url("https://chart.simpmusic.org")
            })),
        }
        .render(window, cx)
        .flex()
        .items_center()
    }
}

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
    Click,
    button::Clickable,
    overlay::Anchor,
    text::Text,
    window_bar::{ROUND, raised},
};
use crate::{
    artwork::{Artwork, Picture},
    effects,
    icons::{Icon, icon},
    theme::{
        Theme, color,
        motion::{smoothstep, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection,
        motion::{Interpolate, transition},
    },
    prelude::*,
    *,
};

#[derive(Clone)]
pub struct Avatar {
    pub name: SharedString,
    pub url: Option<SharedString>,
    pub artwork: Entity<Artwork>,
}

impl Avatar {
    fn picture(&self, id: &'static str, size: f32, theme: &Theme) -> Div {
        let frame = div()
            .size(px(size))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full();
        if let Some(url) = &self.url {
            frame.child(Picture::Remote(self.artwork.clone(), url.clone()).paint(id, size / 2.))
        } else {
            frame.bg(theme.scheme.surface_container_highest).child(icon(
                Icon::Person,
                size * 0.6,
                theme.scheme.on_surface_variant,
            ))
        }
    }
}

#[derive(IntoElement)]
pub struct AccountButton {
    pub avatar: Avatar,
    pub click: Click,
}

impl RenderOnce for AccountButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let face = div()
            .size(px(ROUND))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .child(self.avatar.picture("account-cover", 34., &theme));
        let button = Clickable {
            id: "home-account".into(),
            label: self.avatar.name,
            face,
            ink: theme.scheme.on_surface,
            radius: ROUND / 2.,
            dense: true,
            disabled: false,
            glass: theme.appearance.liquid_glass,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx);
        raised(&theme, button)
    }
}

#[derive(IntoElement)]
pub struct AccountGreeting {
    pub avatar: Avatar,
    pub greeting: &'static str,
}

impl RenderOnce for AccountGreeting {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .px(px(16.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(
                self.avatar
                    .picture("account-menu-cover", 40., &Theme::current(cx))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.avatar.name).role(Role::TitleSmall).lines(1))
                    .child(Text::new(self.greeting).role(Role::BodySmall)),
            )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Tint(pub Hsla);
impl Interpolate for Tint {
    fn interpolate(&self, target: &Self, progress: f32) -> Self {
        Self(color::lerp(self.0, target.0, progress))
    }
}

/// How much of a cover's colour Home keeps on a dark page.
pub(super) const HOME_GLOW: f32 = 0.3;

/// A colour as the light behind a page: `deep` of it on dark, a pastel on light.
pub(super) fn glow_tone(seed: Hsla, dark: bool, deep: f32) -> Hsla {
    if !dark {
        return color::lerp(seed, white(), 0.85);
    }
    let seed = Rgba::from(seed);
    Rgba {
        r: seed.r * deep,
        g: seed.g * deep,
        b: seed.b * deep,
        a: seed.a,
    }
    .into()
}

#[derive(IntoElement)]
pub struct HomeGlow {
    pub artwork: Entity<Artwork>,
    pub cover: Option<SharedString>,
    pub backdrop: Option<SharedString>,
    pub measure: Anchor,
}

impl RenderOnce for HomeGlow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let page = theme.panel_bg();
        let cover = self
            .cover
            .filter(|url| url.starts_with("https://") || url.starts_with("http://"));
        let seed = cover.and_then(|url| {
            self.artwork
                .update(cx, |art, cx| art.dominant(&url, window, cx))
        });
        let target = seed.map_or(page, |seed| {
            glow_tone(rgb(seed).into(), theme.dark, HOME_GLOW)
        });
        let tint = transition(
            "home-glow",
            Tint(target),
            tween(500, smoothstep),
            window,
            cx,
        )
        .0;
        let scale = window.scale_factor();
        let bounds = self.measure.bounds();
        let backdrop = self
            .backdrop
            .filter(|url| url.starts_with("https://") || url.starts_with("http://"));
        let image = bounds.zip(backdrop.as_ref()).and_then(|(bounds, url)| {
            self.artwork.update(cx, |art, cx| {
                art.loaded_backdrop(
                    url,
                    (f32::from(bounds.size.width) * scale).ceil().max(1.) as u32,
                    (f32::from(bounds.size.height) * scale).ceil().max(1.) as u32,
                    window,
                    cx,
                )
            })
        });
        let fade = transition(
            ("home-backdrop-fade", backdrop.unwrap_or_default()),
            if image.is_some() { 1. } else { 0. },
            tween(550, smoothstep),
            window,
            cx,
        );
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom(px(-140.))
            .child(self.measure.measure())
            .child(effects::angled_tint(tint, page, 25.))
            .children(image.map(|art| {
                let layer = div()
                    .size_full()
                    .relative()
                    .child(Picture::Image(art).paint("home-backdrop", 0.))
                    .child(div().absolute().inset_0().child(effects::angled_tint(
                        page.opacity(0.6),
                        page,
                        25.,
                    )));
                effects::group_opacity(layer, fade).absolute().inset_0()
            }))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(relative(0.6))
                    .child(effects::scrim(page.opacity(0.), page)),
            )
    }
}

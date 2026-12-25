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

use super::home_header::{HOME_GLOW, Tint, glow_tone};
use crate::{
    artwork::Artwork,
    effects,
    theme::{
        Theme,
        motion::{smoothstep, tween},
    },
};
use gpui_kit::{base::motion::transition, *};

const HEIGHT: f32 = 360.; // AmbientThemeGlow.kt:69

/// The light at the top of a page, from the page's first cover; it leaves with what scrolls.
#[derive(IntoElement)]
pub struct AmbientGlow {
    pub artwork: Entity<Artwork>,
    pub cover: Option<SharedString>,
    pub scrolled: Pixels,
}

impl RenderOnce for AmbientGlow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let seed = self
            .cover
            .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
            .and_then(|url| {
                self.artwork
                    .update(cx, |art, cx| art.dominant(&url, window, cx))
            })
            .map_or(theme.scheme.background, |seed| rgb(seed).into());
        ambient_glow("ambient-glow", seed, self.scrolled, window, cx)
    }
}

pub fn ambient_glow(
    id: &'static str,
    seed: Hsla,
    scrolled: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = Theme::current(cx);
    let page = theme.panel_bg();
    let tone = transition(
        id,
        Tint(glow_tone(seed, theme.dark, HOME_GLOW)),
        tween(500, smoothstep),
        window,
        cx,
    )
    .0;
    if scrolled >= px(HEIGHT) {
        return div();
    }
    light(tone, page).top(-scrolled)
}

/// The theme's own tone over a page without a cover of its own (AmbientThemeGlow.kt). A pastel primary at Home's
/// strength would be nearly black.
pub fn theme_glow(scrolled: Pixels, cx: &App) -> Div {
    let theme = Theme::current(cx);
    if scrolled >= px(HEIGHT) {
        return div();
    }
    let tone = glow_tone(theme.scheme.primary, theme.dark, 0.45);
    light(tone, theme.panel_bg()).top(-scrolled)
}

/// `tone` across the top of a page, melting into it.
pub(super) fn light(tone: Hsla, page: Hsla) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(HEIGHT))
        .child(effects::angled_tint(tone, page, 25.))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(180.))
                .child(effects::scrim(page.opacity(0.), page)),
        )
}

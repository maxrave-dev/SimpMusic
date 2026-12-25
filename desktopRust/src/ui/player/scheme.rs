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

//! The colours of the styles that take a whole scheme from the cover (NowPlayingExpressiveTheme).

use super::NowPlaying;
use crate::{
    theme::{self, Theme, color::SEED, motion::fade_seed},
    ui::session,
};
use gpui_kit::*;

/// How long one song's colours take to turn into the next one's.
const GLIDE: u64 = 800;

/// The theme the view being drawn takes from the cover, which has to be told to `Artwork::begin` before. While the next
/// cover is on its way the colours stay.
pub(super) fn theme(now: &Entity<NowPlaying>, window: &mut Window, cx: &mut App) -> Theme {
    let cover = now.read(cx).player.artwork_url.clone();
    let read = match cover {
        Some(url) => session::artwork(cx).update(cx, |art, cx| art.material_seed(&url, window, cx)),
        None => Some(SEED),
    };
    let held = window.use_keyed_state("cover-seed", cx, |_, _| SEED);
    let seed = held.update(cx, |held, _| {
        *held = read.unwrap_or(*held);
        *held
    });
    let seed = fade_seed("cover-scheme", seed, GLIDE, window, cx);
    Theme::current(cx).from_artwork(seed)
}

/// What `draw` makes, in those colours. For a page that is drawn in others.
#[derive(IntoElement)]
pub(super) struct Covered {
    pub now: Entity<NowPlaying>,
    pub draw: fn(&Entity<NowPlaying>, f32, &mut App) -> AnyElement,
    pub width: f32,
}

impl RenderOnce for Covered {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(&self.now, window, cx);
        let content = theme::within(theme.clone(), || (self.draw)(&self.now, self.width, cx));
        theme::scoped(theme, content)
    }
}

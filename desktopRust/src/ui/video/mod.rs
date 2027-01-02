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

//! Moving pictures: the video of a song, its canvas, animated artwork. mpv runs in the server and its frames come
//! through a file both processes map.

mod feed;
mod fullscreen;
pub mod places;
pub mod ring;
mod said;
mod stage;

pub use feed::{Source, Video};
pub(crate) use fullscreen::FullscreenVideo;
pub use said::{Lines, Place};
pub use stage::{Stage, scrolled};

use crate::ui::player::NowPlaying;
use gpui_kit::*;

struct Videos {
    stage: Entity<Stage>,
}
impl Global for Videos {}

pub(crate) fn install(now: &Entity<NowPlaying>, cx: &mut App) -> Entity<Stage> {
    let stage = cx.new(|cx| Stage::new(now.clone(), cx));
    cx.set_global(Videos {
        stage: stage.clone(),
    });
    stage
}

pub fn stage(cx: &App) -> Entity<Stage> {
    cx.global::<Videos>().stage.clone()
}

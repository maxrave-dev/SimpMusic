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

//! What the SoundCloud style of Now Playing is made of (NowPlayingContentSoundCloud.kt and content/soundcloud). All of
//! it reads the scheme made from the cover, which the page around it has to set.

mod card;
mod labels;
mod lower;
mod sleeve;
mod waveform;

pub use card::{Actions, Card, Corner, CornerButton, Page, PauseControls, ScrubTime};
pub use labels::{Label, Labels};
pub use lower::{CommentBox, Lower, Moment, Said, Status};
pub use sleeve::Sleeve;
pub use waveform::{Scrub, Waveform};

use super::{Act, Click, take_click};

const PADDING: f32 = 16.;

/// The click of a button on the card, which is a button itself.
fn on_card(act: Act) -> Click {
    Box::new(move |_, window, cx| {
        take_click(cx);
        act(window, cx);
    })
}

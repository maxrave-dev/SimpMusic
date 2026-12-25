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

//! What the Material 3 Expressive style of Now Playing is made of (NowPlayingContentM3Expressive.kt,
//! NowPlayingExpressiveCards.kt and content/expressive). All of it reads the scheme made from the cover, which the page
//! around it has to set.

mod cards;
mod group;
mod top_bar;
mod transport;
mod wavy;

pub use cards::{ArtworkCard, Page};
pub use group::{ConnectedGroup, Slot};
pub use top_bar::TopBar;
pub use transport::Transport;
pub use wavy::{Times, WavySeekBar};

const GUTTER: f32 = 20.;

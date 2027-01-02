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

//! Speed dial: what it holds after `Client::home` brought it, and what menus know of what is pinned (HomeRoutes.kt).

use super::{Client, Request};
use crate::models::speed_dial::{Held, Pin, PinKind, Pinned};
use serde_json::json;

pub fn held(client: &Client) -> Request<Held> {
    client.get("/speed-dial", &[])
}

pub fn pinned(client: &Client, pin: &Pin) -> Request<Pinned> {
    client.get(
        "/speed-dial/pin",
        &[("kind", kind(pin.kind)), ("id", &pin.id)],
    )
}

pub fn set_pinned(client: &Client, pin: &Pin, pinned: bool) -> Request<Pinned> {
    client.post_for("/speed-dial/pin", &json!({ "pin": pin, "pinned": pinned }))
}

fn kind(kind: PinKind) -> &'static str {
    match kind {
        PinKind::Song => "SONG",
        PinKind::Album => "ALBUM",
        PinKind::Playlist => "PLAYLIST",
        PinKind::Artist => "ARTIST",
        PinKind::Podcast => "PODCAST",
        PinKind::LocalPlaylist => "LOCAL_PLAYLIST",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_goes_by_one_name_wherever_it_is_sent() {
        for of in [
            PinKind::Song,
            PinKind::Album,
            PinKind::Playlist,
            PinKind::Artist,
            PinKind::Podcast,
            PinKind::LocalPlaylist,
        ] {
            assert_eq!(json!(of), kind(of));
        }
    }
}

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

use super::{Client, Request};
use crate::models::artist::{ArtistPage, Followed, Logo, Motion, Yours};
use serde_json::json;

pub fn page(client: &Client, id: &str) -> Request<ArtistPage> {
    client.get("/artist", &[("id", id)])
}

/// The artist's name as a picture.
pub fn logo(client: &Client, id: &str, name: &str) -> Request<Option<Logo>> {
    client.get("/artist/logo", &[("id", id), ("name", name)])
}

/// Whether the artist has a clip.
pub fn motion(client: &Client, id: &str) -> Request<Motion> {
    client.get("/artist/motion", &[("id", id)])
}

/// The songs liked and the time listened.
pub fn yours(client: &Client, id: &str) -> Request<Yours> {
    client.get("/artist/yours", &[("id", id)])
}

pub fn follow(client: &Client, id: &str, followed: bool) -> Request<Followed> {
    client.post_for("/artist/follow", &json!({ "id": id, "followed": followed }))
}

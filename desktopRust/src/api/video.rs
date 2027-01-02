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

use super::{Client, Lines, Request};
use serde::Deserialize;
use serde_json::json;

/// Where the frames are, the newest one and the shape of the video.
#[derive(Deserialize)]
pub struct State {
    pub path: Option<String>,
    /// 0 while there is none.
    pub frame: u32,
    pub aspect: Option<f32>,
}

/// Draws a video for as long as this is read. `source` is "player", "canvas" or "artist", the last two with an `id`.
pub fn frames(
    client: &Client,
    watch: &str,
    (source, id): (&str, &str),
    crop: bool,
    (width, height): (u32, u32),
) -> Lines<State> {
    client.lines(
        "/video/frames",
        &[
            ("watch", watch),
            ("source", source),
            ("id", id),
            ("crop", if crop { "true" } else { "false" }),
            ("width", &width.to_string()),
            ("height", &height.to_string()),
        ],
    )
}

pub fn resize(client: &Client, watch: &str, (width, height): (u32, u32)) -> Request<()> {
    client.post(
        "/video/size",
        &json!({ "watch": watch, "width": width, "height": height }),
    )
}

pub fn close(client: &Client, watch: &str) -> Request<()> {
    client.post("/video/close", &json!({ "watch": watch }))
}

/// The canvas of a song: a clip or a picture for the whole page, or animated artwork in a frame of its own.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Canvas {
    pub is_video: bool,
    pub is_animated_artwork: bool,
    /// The canvas itself when it does not move. The address of a clip never leaves the server.
    pub picture: Option<String>,
    /// What stands in for a clip until it plays.
    pub still: Option<String>,
}

pub fn canvas(client: &Client, id: &str, seconds: i64) -> Request<Option<Canvas>> {
    client.get("/canvas", &[("id", id), ("seconds", &seconds.to_string())])
}

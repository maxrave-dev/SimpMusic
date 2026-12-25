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

use super::session;
use crate::{
    api::playback::{self, Queue},
    models::track::Track,
    t,
};
use gpui_kit::App;

pub fn queue(queue: Queue, cx: &mut App) {
    send_queue(queue, false, cx);
}

pub fn shuffle(queue: Queue, cx: &mut App) {
    send_queue(queue, true, cx);
}

fn send_queue(queue: Queue, shuffle: bool, cx: &mut App) {
    if let Some(client) = session::client(cx) {
        playback::queue(&client, queue, shuffle);
    } else {
        session::toast(t!(unavailable), cx);
    }
}

pub fn radio(track: Track, cx: &mut App) {
    let name = radio_name(&track.title);
    send_track(track, Some(name), cx);
}

/// What the queue of a song's radio is called.
pub fn radio_name(title: &str) -> String {
    format!("\"{title}\" {}", t!(radio))
}

/// A song's radio in a queue called `name` rather than after the song.
pub fn radio_from(track: Track, name: String, cx: &mut App) {
    send_track(track, Some(name), cx);
}

fn send_track(track: Track, name: Option<String>, cx: &mut App) {
    if let Some(client) = session::client(cx) {
        playback::track(&client, track, name);
    } else {
        session::toast(t!(unavailable), cx);
    }
}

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

use super::track::Track;
use serde::{Deserialize, Serialize};

/// What the server says of the queue. Its songs are read apart, whenever `revision` moves on.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QueueState {
    pub revision: u64,
    /// The player's own place in the queue, shuffled when the queue is.
    pub index: i32,
    pub name: Option<String>,
    pub is_radio: bool,
    pub is_endless: bool,
    pub can_load_more: bool,
    pub is_loading_more: bool,
    #[serde(default)]
    pub playing_row_id: Option<i64>,
    #[serde(default)]
    pub undo_count: usize,
    #[serde(default)]
    pub from_queue: bool,
}

impl Default for QueueState {
    fn default() -> Self {
        Self {
            revision: 0,
            index: -1,
            name: None,
            is_radio: false,
            is_endless: false,
            can_load_more: false,
            is_loading_more: false,
            playing_row_id: None,
            undo_count: 0,
            from_queue: false,
        }
    }
}

#[derive(Deserialize)]
pub struct Queue {
    pub revision: u64,
    pub tracks: Vec<Track>,
}

/// The Now Playing style picked in Settings.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Style {
    AppleMusic,
    #[serde(rename = "M3_EXPRESSIVE")]
    Expressive,
    #[serde(rename = "SOUNDCLOUD")]
    SoundCloud,
    #[default]
    #[serde(other)]
    Classic,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub style: Style,
    pub signed_in: bool,
    pub show_video: bool,
    pub is_remote: bool,
    pub remote_name: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Outputs {
    pub outputs: Vec<Output>,
    pub receivers: Vec<Receiver>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub id: String,
    pub name: String,
    pub kind: OutputKind,
    pub is_active: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OutputKind {
    DeviceSpeaker,
    Wired,
    Bluetooth,
    Usb,
    Hdmi,
    #[serde(other)]
    Other,
}

/// A receiver on the home network.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Receiver {
    pub id: String,
    pub name: String,
    pub kind: ReceiverKind,
    pub is_connected: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum ReceiverKind {
    #[serde(rename = "GOOGLE_CAST")]
    GoogleCast,
    #[serde(rename = "DLNA")]
    Dlna,
    #[serde(rename = "SONOS")]
    Sonos,
    #[serde(rename = "FCAST")]
    Fcast,
}

/// How far saving the song to a file has come; the parts run from 0 to 1.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub audio: f32,
    pub video: f32,
    /// In kB a second.
    pub speed: u32,
    pub error: String,
    pub is_merging: bool,
    pub is_error: bool,
    pub is_done: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SongInfo {
    pub author: Option<String>,
    pub author_id: Option<String>,
    pub author_thumbnail: Option<String>,
    pub description: Option<String>,
    pub subscribers: Option<String>,
    pub view_count: Option<i64>,
    pub upload_date: Option<String>,
    pub like: Option<i64>,
    pub dislike: Option<i64>,
}

/// What the Info sheet adds to the player: the song's row and the stream it plays from.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SongDetails {
    pub album: Option<String>,
    /// None while the song's genres were never looked up.
    pub genres: Option<Vec<Genre>>,
    pub format: Option<Format>,
    pub extract_source: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Genre {
    pub label: String,
    pub radio_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Format {
    pub itag: i32,
    pub mime_type: Option<String>,
    pub codecs: Option<String>,
    pub bitrate: Option<i32>,
    pub bpm: Option<i32>,
    pub music_key: Option<String>,
    pub key_scale: Option<String>,
}

/// The song's rating on the signed-in YouTube account.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Rating {
    Like,
    Dislike,
    #[default]
    Indifferent,
}

#[derive(Deserialize)]
pub struct SongRating {
    pub rating: Rating,
}

#[derive(Deserialize)]
pub struct Rated {
    pub status: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_style_is_the_classic_one() {
        for (name, style) in [
            ("SPOTIFY", Style::Classic),
            ("APPLE_MUSIC", Style::AppleMusic),
            ("M3_EXPRESSIVE", Style::Expressive),
            ("SOUNDCLOUD", Style::SoundCloud),
            ("ANOTHER", Style::Classic),
        ] {
            let parsed: Style = serde_json::from_value(name.into()).unwrap();
            assert_eq!(parsed, style, "{name}");
        }
    }

    #[test]
    fn outputs_read_the_kinds_the_server_names() {
        let outputs: Outputs = serde_json::from_str(
            r#"{"outputs":[{"id":"a","name":"","kind":"DEVICE_SPEAKER","isActive":true},{"id":"b","name":"TV","kind":"LATER","isActive":false}],
                "receivers":[{"id":"c","name":"Kitchen","kind":"SONOS","isConnected":false}]}"#,
        )
        .unwrap();
        assert_eq!(outputs.outputs[0].kind, OutputKind::DeviceSpeaker);
        assert_eq!(outputs.outputs[1].kind, OutputKind::Other);
        assert_eq!(outputs.receivers[0].kind, ReceiverKind::Sonos);
    }
}

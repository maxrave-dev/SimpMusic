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
use serde::Deserialize;

/// The order a local playlist is shown and played in (FilterState.kt).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(from = "String")]
pub enum Order {
    CustomOrder,
    NewerFirst,
    #[default]
    OlderFirst,
    Title,
}

impl From<String> for Order {
    fn from(name: String) -> Self {
        [Self::CustomOrder, Self::NewerFirst, Self::Title]
            .into_iter()
            .find(|order| order.name() == name)
            .unwrap_or_default()
    }
}

impl Order {
    pub fn name(self) -> &'static str {
        match self {
            Self::CustomOrder => "custom_order",
            Self::NewerFirst => "newer_first",
            Self::OlderFirst => "older_first",
            Self::Title => "title",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::CustomOrder => crate::t!(custom_order),
            Self::NewerFirst => crate::t!(newer_first),
            Self::OlderFirst => crate::t!(older_first),
            Self::Title => crate::t!(title),
        }
    }
}

/// A local playlist's own row.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPage {
    pub title: String,
    pub thumbnail: Option<String>,
    pub created_at: String,
    pub download_state: i32,
    pub synced: bool,
    /// Synced, or on its way there.
    pub linked: bool,
    pub youtube_id: Option<String>,
    pub track_count: usize,
    pub sort: Order,
}

#[derive(Deserialize)]
#[serde(from = "Wire")]
pub struct Row(pub Track);

#[derive(Deserialize)]
struct Wire {
    row: i64,
    track: Track,
}

impl From<Wire> for Row {
    fn from(wire: Wire) -> Self {
        Self(Track {
            row: Some(wire.row),
            ..wire.track
        })
    }
}

/// One page of the playlist's songs; `next` asks for the one after it.
#[derive(Deserialize)]
pub struct Rows {
    pub rows: Vec<Row>,
    pub next: Option<String>,
}

/// Songs YouTube suggests for a synced playlist; `reload` asks for others.
#[derive(Clone, Deserialize)]
pub struct Suggestions {
    pub reload: String,
    pub tracks: Vec<Track>,
}

#[derive(Deserialize)]
pub struct Added {
    pub message: String,
    pub row: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnYouTube {
    pub youtube_id: String,
}

#[derive(Deserialize)]
pub struct Done {
    pub done: bool,
}

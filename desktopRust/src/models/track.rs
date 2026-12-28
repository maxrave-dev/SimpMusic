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

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub album: Option<Album>,
    pub artists: Option<Vec<Artist>>,
    pub duration: Option<String>,
    pub duration_seconds: Option<i32>,
    pub is_available: bool,
    pub is_explicit: bool,
    pub like_status: Option<String>,
    pub thumbnails: Option<Vec<Thumbnail>>,
    pub title: String,
    pub video_id: String,
    pub video_type: Option<String>,
    pub category: Option<String>,
    pub feedback_tokens: Option<FeedbackTokens>,
    pub result_type: Option<String>,
    pub year: Option<String>,
    pub views: Option<String>,
    #[serde(default, skip_serializing)]
    pub queue_source: QueueSource,
    #[serde(default, skip_serializing)]
    pub row_id: i64,
    /// The row of a local playlist it stands in, which tells two copies of one song apart.
    #[serde(skip)]
    pub row: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QueueSource {
    Queued,
    #[default]
    Context,
    Recommended,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Album {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Artist {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Thumbnail {
    pub height: i32,
    pub url: String,
    pub width: i32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FeedbackTokens {
    pub add: Option<String>,
    pub remove: Option<String>,
}

impl Track {
    pub fn is_live(&self) -> bool {
        self.result_type.as_deref() == Some("LIVE")
    }

    /// Whether picking one picks the other.
    pub fn is_same(&self, other: &Self) -> bool {
        self.video_id == other.video_id && self.row == other.row
    }

    pub fn artist_names(&self) -> String {
        let mut names = String::new();
        for (index, artist) in self.artists.iter().flatten().enumerate() {
            if index != 0 {
                names.push_str(", ");
            }
            names.push_str(&artist.name);
        }
        names
    }
}

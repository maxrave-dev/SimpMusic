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

/// YouTube's own playlist of the songs liked there, and the picture it has.
pub const LIKED_MUSIC: &str = "LM";
pub const LIKED_MUSIC_COVER: &str =
    "https://www.gstatic.com/youtube/media/ytm/images/pbg/liked-songs-delhi-1200.png";

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub favorite: u32,
    pub downloaded: u32,
    pub most_played: u32,
    pub items: Vec<Item>,
    pub collapsed: bool,
    pub show_analytics: bool,
    pub show_mix_for_you: bool,
}

impl Library {
    /// Mix for you is there for whoever is signed in to YouTube, and for nobody else (LibraryRoutes.kt).
    pub fn signed_in(&self) -> bool {
        self.show_mix_for_you
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Kind {
    Playlist,
    Artist,
    Album,
    Podcast,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Playlist, Self::Artist, Self::Album, Self::Podcast];
    pub fn label(self) -> &'static str {
        match self {
            Self::Playlist => crate::t!(playlist),
            Self::Artist => crate::t!(artist),
            Self::Album => crate::t!(album),
            Self::Podcast => crate::t!(podcast),
        }
    }
    pub fn plural(self) -> &'static str {
        match self {
            Self::Playlist => crate::t!(playlists),
            Self::Artist => crate::t!(artists),
            Self::Album => crate::t!(albums),
            Self::Podcast => crate::t!(podcasts),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub key: String,
    pub kind: Kind,
    pub title: String,
    pub subtitle: Option<String>,
    pub track_count: Option<u32>,
    pub thumbnail: Option<String>,
    pub added_at: String,
    pub open_id: String,
    pub queue_id: Option<String>,
    #[serde(default)]
    pub is_local: bool,
}

/// What the card on top of the downloaded songs says.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
pub struct Downloading {
    pub active: usize,
    pub paused: usize,
    pub failed: usize,
}

/// One of the lists the library makes itself. `name` is the artist's whose songs they are.
#[derive(Deserialize)]
pub struct SongList {
    pub songs: Vec<Track>,
    pub name: Option<String>,
}

#[derive(Clone, Deserialize, PartialEq)]
pub struct ArtistRow {
    pub id: String,
    pub name: String,
    pub thumbnail: Option<String>,
}

#[derive(Deserialize)]
pub struct PlayedTrack {
    pub track: Track,
    pub seconds: i64,
    pub plays: u32,
}

#[derive(Deserialize)]
pub struct PlayedArtist {
    pub artist: ArtistRow,
    pub plays: u32,
}

#[derive(Clone, Deserialize, PartialEq)]
pub struct PlayedAlbum {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub year: Option<String>,
    pub thumbnail: Option<String>,
    pub plays: u32,
}

pub fn song_count(count: u32) -> String {
    crate::tn!(liked_songs_count, count, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn library_accepts_nullable_artist_metadata_and_all_kinds() {
        for (name, kind) in ["PLAYLIST", "ARTIST", "ALBUM", "PODCAST"]
            .into_iter()
            .zip(Kind::ALL)
        {
            let library: Library = serde_json::from_value(serde_json::json!({
                "favorite":8,"downloaded":0,"mostPlayed":7,"collapsed":false,"showAnalytics":true,"showMixForYou":false,
                "items":[{"key":"k","kind":name,"title":"Title","subtitle":null,"trackCount":null,"thumbnail":null,"addedAt":"2026-01-25T12:25:01","openId":"id","queueId":null,"isLocal":false}]
            })).unwrap();
            assert_eq!(library.items[0].kind, kind);
            assert_eq!(library.items[0].queue_id, None);
            assert_eq!(library.most_played, 7);
        }
    }
}

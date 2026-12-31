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

use super::{
    speed_dial::SpeedDial,
    track::{self, Track},
};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::ops::Deref;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomePage {
    pub account_name: Option<String>,
    pub account_thumb_url: Option<String>,
    pub background: Option<String>,
    pub continuation: Option<String>,
    /// None under a mood, which keeps the shelves YouTube sends for it.
    pub speed_dial: Option<SpeedDial>,
    pub shelves: Vec<Shelf>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    pub title: String,
    pub subtitle: Option<String>,
    pub thumbnail_url: Option<String>,
    pub channel_id: Option<String>,
    pub items_per_column: Option<usize>,
    pub play_all: Option<Endpoint>,
    pub more: Option<More>,
    pub cards: Vec<Card>,
}

impl Shelf {
    /// How many rows the songs stand in, when YouTube stacks them: Quick picks, Song mixes, Heard in Shorts. Read off
    /// the shelf, never off its title, which YouTube translates.
    pub fn rows(&self) -> Option<usize> {
        self.items_per_column
            .filter(|rows| *rows > 1 && !self.cards.is_empty() && self.cards.iter().all(Card::song))
            .map(|rows| rows.min(self.cards.len()))
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct More {
    #[serde(rename = "browseId")]
    pub id: String,
    pub params: Option<String>,
    /// What YouTube says the target is; a page of shelves has none.
    pub page_type: Option<String>,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub video_id: Option<String>,
    pub playlist_id: Option<String>,
    pub params: Option<String>,
    pub playlist_set_video_id: Option<String>,
    pub index: Option<i32>,
}

#[derive(Clone, Deserialize)]
#[serde(try_from = "Box<RawValue>")]
pub struct Card {
    pub raw: Box<RawValue>,
    fields: CardFields,
}

impl TryFrom<Box<RawValue>> for Card {
    type Error = serde_json::Error;
    fn try_from(raw: Box<RawValue>) -> Result<Self, Self::Error> {
        let fields = serde_json::from_str(raw.get())?;
        Ok(Self { raw, fields })
    }
}

impl Deref for Card {
    type Target = CardFields;
    fn deref(&self) -> &Self::Target {
        &self.fields
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardFields {
    pub title: String,
    pub video_id: Option<String>,
    pub playlist_id: Option<String>,
    pub browse_id: Option<String>,
    pub description: Option<String>,
    pub artists: Option<Vec<Artist>>,
    pub album: Option<Album>,
    pub thumbnails: Vec<Thumbnail>,
    pub is_explicit: Option<bool>,
    pub is_live: bool,
    pub views: Option<String>,
    pub play_endpoint: Option<Endpoint>,
}

#[derive(Clone, Deserialize)]
pub struct Artist {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Clone, Deserialize)]
pub struct Album {
    pub name: String,
}

#[derive(Clone, Deserialize)]
pub struct Thumbnail {
    pub url: String,
    pub width: u32,
    pub height: u32,
}

impl Card {
    pub fn song(&self) -> bool {
        self.video_id.as_ref().is_some_and(|id| !id.is_empty())
    }
    pub fn artist(&self) -> bool {
        !self.song() && self.page_id().is_some_and(|id| id.starts_with("UC"))
    }
    pub fn wide(&self) -> bool {
        self.song() && self.thumbnails.first().is_some_and(|t| t.width != t.height)
    }
    pub fn artwork(&self) -> Option<&str> {
        self.thumbnails.last().map(|t| t.url.as_str())
    }
    pub fn credits(&self) -> String {
        self.artists
            .iter()
            .flatten()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
    /// The song as every menu and queue takes it (ModelToEntity.kt Content.toTrack).
    pub fn track(&self) -> Option<Track> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Rest {
            album: Option<track::Album>,
            artists: Option<Vec<track::Artist>>,
            thumbnails: Vec<track::Thumbnail>,
            duration_seconds: Option<i32>,
            video_type: Option<String>,
        }
        let video_id = self.video_id.clone().filter(|id| !id.is_empty())?;
        let rest: Rest = serde_json::from_str(self.raw.get()).ok()?;
        Some(Track {
            album: rest.album,
            artists: Some(rest.artists.unwrap_or_else(|| {
                vec![track::Artist {
                    id: Some(String::new()),
                    name: String::new(),
                }]
            })),
            duration: Some(String::new()),
            duration_seconds: rest.duration_seconds,
            is_available: false,
            is_explicit: false,
            like_status: Some("INDIFFERENT".into()),
            thumbnails: Some(rest.thumbnails),
            title: self.title.clone(),
            video_id,
            video_type: rest.video_type,
            category: None,
            feedback_tokens: None,
            result_type: self.is_live.then(|| "LIVE".into()),
            row: None,
            row_id: 0,
            queue_source: Default::default(),
            year: Some(String::new()),
            views: None,
        })
    }
    /// Who a playlist card is by: its line is every run YouTube sent, joined, and that comes first.
    pub fn author(&self) -> &str {
        let line = self.description.as_deref().unwrap_or_default();
        line.split(" • ").next().unwrap_or_default().trim()
    }
    fn page_id(&self) -> Option<&str> {
        self.playlist_id.as_deref().or(self.browse_id.as_deref())
    }
    pub fn endpoint(&self) -> Option<Endpoint> {
        if self.song() || self.artist() || self.page_id().is_some_and(|id| id.starts_with("MPSP")) {
            return None;
        }
        self.play_endpoint.clone().or_else(|| {
            self.playlist_id.as_deref().map(|id| Endpoint {
                playlist_id: Some(id.strip_prefix("VL").unwrap_or(id).into()),
                ..Endpoint::default()
            })
        })
    }
}

/// All the user has blocked, for the page that is up when it changes (BlockedContent.kt).
#[derive(Deserialize)]
pub struct Blocked {
    songs: Vec<String>,
    artists: Vec<Artist>,
}

impl Blocked {
    /// By channel. Names count only where one side has no channel: two artists can share a name.
    fn has_artist(&self, id: Option<&str>, name: &str) -> bool {
        let key = |name: &str| name.trim().to_lowercase();
        let id = id.filter(|id| !id.trim().is_empty());
        self.artists.iter().any(|artist| match (id, &artist.id) {
            (Some(id), Some(blocked)) => id == blocked,
            _ => key(name) == key(&artist.name),
        })
    }

    /// An artist's own card carries the channel as its browse id; every other card credits its artists.
    fn has(&self, card: &Card) -> bool {
        let song = card.video_id.as_ref();
        song.is_some_and(|id| self.songs.contains(id))
            || (card.artists.iter().flatten())
                .any(|artist| self.has_artist(artist.id.as_deref(), &artist.name))
            || (card.browse_id.as_deref()).is_some_and(|id| self.has_artist(Some(id), &card.title))
    }

    /// The cards a shelf keeps: none for one made for a blocked artist.
    pub fn leaves(&self, shelf: &Shelf) -> Vec<Card> {
        let channel = shelf.channel_id.as_deref();
        if channel.is_some_and(|id| self.has_artist(Some(id), &shelf.title)) {
            return Vec::new();
        }
        let left = shelf.cards.iter().filter(|card| !self.has(card));
        left.cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_blocked_leaves_the_shelves() {
        let card = |title: &str, video: &str, browse: &str, artists: &str| {
            format!(
                r#"{{"title":"{title}","videoId":{video},"playlistId":null,"browseId":{browse},"description":null,"artists":[{artists}],"album":null,"thumbnails":[],"isExplicit":null,"isLive":false,"views":null,"playEndpoint":null}}"#
            )
        };
        let one = r#"{"id":"UC1","name":"One"}"#;
        let cards = [
            card("Kept", r#""a""#, "null", r#"{"id":"UC9","name":"Two"}"#),
            card("Blocked song", r#""b""#, "null", ""),
            card("Of a blocked artist", r#""c""#, "null", one),
            card(
                "By name alone",
                r#""d""#,
                "null",
                r#"{"id":null,"name":" one "}"#,
            ),
            card("One", "null", r#""UC1""#, ""),
            card(
                "Blocked without a channel",
                r#""e""#,
                "null",
                r#"{"id":"UC5","name":"THREE"}"#,
            ),
        ];
        let shelf = |title: &str, channel: &str| {
            let json = format!(
                r#"{{"title":"{title}","subtitle":null,"thumbnailUrl":null,"channelId":{channel},"itemsPerColumn":null,"playAll":null,"more":null,"cards":[{}]}}"#,
                cards.join(",")
            );
            serde_json::from_str::<Shelf>(&json).unwrap()
        };
        // Another artist called Two has a channel of their own, so only the one blocked goes.
        let blocked: Blocked = serde_json::from_str(
            r#"{"songs":["b"],"artists":[{"id":"UC1","name":"One"},{"id":"UC2","name":"Two"},{"id":null,"name":"Three"}]}"#,
        )
        .unwrap();
        let titles = |title: &str, channel: &str| -> Vec<String> {
            let left = blocked.leaves(&shelf(title, channel));
            left.iter().map(|card| card.title.clone()).collect()
        };
        assert_eq!(titles("Quick picks", "null"), ["Kept"]);
        assert!(titles("Similar to One", r#""UC1""#).is_empty());
    }

    #[test]
    fn youtube_says_which_shelf_stands_in_rows() {
        let rows = |per_column: &str, videos: &[&str]| {
            let cards: Vec<_> = videos
                .iter()
                .map(|id| format!(r#"{{"title":"Song","videoId":{id},"playlistId":null,"browseId":null,"description":null,"artists":[],"album":null,"thumbnails":[],"isExplicit":null,"isLive":false,"durationSeconds":null,"videoType":null,"views":null,"radio":null,"playEndpoint":null}}"#))
                .collect();
            let shelf = format!(
                r#"{{"title":"Song mixes","subtitle":null,"thumbnailUrl":null,"channelId":null,"itemsPerColumn":{per_column},"playAll":null,"more":null,"cards":[{}]}}"#,
                cards.join(",")
            );
            serde_json::from_str::<Shelf>(&shelf).unwrap().rows()
        };
        assert_eq!(rows("4", &[r#""a""#; 20]), Some(4));
        assert_eq!(rows("3", &[r#""a""#; 20]), Some(3));
        assert_eq!(rows("4", &[r#""a""#; 2]), Some(2));
        assert_eq!(rows("null", &[r#""a""#; 20]), None);
        assert_eq!(rows("4", &[r#""a""#, "null"]), None);
        assert_eq!(rows("4", &[]), None);
    }

    #[test]
    fn pages_decode_nulls_and_song_post_retains_every_field() {
        let card = r#"{"title":"Song","videoId":"id","playlistId":null,"browseId":null,"description":null,"artists":[{"id":null,"name":"Artist"}],"album":{"id":"a","name":"Album"},"thumbnails":[{"url":"https://example.test/image","width":44,"height":44}],"isExplicit":null,"isLive":false,"durationSeconds":null,"videoType":null,"views":null,"radio":null,"playEndpoint":null,"newServerField":17}"#;
        let shelf = format!(
            r#"{{"title":"Quick picks","subtitle":null,"thumbnailUrl":null,"channelId":null,"itemsPerColumn":4,"playAll":{{"videoId":"id","playlistId":null,"params":null,"playlistSetVideoId":null,"index":null}},"more":{{"browseId":"page","params":null,"pageType":null}},"cards":[{card}]}}"#
        );
        for payload in [
            format!(
                r#"{{"accountName":null,"accountThumbUrl":null,"background":null,"continuation":"a=b","shelves":[{shelf}]}}"#
            ),
            format!(r#"{{"continuation":null,"shelves":[{shelf}]}}"#),
            format!(r#"{{"shelves":[{shelf}]}}"#),
        ] {
            let page: HomePage = serde_json::from_str(&payload).unwrap();
            let shelf = &page.shelves[0];
            assert_eq!(shelf.items_per_column, Some(4));
            assert_eq!(shelf.more.as_ref().unwrap().id, "page");
            assert_eq!(
                shelf.play_all.as_ref().unwrap().video_id.as_deref(),
                Some("id")
            );
            assert_eq!(shelf.cards[0].raw.get(), card);
            assert_eq!(shelf.cards[0].credits(), "Artist");
            let track = shelf.cards[0].track().unwrap();
            assert_eq!(
                (track.video_id.as_str(), track.title.as_str()),
                ("id", "Song")
            );
            assert_eq!(track.album.unwrap().name, "Album");
            assert_eq!(track.thumbnails.unwrap()[0].width, 44);
        }
    }
}

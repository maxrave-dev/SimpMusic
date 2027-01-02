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
    home::{Card, More},
    track::Artist,
};
use serde::{Deserialize, Serialize};

/// What stands first on Home (SpeedDial.kt in core/domain). Its tiles come made up: what is pinned, then what YouTube
/// lists under Listen again.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedDial {
    pub subtitle: Option<String>,
    pub more: Option<More>,
    pub items: Vec<Tile>,
}

/// Its tiles, by themselves.
#[derive(Deserialize)]
pub struct Held {
    pub items: Vec<Tile>,
}

#[derive(Clone, Deserialize)]
pub struct Tile {
    pub pin: Pin,
    /// What it opens and plays as.
    pub card: Card,
    pub pinned: bool,
}

impl PartialEq for Tile {
    fn eq(&self, other: &Self) -> bool {
        self.pinned == other.pinned
            && self.pin == other.pin
            && self.card.raw.get() == other.card.raw.get()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PinKind {
    Song,
    Album,
    Playlist,
    Artist,
    Podcast,
    /// One made in this app, whose id is its number in the database.
    LocalPlaylist,
}

/// What can stand in Speed dial and be pinned to it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pin {
    pub kind: PinKind,
    pub id: String,
    pub title: String,
    /// Who it is by: a playlist's author has no id.
    pub artists: Vec<Artist>,
    pub thumbnail: Option<String>,
    /// What an album's play button plays.
    pub playlist_id: Option<String>,
}

impl Pin {
    pub fn new(kind: PinKind, id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            kind,
            id: id.into(),
            title: title.into(),
            artists: Vec::new(),
            thumbnail: None,
            playlist_id: None,
        }
    }

    /// Under one name, as a playlist and an album are here.
    pub fn by(mut self, name: &str) -> Self {
        let name = Some(name).filter(|name| !name.trim().is_empty());
        self.artists = name
            .map(|name| Artist {
                id: None,
                name: name.into(),
            })
            .into_iter()
            .collect();
        self
    }

    pub fn thumbnail(mut self, url: Option<impl Into<String>>) -> Self {
        self.thumbnail = url.map(Into::into).filter(|url| !url.is_empty());
        self
    }

    pub fn credits(&self) -> String {
        let names: Vec<_> = self
            .artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect();
        names.join(", ")
    }

    /// Of a card of Home, as SpeedDial.kt's toSpeedDialPin has it. None for one that leads nowhere.
    pub fn of(card: &Card) -> Option<Self> {
        let song = card.video_id.as_deref().filter(|id| !id.is_empty());
        let page = card.playlist_id.as_deref().or(card.browse_id.as_deref());
        let kind = match (song, page) {
            (Some(_), _) => PinKind::Song,
            (None, None) => return None,
            (None, Some(id)) if id.starts_with("UC") => PinKind::Artist,
            _ if card.playlist_id.is_some() => PinKind::Playlist,
            (None, Some(id)) if id.starts_with("MPSP") => PinKind::Podcast,
            _ => PinKind::Album,
        };
        let mut pin = Self::new(kind, song.or(page)?, card.title.clone()).thumbnail(card.artwork());
        match kind {
            PinKind::Song | PinKind::Album => {
                pin.artists = (card.artists.iter().flatten())
                    .map(|artist| Artist {
                        id: artist.id.clone(),
                        name: artist.name.clone(),
                    })
                    .collect();
            }
            PinKind::Artist => {}
            // There `artists` holds the view count.
            _ => pin = pin.by(card.author()),
        }
        if kind == PinKind::Album {
            pin.playlist_id =
                (card.play_endpoint.as_ref()).and_then(|play| play.playlist_id.clone());
        }
        Some(pin)
    }
}

/// Whether something is pinned, and whether there is room for another.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
pub struct Pinned {
    pub pinned: bool,
    pub full: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(ids: &str) -> Option<Pin> {
        let card = format!(r#"{{"title":"It","thumbnails":[],"isLive":false,{ids}}}"#);
        Pin::of(&serde_json::from_str(&card).unwrap())
    }

    /// The same cards as in SpeedDialTest.kt.
    #[test]
    fn a_card_is_what_its_ids_say() {
        for (ids, kind) in [
            (r#""videoId":"a","playlistId":"RDAMVMa""#, PinKind::Song),
            (r#""playlistId":"UC1""#, PinKind::Artist),
            (r#""browseId":"UC1""#, PinKind::Artist),
            (r#""browseId":"MPSPPL1""#, PinKind::Podcast),
            (r#""browseId":"MPREb_1""#, PinKind::Album),
            (r#""playlistId":"PL1""#, PinKind::Playlist),
        ] {
            assert_eq!(pin(ids).unwrap().kind, kind, "{ids}");
        }
        assert_eq!(pin(r#""views":null"#), None);
        assert_eq!(pin(r#""videoId":"""#), None);
    }

    #[test]
    fn it_keeps_who_it_is_by_and_what_plays_it() {
        let album = pin(
            r#""browseId":"MPREb_1","artists":[{"id":"UC2","name":"Band"}],"playEndpoint":{"playlistId":"OLAK5uy_1"}"#,
        )
        .unwrap();
        assert_eq!(album.playlist_id.as_deref(), Some("OLAK5uy_1"));
        assert_eq!(album.credits(), "Band");
        let list = r#""playlistId":"PL1","description":"Someone • 9.8K views","artists":[{"id":null,"name":"9.8K views"}]"#;
        assert_eq!(pin(list).unwrap().credits(), "Someone");
    }
}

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

//! What this app asks and expects of the server, against the server's own sources and what it writes down it sends and
//! reads (desktopServer, WireTest.kt). A path, a type, a field, an event or a part of a query that has another name
//! there fails here, and so does a field that may be null there and not here. Two things are not looked at: which type
//! a path answers with, and an optional field the app reads straight from an event (Restore, SystemNotification, Toast).

use super::tests::told;
use crate::models;
use serde::de::{
    DeserializeOwned, Deserializer, Error as _, IntoDeserializer, Visitor,
    value::{MapDeserializer, SeqDeserializer},
};
use serde_json::{Error, Value};
use std::{cell::RefCell, collections::BTreeSet, fs, path::Path};

/// What stands for any text in the samples.
const ANY_TEXT: &str = "2026-12-25T10:00:00";

/// A sample as it is read into a type, noting every field the type knows and the sample lacks: one with a default, or
/// an `Option`, would go unnoticed for good.
#[derive(Clone)]
struct Traced<'de> {
    value: &'de Value,
    path: String,
    /// The one place that holds null this time.
    null: &'de str,
    missing: &'de RefCell<Vec<String>>,
}

impl<'de> Traced<'de> {
    fn at(&self, value: &'de Value, step: &str) -> Self {
        let path = format!("{}.{step}", self.path);
        Self {
            value: if path == self.null {
                &Value::Null
            } else {
                value
            },
            path,
            ..*self
        }
    }
}

impl<'de> IntoDeserializer<'de, Error> for Traced<'de> {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Traced<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.value {
            Value::Array(items) => {
                let items = items.iter().map(|item| self.at(item, "[]"));
                visitor.visit_seq(SeqDeserializer::new(items))
            }
            Value::Object(fields) => {
                let fields = fields
                    .iter()
                    .map(|(name, value)| (name.as_str(), self.at(value, name)));
                visitor.visit_map(MapDeserializer::new(fields))
            }
            value => value.deserialize_any(visitor),
        }
        .map_err(|error: Error| Error::custom(format!("{}: {error}", self.path)))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        if let Value::Object(sent) = self.value {
            let lacking = fields.iter().filter(|field| !sent.contains_key(**field));
            let mut missing = self.missing.borrow_mut();
            missing.extend(lacking.map(|field| format!("{}.{field}", self.path)));
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.value.is_null() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        if name.contains("RawValue") {
            let text = Box::leak(self.value.to_string().into_boxed_str());
            return serde_json::Deserializer::from_str(text)
                .deserialize_newtype_struct(name, visitor);
        }
        visitor.visit_newtype_struct(self)
    }

    /// A list sampled by one is as long as an array wants it.
    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        match self.value.as_array().map(Vec::as_slice) {
            Some([one]) => visitor.visit_seq(SeqDeserializer::new(std::iter::repeat_n(
                self.at(one, "[]"),
                len,
            ))),
            _ => self.deserialize_any(visitor),
        }
    }

    /// The server's own enums are sampled by a real name. Where it sends plain text, any name of ours will do.
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        names: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.value.as_str() {
            Some(ANY_TEXT) => visitor.visit_enum(names[0].into_deserializer()),
            _ => self.value.deserialize_enum(name, names, visitor),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq
        tuple_struct map identifier ignored_any
    }
}

/// The fields `T` knows and the sample, with null at one place of it, lacks.
fn lacking<T: DeserializeOwned>(sample: &Value, null: &str) -> Result<Vec<String>, Error> {
    let missing = RefCell::new(Vec::new());
    let path = String::new();
    // A `T` that borrows nothing outlives the sample.
    T::deserialize(Traced {
        value: sample,
        path,
        null,
        missing: &missing,
    })?;
    Ok(missing.into_inner())
}

macro_rules! answers {
    ($($sent:literal => $type:ty,)*) => { [$(($sent, stringify!($type), lacking::<$type> as Lacking)),*].into() };
}

type Lacking = fn(&Value, &str) -> Result<Vec<String>, Error>;

/// Every type an answer is read as, by the server's name for it.
fn answers() -> Vec<(&'static str, &'static str, Lacking)> {
    answers! {
        "PreferencesDto" => crate::prefs::Preferences,
        "AgentDto" => models::agent::Chat,
        "AiPreviewDto" => models::agent::Preview,
        "AgentRunDto" => models::agent::Run,
        "AgentSuggestionsDto" => super::agent::Suggested,
        "PositionDto" => models::collection::Position,
        "AccountDto" => models::account::Account,
        "BrowserProfileDto" => models::account::Profile,
        "SignedInDto" => models::account::SignedIn,
        "GenreStatsDto" => models::analytics::GenreStats,
        "ListeningSessionDto" => models::analytics::ListeningSession,
        "ListeningYearDto" => models::analytics::ListeningYear,
        "PeriodStatsDto" => models::analytics::PeriodStats,
        "RecentPlayDto" => models::analytics::RecentPlay,
        "SessionSongsDto" => models::analytics::SessionSongs,
        "AnalyticsSettingsDto" => models::analytics::Settings,
        "TopAlbumDto" => models::analytics::TopAlbum,
        "TopArtistDto" => models::analytics::TopArtist,
        "TopTrackDto" => models::analytics::TopTrack,
        "ArtistPageDto" => models::artist::ArtistPage,
        "FollowedDto" => models::artist::Followed,
        "ArtistLogoDto" => models::artist::Logo,
        "ArtistMotionDto" => models::artist::Motion,
        "ArtistYoursDto" => models::artist::Yours,
        "AlbumsPageDto" => models::browse::AlbumsPage,
        "BrowsePageDto" => models::browse::BrowsePage,
        "MoodPageDto" => models::browse::MoodPage,
        "ChartDto" => models::chart::Chart,
        "ChartRegionsDto" => models::chart::Regions,
        "AlbumPageDto" => models::collection::AlbumPage,
        "DownloadStateDto" => models::collection::Downloads,
        "LinkedPageDto" => models::collection::LinkedPage,
        "MessageDto" => models::collection::Message,
        "MoreTracksDto" => models::collection::MoreTracks,
        "PlaylistPageDto" => models::collection::PlaylistPage,
        "PodcastPageDto" => models::collection::PodcastPage,
        "SavedDto" => models::collection::Saved,
        "CommentsDto" => models::comments::Comments,
        "CommentsPageDto" => models::comments::CommentsPage,
        "PostedCommentDto" => models::comments::PostedComment,
        "BlockedDto" => models::home::Blocked,
        "CardDto" => models::home::CardFields,
        "HomeDto" => models::home::HomePage,
        "HomeLaunchDto" => models::launch::Launch,
        "HomePromosDto" => models::launch::Promos,
        "WhatsNewDto" => models::launch::WhatsNew,
        "ArtistRowDto" => models::library::ArtistRow,
        "DownloadsDto" => models::library::Downloading,
        "LibraryItemDto" => models::library::Item,
        "LibraryDto" => models::library::Library,
        "PlayedAlbumDto" => models::library::PlayedAlbum,
        "PlayedArtistDto" => models::library::PlayedArtist,
        "PlayedTrackDto" => models::library::PlayedTrack,
        "SongListDto" => models::library::SongList,
        "LibraryCanvasDto" => models::library_page::Canvas,
        "LibraryChartDto" => models::library_page::Chart,
        "LibraryOverviewDto" => models::library_page::Overview,
        "LibraryPreviewDto" => models::library_page::Preview,
        "LibraryRecapDto" => models::library_page::Recap,
        "LibraryRecentDto" => models::library_page::Recent,
        "LibraryStateDto" => models::library_page::State,
        "LibraryWrappedDto" => models::library_page::Wrapped,
        "AddedRowDto" => models::local::Added,
        "DoneDto" => models::local::Done,
        "LocalPageDto" => models::local::LocalPage,
        "YouTubeIdDto" => models::local::OnYouTube,
        "LocalRowDto" => models::local::Row,
        "SuggestedTracksDto" => models::local::Suggestions,
        "Lyrics" => models::lyrics::Lyrics,
        "LyricsPreferencesDto" => models::lyrics::Preferences,
        "DownloadDto" => models::now_playing::Download,
        "GenreDto" => models::now_playing::Genre,
        "OutputsDto" => models::now_playing::Outputs,
        "QueueDto" => models::now_playing::Queue,
        "QueueEventDto" => models::now_playing::QueueState,
        "RatedDto" => models::now_playing::Rated,
        "NowPlayingDto" => models::now_playing::Session,
        "SongDetailsDto" => models::now_playing::SongDetails,
        "SongInfoDto" => models::now_playing::SongInfo,
        "SongRatingDto" => models::now_playing::SongRating,
        "PlayerDto" => models::player::Player,
        "MenuSleepDto" => models::player::Sleep,
        "TimelineDto" => models::player::Timeline,
        "RadioBuilderDto" => models::radio_builder::RadioBuilder,
        "RadioSeedDto" => models::radio_builder::Seed,
        "RoomDto" => models::room::Room,
        "RoomSettingsDto" => models::room::RoomSettings,
        "FoundAlbumDto" => models::search::Album,
        "FoundArtistDto" => models::search::Artist,
        "Mood" => models::search::Categories,
        "CategoryCoverDto" => models::search::CategoryCover,
        "FoundSongDto" => models::search::Found,
        "FoundPlaylistDto" => models::search::Playlist,
        "SuggestionsDto" => models::search::Suggestions,
        "SettingsDto" => models::settings::Settings,
        "SpeedDialItemsDto" => models::speed_dial::Held,
        "SpeedDialPinnedDto" => models::speed_dial::Pinned,
        "SyncInviteDto" => models::sync::Invite,
        "SyncSettingsDto" => models::sync::OtherSettings,
        "SyncPeerDto" => models::sync::Peer,
        "PendingLoginsDto" => models::sync::PendingLogins,
        "TasteAnswerDto" => models::taste::Answer,
        "TastePreviewDto" => models::taste::Preview,
        "TasteDto" => models::taste::Taste,
        "ReleaseCheckDto" => super::duties::Found,
        "LogFilesDto" => super::duties::LogFiles,
        "TipsDto" => super::duties::Tips,
        "LyricsSearchDto" => super::lyrics::Candidates,
        "CachedLyricsDto" => super::lyrics::Copy,
        "LyricsLookupAnswer" => super::lyrics::Found,
        "VotedLyricsDto" => super::lyrics::Voted,
        "WithdrawnLyricsDto" => super::lyrics::Withdrawn,
        "MenuBlockedStateDto" => super::menu::Blocked,
        "MenuQueuedDto" => super::menu::Count,
        "MenuStateDto" => super::menu::Facts,
        "MenuPlaylistStateDto" => super::menu::Known,
        "MenuPlaylistDto" => super::menu::LocalPlaylist,
        "MenuCreatedPlaylistDto" => super::menu::Made,
        "MenuRatedDto" => super::menu::Rated,
        "MenuSongDto" => super::menu::Song,
        "MenuYouTubePlaylistDto" => super::menu::YouTubePlaylist,
        "NotificationDto" => super::notifications::Notice,
        "NotificationReminderDto" => super::notifications::Reminder,
        "WaveformDto" => super::player::Levels,
        "SettingValueDto" => super::room::Scanned,
        "SettingSwitchDto" => super::services::Enabled,
        "SettingValueDto" => super::services::Link,
        "ServiceLoginDto" => super::services::Login,
        "SettingCountDto" => super::settings::Count,
        "AutoEqListDto" => super::settings::Headphones,
        "AiModelsDto" => super::settings::Models,
        "AiToolsDto" => models::settings::AiTools,
        "DnsProbeDto" => super::settings::Probe,
        "AutoEqRefreshDto" => super::settings::Refreshed,
        "SettingsDto" => super::settings::SignedIn,
        "StoredSongDto" => super::songs::Row,
        "CanvasDto" => super::video::Canvas,
        "VideoStateDto" => super::video::State,
    }
}

fn sources(folder: &str, extension: &str) -> Vec<String> {
    fn walk(folder: &Path, extension: &str, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, extension, found);
            } else if path.extension().is_some_and(|ext| ext == extension) {
                found.push(fs::read_to_string(path).unwrap().replace("\r\n", "\n"));
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(folder),
        extension,
        &mut found,
    );
    found
}

fn wire() -> Value {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../desktopServer/src/test/resources/wire.json"
    );
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

/// Up to the brace that closes the one `text` is just behind.
fn block(text: &str) -> &str {
    let mut open = 1;
    let end = text.find(|c| {
        open += i32::from(c == '{') - i32::from(c == '}');
        open == 0
    });
    &text[..end.unwrap_or(text.len())]
}

/// Every path the server answers, with the type it reads the body as.
fn routes() -> Vec<(String, Option<String>)> {
    const CALLS: [&str; 6] = [
        "get(\"",
        "post(\"",
        "postCommand(\"",
        "route(\"",
        "get {",
        "post {",
    ];
    fn read(text: &str, prefix: &str, all: &str, found: &mut Vec<(String, Option<String>)>) {
        let mut rest = text;
        while let Some((at, call)) = CALLS
            .iter()
            .filter_map(|call| Some((rest.find(call)?, *call)))
            .min()
        {
            rest = &rest[at + call.len()..];
            let (path, body) = match call.strip_suffix('"') {
                Some(_) => {
                    let (path, after) = rest.split_once('"').unwrap();
                    (
                        path,
                        after.split_once('{').map_or("", |(_, body)| block(body)),
                    )
                }
                None => ("", block(rest)),
            };
            if !path.is_empty() && !path.starts_with('/') || path.is_empty() && prefix.is_empty() {
                continue;
            }
            let path = format!("{prefix}{path}");
            if call.starts_with("route") {
                read(body, &path, all, found);
                // Functions with more of its routes are called in there by name.
                for called in body.split("Routes(").map(|before| {
                    let name = before.rfind(|c: char| !c.is_ascii_alphanumeric());
                    &before[name.map_or(0, |at| at + 1)..]
                }) {
                    if let Some((_, own)) = all.split_once(&format!("fun Route.{called}Routes(")) {
                        read(block(own.split_once("{\n").unwrap().1), &path, all, found);
                    }
                }
                rest = &rest[body.as_ptr() as usize - rest.as_ptr() as usize + body.len()..];
            } else {
                let reads = body.split_once("decodeBody<");
                let reads = reads.and_then(|(_, name)| name.split_once('>'));
                found.push((path, reads.map(|(name, _)| name.to_owned())));
            }
        }
    }
    let all = sources("../desktopServer/src/main/kotlin", "kt").concat();
    // Those called from inside a route are read there. No others are private.
    let own = all
        .split("\n}\n")
        .filter(|function| !function.contains("private fun Route."));
    let own = own.filter(|function| !function.contains("fun Route.serviceRoutes("));
    let mut found = Vec::new();
    own.for_each(|function| read(function, "", &all, &mut found));
    found
}

/// This module as text, its tests aside.
fn module() -> Vec<String> {
    let mut files = sources("src/api", "rs");
    files.retain(|source| !source.contains("fn functions()"));
    let own = |source: String| {
        source
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .unwrap()
            .to_owned()
    };
    files.into_iter().map(own).collect()
}

fn functions() -> Vec<String> {
    let functions = module();
    let functions = functions
        .iter()
        .flat_map(|source| source.split("fn ").skip(1));
    functions.map(str::to_owned).collect()
}

/// The paths a piece of this module's text names.
fn paths(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2).filter(|name| {
        name.strip_prefix('/').is_some_and(|name| {
            name.starts_with(|c: char| c.is_ascii_lowercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-' || c == '/')
        })
    })
}

#[test]
fn every_path_is_one_of_the_servers_and_none_of_those_is_forgotten() {
    let asked: BTreeSet<String> = module()
        .iter()
        .flat_map(|source| paths(source).map(str::to_owned).collect::<Vec<_>>())
        // Client::player puts the name of a command behind the one, which is said where its button is; the other is
        // only what the paths that start music have in common.
        .filter(|path| path != "/player/" && path != "/play/")
        .collect();
    let answered: BTreeSet<String> = routes().into_iter().map(|(path, _)| path).collect();
    assert!(answered.len() > 250, "only {} routes read", answered.len());
    let unknown: Vec<_> = asked.difference(&answered).collect();
    assert!(unknown.is_empty(), "the server answers none of {unknown:?}");
    let app = sources("src", "rs").concat();
    let forgotten: Vec<_> = answered
        .difference(&asked)
        .filter(|path| {
            let command = path.strip_prefix("/player/");
            !command.is_some_and(|name| app.contains(&format!("\"{name}\"")))
        })
        .collect();
    assert!(forgotten.is_empty(), "nothing asks for {forgotten:?}");
}

#[test]
fn the_server_sends_every_field_that_is_read() {
    let wire = wire();
    for (sent, name, lacking) in answers() {
        let sample = &wire[sent]["sample"];
        assert!(
            !sample.is_null(),
            "the server has no {sent}, read as {name}"
        );
        let missing =
            lacking(sample, "").unwrap_or_else(|error| panic!("{sent} is no {name}: {error}"));
        assert!(
            missing.is_empty(),
            "{sent} has no {missing:?}, which {name} reads"
        );
        for null in wire[sent]["nullable"].as_array().unwrap() {
            let null = null.as_str().unwrap();
            if let Err(error) = lacking(sample, null) {
                panic!("{sent}{null} may be null, which {name} does not take: {error}");
            }
        }
    }
}

#[test]
fn every_type_of_answer_is_in_the_list() {
    let known: BTreeSet<_> = answers()
        .iter()
        .map(|(_, name, _)| name.rsplit("::").next().unwrap().trim().to_owned())
        .collect();
    for function in functions() {
        let Some((_, answer)) = function.split('{').next().unwrap().split_once("-> ") else {
            continue;
        };
        let Some(answer) = ["Request<", "Lines<"]
            .iter()
            .find_map(|own| answer.strip_prefix(own))
        else {
            continue;
        };
        for name in answer.split(|c: char| !c.is_alphanumeric()) {
            let ours = name.starts_with(char::is_uppercase)
                && !["Option", "Vec", "HashMap", "String", "T"].contains(&name);
            assert!(!ours || known.contains(name), "answers() lacks {name}");
        }
    }
}

fn holds(places: &Value, place: &str) -> bool {
    places.as_array().unwrap().iter().any(|it| it == place)
}

/// Where a body and the sample of what it is read as do not go together.
fn differences(sent: &Value, read: &Value, known: &Value, at: &str, wrong: &mut Vec<String>) {
    match (sent, known) {
        (Value::Object(sent), Value::Object(known)) => {
            for (name, value) in sent {
                let at = format!("{at}.{name}");
                match known.get(name) {
                    Some(known) => differences(value, read, known, &at, wrong),
                    None => wrong.push(format!("{at} is not read")),
                }
            }
            let unsent = known.keys().filter(|name| !sent.contains_key(*name));
            let unsent = unsent.map(|name| format!("{at}.{name}"));
            let wanted = unsent.filter(|at| !holds(&read["optional"], at));
            wrong.extend(wanted.map(|at| format!("{at} is wanted")));
        }
        (Value::Array(sent), Value::Array(known)) => {
            for (sent, known) in sent.iter().zip(known) {
                differences(sent, read, known, &format!("{at}.[]"), wrong);
            }
        }
        (Value::Null, _) if !holds(&read["nullable"], at) => {
            wrong.push(format!("{at} may not be null"));
        }
        (Value::Null, _) | (_, Value::Null) => {}
        (sent, known) if std::mem::discriminant(sent) != std::mem::discriminant(known) => {
            wrong.push(format!("{at} is {sent}, not like {known}"));
        }
        _ => {}
    }
}

/// The bodies the sources do not show in one piece, sent for real.
fn sent(wire: &Value) -> Vec<(String, Value)> {
    use super::{duties, local_playlist, lyrics, menu, playback, player, settings, songs, sync};
    use models::lyrics::Source;
    use settings::{AiChoice, AiUser};
    let track = &wire["PlayTrackDto"]["sample"]["track"];
    let track = || serde_json::from_value::<models::track::Track>(track.clone()).unwrap();
    let address = || models::sync::Address {
        interface_name: "en0".into(),
        ip: "192.0.2.1".into(),
    };
    let queue = playback::Queue {
        tracks: vec![track()],
        index: 0,
        playlist_id: None,
        name: None,
        kind: playback::QueueKind::Radio,
        continuation: None,
    };
    let song = lyrics::Lookup {
        source: "lrclib",
        video_id: "id",
        title: "title",
        artist: "artist",
        artists: &["artist".into()],
        duration: 1,
    };
    let crash = duties::Crash {
        message: "",
        location: "",
        thread: "",
        trace: "",
    };
    let card = serde_json::value::to_raw_value(&wire["CardDto"]["sample"]).unwrap();
    let copy = [(Source::Lrclib, "id".into())];
    let sources = [("lrclib", true)];
    let endpoint = models::home::Endpoint::default();
    let patience = std::time::Duration::from_secs(3);
    vec![
        told(|server| server.song(&card, "name".into())),
        told(|server| server.endpoint(endpoint, "name".into())),
        told(|server| server.seek(0.5, None)),
        told(|server| server.volume(0.5)),
        told(|server| server.collapsed(0, true)),
        told(|server| server.set_downloaded_only(true)),
        told(|server| playback::queue(server, queue, false)),
        told(|server| playback::track(server, track(), Some("name".into()))),
        told(|server| player::play_row(server, 9_007_199_254_740_993)),
        told(|server| player::move_row(server, 9_007_199_254_740_993, 2)),
        told(|server| player::remove_rows(server, vec![1, 2])),
        told(|server| player::move_rows_up(server, vec![1, 2])),
        told(|server| songs::add_to_queue(server, vec![track()])),
        told(|server| local_playlist::remove_rows(server, 1, &[(1, "id")])),
        told(|server| lyrics::ask(server, &song)),
        told(|server| lyrics::search(server, &song)),
        told(|server| lyrics::delete(server, "id", &copy)),
        told(|server| lyrics::vote(server, "id", true, true)),
        told(|server| lyrics::withdraw(server, "id", true)),
        told(|server| menu::sleep(server, menu::SleepChoice::Minutes(1))),
        told(|server| settings::edit_equalizer(server, None, Some(&[0.]), Some(0.))),
        told(|server| settings::set_lyrics_sources(server, sources.into_iter())),
        told(|server| settings::set_ai_tools(server, AiChoice::On(AiUser::Apps, true))),
        told(|server| settings::set_ai_tools(server, AiChoice::Data(vec!["".into()]))),
        told(|server| settings::set_ai_tools(server, AiChoice::Tools(vec!["".into()]))),
        told(|server| settings::set_ai_tools(server, AiChoice::OtherDevices(true))),
        told(|server| sync::select_login_address(server, address())),
        told(|server| sync::select_pairing_address(server, address())),
        told(|server| duties::event(server, "name", &[("key", "value")])),
        told(|server| duties::crash(server, &crash, patience).is_ok()),
    ]
}

#[test]
fn the_server_reads_every_field_that_is_sent() {
    let wire = wire();
    let reads: Vec<_> = routes()
        .into_iter()
        .filter_map(|(path, body)| Some((path, body?)))
        .collect();
    let mut looked_at = BTreeSet::new();
    for function in functions() {
        let named: BTreeSet<_> = paths(&function).collect();
        let bodies: Vec<_> = function.split("json!({").skip(1).map(block).collect();
        // One path and one body, or which belongs to which cannot be told.
        let ([body], 1) = (bodies.as_slice(), named.len()) else {
            continue;
        };
        let path = *named.first().unwrap();
        let Some((_, reads)) = reads.iter().find(|(route, _)| route == path) else {
            continue;
        };
        let mut sent = BTreeSet::new();
        let mut depth = 0;
        for (at, piece) in body.split('"').enumerate() {
            if at % 2 == 0 {
                depth += piece.matches(['{', '(', '[']).count() as i32;
                depth -= piece.matches(['}', ')', ']']).count() as i32;
            } else if depth == 0 {
                sent.insert(piece);
            }
        }
        let known = wire[reads]["sample"]
            .as_object()
            .unwrap_or_else(|| panic!("no {reads} for {path}"));
        let unread: Vec<_> = sent
            .iter()
            .filter(|name| !known.contains_key(**name))
            .collect();
        assert!(unread.is_empty(), "{path}: {reads} has no {unread:?}");
        let unsent: Vec<_> = known
            .keys()
            .filter(|name| {
                !sent.contains(name.as_str())
                    && !holds(&wire[reads]["optional"], &format!(".{name}"))
            })
            .collect();
        assert!(
            unsent.is_empty(),
            "{path}: {reads} wants {unsent:?} as well"
        );
        looked_at.insert(path.to_owned());
    }
    for (path, body) in sent(&wire) {
        let of = reads.iter().find(|(route, _)| *route == path);
        let (_, reads) = of.unwrap_or_else(|| panic!("the server reads nothing for {path}"));
        let (read, mut wrong) = (&wire[reads], Vec::new());
        differences(&body, read, &read["sample"], "", &mut wrong);
        assert!(wrong.is_empty(), "{path}, read as {reads}: {wrong:?}");
        looked_at.insert(path);
    }
    let paths = reads.iter().map(|(path, _)| path);
    let skipped: Vec<_> = paths.filter(|path| !looked_at.contains(*path)).collect();
    assert!(
        skipped.is_empty(),
        "nobody looks at what goes to {skipped:?}"
    );
}

/// An event of a kind this app does not know is skipped without a word, as one from a newer server should be.
#[test]
fn every_event_and_every_thing_found_is_of_a_kind_that_is_known() {
    let read: BTreeSet<_> = routes().into_iter().filter_map(|(_, body)| body).collect();
    let mut looked_at = 0;
    for (name, written) in wire().as_object().unwrap() {
        let sample = &written["sample"];
        if sample["type"].is_null() || read.contains(name) {
            continue;
        }
        let nullable = written["nullable"].as_array().unwrap().iter();
        // Lines of the agent's chat. One of a kind this app does not know would be an empty row.
        if name.starts_with("Agent") && name != "AgentDto" {
            let kind = serde_json::json!({ "type": sample["type"] });
            assert!(
                serde_json::from_value::<models::agent::Line>(kind).is_err(),
                "{name} is a line of no kind that is known"
            );
            for null in nullable.filter_map(Value::as_str).chain([""]) {
                if let Err(error) = lacking::<models::agent::Line>(sample, null) {
                    let error = error.to_string();
                    assert!(
                        error.contains(ANY_TEXT),
                        "{name}, null at {null:?}: {error}"
                    );
                }
            }
            continue;
        }
        for null in nullable.filter_map(Value::as_str).chain([""]) {
            let refused = [
                lacking::<models::player::Event>(sample, null).err(),
                lacking::<models::search::Found>(sample, null).err(),
            ];
            // Words of which this app knows some by name are not told in the sample.
            let reasons = refused.map(|error| {
                error
                    .map(|error| error.to_string())
                    .filter(|error| !error.contains(ANY_TEXT))
            });
            if let [Some(event), Some(found)] = reasons {
                panic!(
                    "{name}, null at {null:?}, is no event: {event}, and nothing found: {found}"
                );
            }
        }
        looked_at += 1;
    }
    assert!(looked_at > 25, "only {looked_at} kinds looked at");
}

/// What some events hold goes by a word in them, which the sample does not tell. Here it is each of those that matter.
#[test]
fn an_event_has_the_fields_of_each_of_its_steps() {
    use models::sync::{LibrarySync, LoginSync};
    let wire = wire();
    let at = |name: &str, place: &str, word: &str| {
        let mut sample = wire[name]["sample"].clone();
        *sample.pointer_mut(place).unwrap() = word.into();
        sample
    };
    let whole = |read: Result<Vec<String>, Error>, step: &str| match read {
        Ok(missing) => assert!(missing.is_empty(), "{step} lacks {missing:?}"),
        Err(error) => panic!("{step}: {error}"),
    };
    for step in ["waiting", "done", "rejected"] {
        whole(
            lacking::<LoginSync>(&at("LoginSyncDto", "/step", step), ""),
            step,
        );
    }
    for step in ["waiting", "paired", "failed"] {
        let sample = at("LibrarySyncDto", "/pairing/step", step);
        for null in ["", ".peers.[].lastSyncAt", ".problem", ".settings"] {
            whole(lacking::<LibrarySync>(&sample, null), step);
        }
    }
    let toast = at("ToastDto", "/kind", "message");
    whole(lacking::<models::player::Event>(&toast, ""), "message");
}

/// The words in quotation marks right behind any of `calls`.
fn named<'a>(text: &'a str, calls: &[&str]) -> BTreeSet<&'a str> {
    let behind = calls.iter().flat_map(|call| text.split(call).skip(1));
    behind
        .filter_map(|rest| Some(rest.split_once('"')?.0))
        .filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric()))
        .collect()
}

#[test]
fn a_query_is_asked_and_read_by_the_same_names() {
    let (app, server) = (
        module().concat(),
        sources("../desktopServer/src/main/kotlin", "kt").concat(),
    );
    // Home's words for its shelves are named in a list.
    let shelves = ["newRelease", "musicVideo"];
    assert!(
        shelves
            .iter()
            .all(|name| app.contains(&format!("\"{name}\"")))
    );
    let asked: BTreeSet<_> = app
        .split("(\"")
        .skip(1)
        .filter_map(|rest| rest.split_once("\", "))
        .map(|(name, _)| name)
        .filter(|name| {
            // Headers are written with a capital.
            name.starts_with(|c: char| c.is_ascii_lowercase())
                && name.chars().all(|c| c.is_ascii_alphanumeric())
        })
        .chain(shelves)
        .collect();
    let said: BTreeSet<_> = server.split('"').collect();
    let unread: Vec<_> = asked.difference(&said).collect();
    assert!(unread.is_empty(), "the server reads no {unread:?}");
    let read = named(
        &server,
        &[
            "queryParameters[\"",
            "query[\"",
            "getAll(\"",
            "required(\"",
            "query(\"",
            "time(\"",
            "texts[\"",
        ],
    );
    assert!(read.len() > 25, "only {read:?} read");
    let unasked: Vec<_> = read.difference(&asked).collect();
    assert!(unasked.is_empty(), "nothing asks with {unasked:?}");
}

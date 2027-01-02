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

//! The lists the library makes itself, by the string a route names them with (LibraryDynamicPlaylistType).

use crate::{
    api::collection::Days,
    i18n::{self, figures},
    t, tn,
};
use jiff::civil::{Date, DateTime};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Favorite,
    Followed,
    MostPlayed,
    Downloaded,
    ReplayMix,
    Recap {
        year: i32,
        month: i8,
    },
    /// By the artist's channel.
    ArtistLiked(String),
    /// Without a period it follows the one Analytics shows.
    Top(Top, Option<Period>),
    /// The listening sessions of a period of Analytics.
    Sessions(Period),
    /// One of them, by its first play and its last.
    Session(DateTime, DateTime),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    Tracks,
    Artists,
    Albums,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Period {
    /// None for days picked one by one.
    range: Option<Range>,
    start: Date,
    end: Date,
}

impl Period {
    pub fn days(&self) -> Days {
        Days {
            start: self.start,
            end: self.end,
            whole: self.range.is_none(),
        }
    }

    /// `Last 30 days (1/9-1/10/2026)`
    fn label(&self) -> String {
        let Self { range, start, end } = self;
        let year = if start.year() == end.year() {
            String::new()
        } else {
            format!("/{}", start.year())
        };
        let span = format!(
            "{}/{}{year}-{}/{}/{}",
            start.day(),
            start.month(),
            end.day(),
            end.month(),
            end.year()
        );
        match range {
            Some(range) => format!("{} ({span})", range.label()),
            None => span,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Range {
    Last7Days,
    Last30Days,
    Last90Days,
    ThisYear,
}

impl Range {
    const ALL: [(&'static str, Self); 4] = [
        ("LAST_7_DAYS", Self::Last7Days),
        ("LAST_30_DAYS", Self::Last30Days),
        ("LAST_90_DAYS", Self::Last90Days),
        ("THIS_YEAR", Self::ThisYear),
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Last7Days => t!(last_7_days),
            Self::Last30Days => t!(last_30_days),
            Self::Last90Days => t!(last_90_days),
            Self::ThisYear => t!(this_year),
        }
    }
}

/// The queue the Replay Mix plays in. The server lets a radio go on past its last song.
const REPLAY_MIX: &str = "RDSIMPMUSICREPLAY";

impl Kind {
    /// None for a string that names no list. "cached" is one of Android's alone.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "favorite" => Self::Favorite,
            "followed" => Self::Followed,
            "most_played" => Self::MostPlayed,
            "downloaded" => Self::Downloaded,
            "replay_mix" => Self::ReplayMix,
            _ => {
                return top(name)
                    .or_else(|| sessions(name))
                    .or_else(|| session(name))
                    .or_else(|| recap(name))
                    .or_else(|| artist_liked(name));
            }
        })
    }

    /// Whether it holds songs, which can be played, rather than artists or albums.
    pub fn is_songs(&self) -> bool {
        !matches!(
            self,
            Self::Followed | Self::Top(Top::Artists | Top::Albums, _) | Self::Sessions(_)
        )
    }

    pub fn title(&self) -> String {
        match self {
            Self::Favorite => t!(favorite).into(),
            Self::Followed => t!(followed).into(),
            Self::MostPlayed => t!(most_played).into(),
            Self::Downloaded => t!(downloaded).into(),
            Self::ReplayMix => t!(replay_mix).into(),
            Self::Recap { year, month } => {
                let month = i18n::month(*month, false);
                if *year == i32::from(i18n::year()) {
                    t!(wrapped_recap_month, month)
                } else {
                    t!(wrapped_recap_month_year, month, year)
                }
            }
            Self::ArtistLiked(_) => t!(liked_songs).into(),
            Self::Top(Top::Tracks, _) => t!(your_top_tracks).into(),
            Self::Top(Top::Artists, _) => t!(your_top_artists).into(),
            Self::Top(Top::Albums, _) => t!(your_top_albums).into(),
            Self::Sessions(_) => t!(analytics_sessions).into(),
            Self::Session(first, _) => figures::day_long(first.date()),
        }
    }

    /// `count` is of the whole list, whatever the search has left of it. `artist` is whose songs they are.
    pub fn subtitle(&self, count: usize, artist: Option<&str>) -> Option<String> {
        Some(match self {
            Self::Favorite | Self::MostPlayed | Self::Downloaded => t!(album_length, count, ""),
            Self::Followed => format!("{count} {}", t!(artists)),
            Self::ReplayMix => t!(replay_mix_subtitle).into(),
            Self::Recap { .. } => t!(wrapped_recap_subtitle).into(),
            Self::ArtistLiked(_) => {
                let songs = tn!(liked_songs_count, count, count);
                match artist {
                    Some(artist) => format!("{songs} · {artist}"),
                    None => songs,
                }
            }
            Self::Top(_, period) => period.as_ref()?.label(),
            Self::Sessions(period) => period.label(),
            // It says when it was, which the page knows once it is there.
            Self::Session(..) => return None,
        })
    }

    pub fn queue_id(&self) -> Option<String> {
        (*self == Self::ReplayMix).then(|| REPLAY_MIX.into())
    }

    /// What the player calls the queue these songs make.
    pub fn queue_name(&self, artist: Option<&str>) -> String {
        match self {
            // A mix is named on its own, as YouTube's are, and Analytics names its songs itself.
            Self::ReplayMix | Self::Top(..) => self.title(),
            Self::Session(first, _) => {
                t!(session_playlist_name, figures::day_short(first.date()))
            }
            Self::ArtistLiked(_) => {
                let of = artist.map_or(String::new(), |artist| format!(" · {artist}"));
                format!("{} {}{of}", t!(playlist), t!(liked_songs))
            }
            _ => format!("{} {}", t!(playlist), self.title()),
        }
    }
}

/// `top_tracks`, alone or with its period.
fn top(name: &str) -> Option<Kind> {
    let (top, rest) = [
        ("top_tracks", Top::Tracks),
        ("top_artists", Top::Artists),
        ("top_albums", Top::Albums),
    ]
    .into_iter()
    .find_map(|(key, top)| Some((top, name.strip_prefix(key)?)))?;
    if rest.is_empty() {
        return Some(Kind::Top(top, None));
    }
    period(rest).map(|period| Kind::Top(top, Some(period)))
}

/// `sessions_LAST_7_DAYS_2026-12-15_2026-12-21`
fn sessions(name: &str) -> Option<Kind> {
    period(name.strip_prefix("sessions")?).map(Kind::Sessions)
}

/// `session_2026-12-21T20:18:03.125_2026-12-21T22:03:09`
fn session(name: &str) -> Option<Kind> {
    let (first, last) = name.strip_prefix("session_")?.split_once('_')?;
    let (first, last) = (first.parse().ok()?, last.parse().ok()?);
    (first <= last).then_some(Kind::Session(first, last))
}

/// `_LAST_30_DAYS_2026-09-01_2026-10-01`, or the two days alone: they are read from the end, since a range's name has
/// the same underscores in it.
fn period(rest: &str) -> Option<Period> {
    let mut parts = rest.strip_prefix('_')?.rsplitn(3, '_');
    let [end, start] = [day(parts.next()?)?, day(parts.next()?)?];
    let range = match parts.next() {
        None => None,
        Some(name) => Some(Range::ALL.into_iter().find(|(key, _)| *key == name)?.1),
    };
    (start <= end).then_some(Period { range, start, end })
}

/// jiff reads more than a plain day, which no route writes.
fn day(text: &str) -> Option<Date> {
    text.parse().ok().filter(|_| text.len() == 10)
}

/// `recap_2026_01`.
fn recap(name: &str) -> Option<Kind> {
    let (year, month) = name.strip_prefix("recap_")?.split_once('_')?;
    let (year, month) = (year.parse().ok()?, month.parse().ok()?);
    (1..=12)
        .contains(&month)
        .then_some(Kind::Recap { year, month })
}

/// `artist_liked_UC…`, whose id can have underscores of its own.
fn artist_liked(name: &str) -> Option<Kind> {
    let id = name.strip_prefix("artist_liked_")?;
    (!id.trim().is_empty()).then(|| Kind::ArtistLiked(id.into()))
}

#[cfg(test)]
mod tests {
    use super::{Kind, Top};
    use crate::i18n;

    fn subtitle(name: &str) -> Option<String> {
        Kind::parse(name).unwrap().subtitle(3, Some("Mỹ Tâm"))
    }

    #[test]
    fn every_route_string_names_its_list_and_nothing_else_does() {
        for (name, title, songs) in [
            ("favorite", "Favorite", true),
            ("followed", "Followed", false),
            ("most_played", "Most Played", true),
            ("downloaded", "Downloaded", true),
            ("replay_mix", "Replay Mix", true),
            ("top_tracks", "Your top tracks", true),
            ("top_artists", "Your top artists", false),
            ("top_albums_2026-08-01_2026-08-31", "Your top albums", false),
            ("artist_liked_UC_a-b_c", "Liked songs", true),
            ("recap_2020_01", "Recap January 2020", true),
            (
                "sessions_2026-08-01_2026-08-31",
                "Listening sessions",
                false,
            ),
            (
                "session_2020-12-21T20:18:03.125_2020-12-21T22:03:09",
                "21 December 2020",
                true,
            ),
        ] {
            let kind = Kind::parse(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(kind.title(), title);
            assert_eq!(kind.is_songs(), songs, "{name}");
        }
        assert_eq!(
            Kind::parse("artist_liked_UC_a-b_c"),
            Some(Kind::ArtistLiked("UC_a-b_c".into()))
        );
        for name in [
            "",
            "cached",
            "Favorite",
            "recap_2026_13",
            "recap_2026",
            "recap_2026_1_2",
            "artist_liked_ ",
            "top_tracks_",
            "top_tracks_2026-08-01",
            "top_tracks_2026-08-31_2026-08-01",
            "top_tracks_LAST_40_DAYS_2026-08-01_2026-08-31",
            "top_tracks_2026-08-01T00:00_2026-08-31",
            "top_tracksx",
            "sessions",
            "sessions_",
            "sessions_2026-08-31_2026-08-01",
            "session_2026-12-21T20:18:03",
            "session_2026-12-21T22:03:09_2026-12-21T20:18:03",
            "session_a_b",
        ] {
            assert_eq!(Kind::parse(name), None, "{name}");
        }
    }

    #[test]
    fn this_years_recap_leaves_its_year_out() {
        let kind = Kind::parse(&format!("recap_{}_12", i18n::year())).unwrap();
        assert_eq!(kind.title(), "Recap December");
        assert_eq!(kind.queue_name(None), "Playlist Recap December");
    }

    #[test]
    fn a_lists_second_line_says_how_much_or_which_days() {
        for (name, said) in [
            ("favorite", Some("3 tracks  ")),
            ("followed", Some("3 Artists")),
            ("artist_liked_UC1", Some("3 songs · Mỹ Tâm")),
            ("top_tracks", None),
            ("top_tracks_2026-09-01_2026-10-01", Some("1/9-1/10/2026")),
            (
                "top_albums_LAST_30_DAYS_2025-12-15_2026-01-13",
                Some("Last 30 days (15/12/2025-13/1/2026)"),
            ),
            (
                "sessions_LAST_7_DAYS_2026-12-15_2026-12-21",
                Some("Last 7 days (15/12-21/12/2026)"),
            ),
        ] {
            assert_eq!(subtitle(name).as_deref(), said, "{name}");
        }
    }

    #[test]
    fn only_the_replay_mix_plays_under_an_id_of_its_own() {
        for (name, id, queue) in [
            ("favorite", None, "Playlist Favorite"),
            ("downloaded", None, "Playlist Downloaded"),
            ("replay_mix", Some("RDSIMPMUSICREPLAY"), "Replay Mix"),
            ("artist_liked_UC1", None, "Playlist Liked songs · Mỹ Tâm"),
            ("top_tracks", None, "Your top tracks"),
            (
                "session_2026-12-21T20:18:03_2026-12-21T22:03:09",
                None,
                "Session 21 Dec",
            ),
        ] {
            let kind = Kind::parse(name).unwrap();
            assert_eq!(kind.queue_id().as_deref(), id, "{name}");
            assert_eq!(kind.queue_name(Some("Mỹ Tâm")), queue);
        }
    }

    #[test]
    fn the_server_is_asked_for_the_days_the_list_was_opened_for() {
        let asked = |name: &str| match Kind::parse(name) {
            Some(Kind::Top(_, period)) => period.map(|period| {
                let days = period.days();
                (days.start.to_string(), days.end.to_string(), days.whole)
            }),
            kind => panic!("{name}: {kind:?}"),
        };
        let days = |start: &str, end: &str, whole| Some((start.into(), end.into(), whole));
        assert_eq!(asked("top_artists"), None);
        assert_eq!(
            asked("top_tracks_THIS_YEAR_2026-01-01_2026-12-31"),
            days("2026-01-01", "2026-12-31", false)
        );
        assert_eq!(
            asked("top_albums_2026-08-01_2026-08-31"),
            days("2026-08-01", "2026-08-31", true)
        );
        assert_eq!(
            Kind::parse("recap_2026_03"),
            Some(Kind::Recap {
                year: 2026,
                month: 3
            })
        );
        assert!(matches!(
            Kind::parse("top_tracks_LAST_7_DAYS_2026-08-01_2026-08-07"),
            Some(Kind::Top(Top::Tracks, Some(_)))
        ));
    }
}

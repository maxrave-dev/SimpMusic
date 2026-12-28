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

use crate::models::track::Track;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Deserializer, de::Error as _};

/// Dates travel as the server's kotlinx-datetime writes them: a wall clock, never a moment in UTC.
fn date<'de, D: Deserializer<'de>>(from: D) -> Result<Date, D::Error> {
    String::deserialize(from)?.parse().map_err(D::Error::custom)
}
fn maybe_date<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Date>, D::Error> {
    Option::<String>::deserialize(from)?
        .map(|text| text.parse().map_err(D::Error::custom))
        .transpose()
}
fn maybe_date_time<'de, D: Deserializer<'de>>(from: D) -> Result<Option<DateTime>, D::Error> {
    Option::<String>::deserialize(from)?
        .map(|text| text.parse().map_err(D::Error::custom))
        .transpose()
}
pub(crate) fn date_time<'de, D: Deserializer<'de>>(from: D) -> Result<DateTime, D::Error> {
    String::deserialize(from)?.parse().map_err(D::Error::custom)
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub day_range: Option<String>,
    pub account_name: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PeriodStats {
    pub plays: i64,
    pub listened_seconds: i64,
    pub distinct_tracks: i64,
    pub distinct_albums: i64,
    pub distinct_artists: i64,
    pub active_days: i64,
    #[serde(deserialize_with = "maybe_date")]
    pub busiest_day: Option<Date>,
    pub busiest_day_plays: i64,
    /// Local hours, from midnight.
    pub plays_by_hour: Vec<i64>,
    pub decades: Vec<Decade>,
    pub dated_plays: i64,
    /// Consistency, discovery, diversity, concentration, replay, each 0..1.
    pub fingerprint: [f32; 5],
    pub sessions: i64,
    pub longest_session_seconds: i64,
    #[serde(deserialize_with = "maybe_date")]
    pub longest_session_day: Option<Date>,
    /// What names that session, to open it.
    #[serde(deserialize_with = "maybe_date_time")]
    pub longest_session_first_play: Option<DateTime>,
    #[serde(deserialize_with = "maybe_date_time")]
    pub longest_session_last_play: Option<DateTime>,
}

impl PeriodStats {
    pub fn is_empty(&self) -> bool {
        self.plays == 0
    }
    /// Over the days that had any play, not over the calendar.
    pub fn plays_per_active_day(&self) -> i64 {
        if self.active_days > 0 {
            self.plays / self.active_days
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Decade {
    pub decade: i32,
    pub plays: i64,
}

/// `position` is the row's place in the ranking; a row nothing is stored for leaves a gap.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TopTrack {
    pub position: usize,
    pub plays: i64,
    pub listened_seconds: i64,
    pub track: Track,
}

impl TopTrack {
    pub fn artwork(&self) -> Option<&str> {
        artwork(&self.track)
    }
}

pub fn artwork(track: &Track) -> Option<&str> {
    let image = track.thumbnails.as_ref()?.last()?;
    Some(image.url.as_str()).filter(|url| !url.trim().is_empty())
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TopArtist {
    pub position: usize,
    pub plays: i64,
    pub listened_seconds: i64,
    pub channel_id: String,
    pub name: String,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TopAlbum {
    pub position: usize,
    pub plays: i64,
    pub browse_id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecentPlay {
    #[serde(deserialize_with = "date_time")]
    pub played_at: DateTime,
    pub track: Track,
}

/// A stretch of listening without a break of half an hour. Its first and last play name it, to open it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListeningSession {
    #[serde(deserialize_with = "date_time")]
    pub first_play: DateTime,
    #[serde(deserialize_with = "date_time")]
    pub last_play: DateTime,
    #[serde(deserialize_with = "date_time")]
    pub start: DateTime,
    #[serde(deserialize_with = "date_time")]
    pub end: DateTime,
    pub listened_seconds: i64,
    pub songs: usize,
    pub covers: Vec<String>,
}

/// One session, its songs in the order they were first heard.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SessionSongs {
    #[serde(deserialize_with = "date_time")]
    pub start: DateTime,
    #[serde(deserialize_with = "date_time")]
    pub end: DateTime,
    pub songs: Vec<SessionSong>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionSong {
    #[serde(deserialize_with = "date_time")]
    pub started_at: DateTime,
    pub plays: u32,
    pub track: Track,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListeningYear {
    pub year: i16,
    pub plays_by_day: Vec<DayPlays>,
    pub milestones: Vec<Milestone>,
}

impl ListeningYear {
    pub fn plays(&self) -> i64 {
        self.plays_by_day.iter().map(|day| day.plays).sum()
    }
    pub fn plays_on(&self, date: Date) -> i64 {
        self.plays_by_day
            .iter()
            .find(|day| day.day == date)
            .map_or(0, |day| day.plays)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct DayPlays {
    #[serde(deserialize_with = "date")]
    pub day: Date,
    pub plays: i64,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum MilestoneKind {
    Minutes,
    Songs,
    Artists,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub kind: MilestoneKind,
    pub total: i64,
    pub reached: Option<i64>,
    #[serde(deserialize_with = "maybe_date")]
    pub reached_on: Option<Date>,
    pub next: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GenreStats {
    pub rows: Vec<Genre>,
    pub coverage_percent: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Genre {
    pub id: String,
    pub label: String,
    pub plays: i64,
}

#[cfg(test)]
mod tests {
    use super::{ListeningYear, PeriodStats, RecentPlay};
    use jiff::civil::date;

    #[test]
    fn a_period_reads_its_days_and_sessions() {
        let stats: PeriodStats = serde_json::from_value(serde_json::json!({
            "plays": 51, "listenedSeconds": 9000, "distinctTracks": 20, "distinctAlbums": 9,
            "distinctArtists": 12, "activeDays": 5, "busiestDay": "2026-12-20", "busiestDayPlays": 18,
            "playsByHour": vec![0; 24], "decades": [{"decade": 2020, "plays": 7}], "datedPlays": 7,
            "fingerprint": [0.5, 0.25, 0.75, 0.4, 0.6], "sessions": 6, "longestSessionSeconds": 5400,
            "longestSessionDay": null, "longestSessionFirstPlay": null,
            "longestSessionLastPlay": "2026-12-20T23:40:09.125"
        }))
        .unwrap();
        assert_eq!(stats.busiest_day, Some(date(2026, 12, 20)));
        assert_eq!((stats.sessions, stats.longest_session_day), (6, None));
        // Sent back as it came, down to the millisecond the database looks for.
        let last = stats.longest_session_last_play.map(|at| at.to_string());
        assert_eq!(last.as_deref(), Some("2026-12-20T23:40:09.125"));
        assert_eq!(stats.plays_per_active_day(), 10);
        assert_eq!(PeriodStats::default().plays_per_active_day(), 0);
    }

    #[test]
    fn a_plays_moment_stays_the_wall_clock_on_the_wire() {
        // Late in the evening in any zone: read as a moment in UTC it would land on another day.
        for wire in ["2026-12-20T23:40", "2026-12-20T23:40:09.125"] {
            let play: RecentPlay = serde_json::from_value(serde_json::json!({
                "playedAt": wire,
                "track": {"isAvailable": true, "isExplicit": false, "title": "Song", "videoId": "id"}
            }))
            .unwrap();
            assert_eq!(play.played_at.date(), date(2026, 12, 20));
            assert_eq!((play.played_at.hour(), play.played_at.minute()), (23, 40));
        }
    }

    #[test]
    fn a_year_adds_its_days_up() {
        let year: ListeningYear = serde_json::from_value(serde_json::json!({
            "year": 2026,
            "playsByDay": [{"day": "2026-01-02", "plays": 3}, {"day": "2026-05-09", "plays": 4}],
            "milestones": [{"kind": "SONGS", "total": 120, "reached": 100, "reachedOn": "2026-05-09", "next": 250}]
        }))
        .unwrap();
        assert_eq!(year.plays(), 7);
        assert_eq!(year.plays_on(date(2026, 5, 9)), 4);
        assert_eq!(year.plays_on(date(2026, 5, 10)), 0);
        assert_eq!(year.milestones[0].reached_on, Some(date(2026, 5, 9)));
    }
}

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

use super::now_playing::{Download, Outputs, QueueState, Session};
use serde::Deserialize;
use std::time::Duration;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub video_id: Option<String>,
    pub title: String,
    pub artists: Vec<String>,
    pub artwork_url: Option<String>,
    #[serde(default)]
    pub artist_id: Option<String>,
    pub is_explicit: bool,
    #[serde(default)]
    pub is_video: bool,
    pub is_playing: bool,
    pub is_shuffle: bool,
    pub repeat: Repeat,
    pub is_liked: bool,
    pub has_next: bool,
    pub has_previous: bool,
    pub volume: f32,
    pub is_crossfading: bool,
    pub is_live: bool,
    pub queue_id: Option<String>,
    pub bitrate: Option<u32>,
    pub sample_rate: Option<u32>,
}

impl Player {
    /// "154 kbps · 48 kHz", of the stream that plays.
    pub fn quality_label(&self) -> Option<String> {
        let bitrate = self
            .bitrate
            .filter(|&rate| rate > 0)
            .map(|rate| crate::t!(media_quality_kbps, (u64::from(rate) + 500) / 1_000));
        let sample = self
            .sample_rate
            .filter(|&rate| rate > 0)
            .map(crate::i18n::sample_rate_label);
        match (bitrate, sample) {
            (Some(bitrate), Some(sample)) => Some(format!("{bitrate} · {sample}")),
            (bitrate, sample) => bitrate.or(sample),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    #[default]
    None,
    All,
    One,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Timeline {
    pub position_ms: i64,
    pub duration_ms: i64,
    pub buffered_percent: u32,
    pub loading: bool,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            position_ms: 0,
            duration_ms: -1,
            buffered_percent: 0,
            loading: true,
        }
    }
}

/// The sleep timer: minutes left, songs left or the end of the queue, one of them at a time.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Sleep {
    pub is_done: bool,
    pub minutes: u32,
    pub songs: u32,
    pub at_queue_end: bool,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Event {
    Preferences(crate::prefs::Preferences),
    /// The Compose app was started while this one runs, perhaps with a link: a second start for the server.
    Restore {
        link: Option<String>,
    },
    ListenTogether(super::room::Room),
    /// A notification has come or gone.
    Notifications,
    Player(Player),
    Timeline(Timeline),
    /// What the database holds about some songs has changed.
    Songs,
    /// Where the user left some long track has changed.
    Positions,
    /// Something the user has chosen about lyrics has changed.
    Lyrics,
    Local,
    Downloads(super::library::Downloading),
    /// Whether a song swiped to the queue goes right after the one playing.
    #[serde(rename = "add_to_queue", rename_all = "camelCase")]
    AddToQueue {
        plays_next: bool,
    },
    Sleep(Sleep),
    Queue(QueueState),
    NowPlaying(Session),
    Outputs(Outputs),
    Download(Download),
    /// Another YouTube account, or none, is in use.
    Account,
    ContentCountry,
    Blocked(super::home::Blocked),
    /// YouTube no longer takes the sign-in, or that is over.
    SessionExpired {
        expired: bool,
    },
    LoginSync(super::sync::LoginSync),
    LibrarySync(super::sync::LibrarySync),
    PendingLogins(super::sync::PendingLogins),
    /// For the system's notification centre. Without a title, the one of that name goes.
    SystemNotification {
        id: String,
        title: Option<String>,
        message: String,
    },
    Toast {
        kind: ToastKind,
        detail: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToastKind {
    Explicit,
    NotDownloaded,
    PlayerError,
    SponsorblockSkip,
    /// Words the client gave the server to say once something is done.
    Message,
    CastNoCompatibleStream,
    CastUnreachable,
    CastIncompatible,
    CastEndedInBackground,
    Error,
}

impl ToastKind {
    pub fn message(self, detail: Option<String>) -> String {
        let detail = detail.filter(|s| !s.is_empty());
        match self {
            Self::Explicit => crate::t!(explicit_content_blocked).into(),
            Self::NotDownloaded => crate::t!(offline_only_not_downloaded).into(),
            Self::SponsorblockSkip => detail.map_or_else(
                || crate::t!(sponsorBlock).into(),
                |category| crate::i18n::format(crate::t!(sponsorblock_skip_segment), &[category]),
            ),
            Self::CastNoCompatibleStream => crate::t!(cast_no_compatible_stream).into(),
            Self::CastUnreachable => crate::t!(cast_unreachable).into(),
            Self::CastIncompatible => crate::t!(cast_incompatible).into(),
            Self::CastEndedInBackground => crate::t!(cast_ended_in_background).into(),
            Self::PlayerError => crate::i18n::format(
                crate::t!(time_out_check_internet_connection_or_change_piped_instance_in_settings),
                &[detail.unwrap_or_default()],
            ),
            Self::Message | Self::Error => {
                detail.unwrap_or_else(|| crate::t!(error_occurred).into())
            }
        }
    }
}

pub fn format_duration(ms: i64) -> String {
    if ms < 0 {
        return "NA:NA".into();
    }
    format!("{:02}:{:02}", ms / 60_000, (ms / 1_000) % 60)
}

#[derive(Default)]
pub enum Seek {
    #[default]
    Following,
    Drag(f32),
    Pending {
        fraction: f32,
        target_ms: i64,
        previous_ms: i64,
    },
}

impl Seek {
    /// How long the bar waits for the player to say it is where it was sent.
    pub const PATIENCE: Duration = Duration::from_secs(5);

    /// A new report from the player, which ends a drag when its bar gives way to the loading one.
    pub fn follow(&mut self, timeline: Timeline) {
        if timeline.loading && matches!(self, Self::Drag(_)) {
            *self = Self::Following;
        }
        self.report(timeline);
    }

    pub fn fraction(&self, timeline: Timeline) -> f32 {
        match *self {
            Self::Drag(value)
            | Self::Pending {
                fraction: value, ..
            } => value,
            Self::Following if timeline.duration_ms > 0 => {
                (timeline.position_ms as f32 / timeline.duration_ms as f32).clamp(0., 1.)
            }
            Self::Following => 0.,
        }
    }
    pub fn release(&mut self, fraction: f32, timeline: Timeline) {
        *self = Self::Pending {
            fraction,
            target_ms: (fraction * timeline.duration_ms as f32).round() as i64,
            previous_ms: timeline.position_ms,
        };
    }
    pub fn report(&mut self, timeline: Timeline) {
        if let Self::Pending {
            target_ms,
            previous_ms,
            ..
        } = *self
        {
            // At a one-second cadence, a report can be close to both the pre-seek position and the target.
            let delta = timeline.position_ms.abs_diff(target_ms);
            if !timeline.loading
                && delta <= 1_500
                && (delta <= 100 || delta < timeline.position_ms.abs_diff(previous_ms))
            {
                *self = Self::Following;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn playback_wire_events_accept_nulls_and_preserve_unknown_duration() {
        let event: Event = serde_json::from_str(r#"{"type":"player","videoId":null,"title":"","artists":[],"artworkUrl":null,"isExplicit":false,"isPlaying":false,"isShuffle":false,"repeat":"one","isLiked":false,"hasNext":false,"hasPrevious":false,"volume":0.4,"isCrossfading":false,"isLive":false,"queueId":null,"bitrate":null,"sampleRate":null}"#).unwrap();
        assert!(matches!(
            event,
            Event::Player(Player {
                video_id: None,
                repeat: Repeat::One,
                ..
            })
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"type":"timeline","durationMs":-1}"#).unwrap(),
            Event::Timeline(Timeline {
                duration_ms: -1,
                ..
            })
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"type":"songs"}"#).unwrap(),
            Event::Songs
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"type":"positions"}"#).unwrap(),
            Event::Positions
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"type":"add_to_queue","playsNext":true}"#).unwrap(),
            Event::AddToQueue { plays_next: true }
        ));
        for (wire, expected) in [
            ("null", None),
            (r#""simpmusic://watch""#, Some("simpmusic://watch")),
        ] {
            let event = serde_json::from_str(&format!(r#"{{"type":"restore","link":{wire}}}"#));
            assert!(
                matches!(event.unwrap(), Event::Restore { link } if link.as_deref() == expected)
            );
        }
        assert!(matches!(
            serde_json::from_str(r#"{"type":"local"}"#).unwrap(),
            Event::Local
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"type":"downloads","active":2,"paused":1,"failed":0}"#)
                .unwrap(),
            Event::Downloads(status) if (status.active, status.paused, status.failed) == (2, 1, 0)
        ));
        for kind in [
            "explicit",
            "not_downloaded",
            "player_error",
            "sponsorblock_skip",
            "error",
            "message",
        ] {
            assert!(matches!(
                serde_json::from_value(
                    serde_json::json!({"type":"toast","kind":kind,"detail":null})
                )
                .unwrap(),
                Event::Toast { detail: None, .. }
            ));
        }
    }
    #[test]
    fn duration_keeps_total_minutes_even_after_an_hour() {
        assert_eq!(format_duration(-1), "NA:NA");
        assert_eq!(format_duration(0), "00:00");
        assert_eq!(format_duration(61_999), "01:01");
        assert_eq!(format_duration(3_661_000), "61:01");
    }
    #[test]
    fn seek_holds_while_dragging_and_until_confirmation() {
        let mut timeline = Timeline {
            position_ms: 80_000,
            duration_ms: 100_000,
            loading: false,
            ..Timeline::default()
        };
        let mut seek = Seek::Drag(0.25);
        seek.report(timeline);
        assert_eq!(seek.fraction(timeline), 0.25);
        seek.release(0.25, timeline);
        seek.report(timeline);
        assert_eq!(seek.fraction(timeline), 0.25);
        timeline.position_ms = 25_900;
        seek.report(timeline);
        assert_eq!(seek.fraction(timeline), 0.259);
    }
}

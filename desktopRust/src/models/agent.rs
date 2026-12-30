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

//! The agent's chat as the server tells it, and the change to a playlist that waits for the user.

use super::track::Track;
use crate::{t, tn};
use serde::Deserialize;

#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    /// The switch in Settings.
    pub is_on: bool,
    /// Whether there is a key, or a provider that wants none.
    pub is_set_up: bool,
    /// None for an endpoint of the user's own.
    pub provider: Option<String>,
    pub mood: Mood,
    /// Null while the agent does nothing.
    pub doing: Option<Deed>,
    /// How far it is, for songs that go into a playlist one by one.
    pub adding: Option<Adding>,
    /// The run it looks after.
    pub run: Option<Run>,
    pub problem: Option<Problem>,
    /// What the provider said about it.
    pub said: Option<String>,
    /// There is an answer the user has not looked at.
    pub is_unseen: bool,
    pub lines: Vec<Line>,
}

impl Chat {
    /// What it is doing right now, None while it does nothing.
    pub fn doing(&self) -> Option<String> {
        let adding = self
            .adding
            .map(|it| t!(agent_doing_adding, it.done, it.total));
        adding.or_else(|| self.doing.map(|deed| deed.doing().to_owned()))
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Adding {
    pub done: u32,
    pub total: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    #[default]
    Idle,
    Working,
    Waiting,
    Run,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    Rejected,
    Limit,
    NoConnection,
    #[serde(other)]
    Failed,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Deed {
    Search,
    Discover,
    Library,
    History,
    Lyrics,
    Play,
    Queue,
    Playback,
    Save,
    Playlist,
    Sound,
    Output,
    Page,
    Help,
    Web,
    WebFailed,
    WebNoKey,
    #[serde(other)]
    Think,
}

impl Deed {
    /// It did not come to that, which is told all the same.
    pub fn is_in_vain(self) -> bool {
        matches!(self, Self::WebFailed | Self::WebNoKey)
    }

    pub fn doing(self) -> &'static str {
        match self {
            Self::Think => t!(agent_doing_think),
            Self::Search => t!(agent_doing_search),
            Self::Discover => t!(agent_doing_discover),
            Self::Library => t!(agent_doing_library),
            Self::History => t!(agent_doing_history),
            Self::Lyrics => t!(agent_doing_lyrics),
            Self::Play => t!(agent_doing_play),
            Self::Queue => t!(agent_doing_queue),
            Self::Playback => t!(agent_doing_playback),
            Self::Save => t!(agent_doing_save),
            Self::Playlist => t!(agent_doing_playlist),
            Self::Sound => t!(agent_doing_sound),
            Self::Output => t!(agent_doing_output),
            Self::Page => t!(agent_doing_page),
            Self::Help => t!(agent_doing_help),
            Self::Web | Self::WebFailed | Self::WebNoKey => t!(agent_doing_web),
        }
    }

    pub fn done(self) -> &'static str {
        match self {
            Self::Think => t!(agent_doing_think),
            Self::Search => t!(agent_did_search),
            Self::Discover => t!(agent_did_discover),
            Self::Library => t!(agent_did_library),
            Self::History => t!(agent_did_history),
            Self::Lyrics => t!(agent_did_lyrics),
            Self::Play => t!(agent_did_play),
            Self::Queue => t!(agent_did_queue),
            Self::Playback => t!(agent_did_playback),
            Self::Save => t!(agent_did_save),
            Self::Playlist => t!(agent_did_playlist),
            Self::Sound => t!(agent_did_sound),
            Self::Output => t!(agent_did_output),
            Self::Page => t!(agent_did_page),
            Self::Help => t!(agent_did_help),
            Self::Web => t!(agent_did_web),
            Self::WebFailed => t!(agent_did_web_failed),
            Self::WebNoKey => t!(agent_did_web_no_key),
        }
    }
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Line {
    Asked {
        id: i64,
        text: String,
    },
    Said {
        id: i64,
        text: String,
    },
    Did {
        id: i64,
        deed: Deed,
    },
    Songs {
        id: i64,
        songs: Vec<Track>,
        is_saved: bool,
    },
    Remembered {
        id: i64,
        text: String,
        is_undone: bool,
    },
    Run {
        id: i64,
        run: Run,
        is_saved: bool,
    },
    #[serde(other)]
    Unknown,
}

/// Times are milliseconds since 1970.
#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: i64,
    pub title: String,
    pub started_at: i64,
    /// None for one with no end.
    pub until: Option<i64>,
    /// None while it goes on.
    pub ended_at: Option<i64>,
    pub played: u32,
    pub events: Vec<Happened>,
}

impl Run {
    /// How much of it is over, None for one with no end.
    pub fn share(&self, now: i64) -> Option<f32> {
        if self.ended_at.is_some() {
            return Some(1.);
        }
        let whole = (self.until? - self.started_at).max(1);
        Some(((now - self.started_at) as f32 / whole as f32).clamp(0., 1.))
    }
}

#[derive(Clone, Deserialize, PartialEq)]
pub struct Happened {
    pub at: i64,
    pub kind: HappenedKind,
    pub count: u32,
    /// What the agent says about it.
    pub note: Option<String>,
    pub covers: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HappenedKind {
    Queued,
    Added,
    Removed,
    Skipped,
    #[serde(other)]
    Note,
}

impl Happened {
    pub fn title(&self) -> String {
        match self.kind {
            HappenedKind::Queued => tn!(agent_run_queued, self.count, self.count),
            HappenedKind::Added => tn!(agent_run_added, self.count, self.count),
            HappenedKind::Removed => tn!(agent_run_removed, self.count, self.count),
            HappenedKind::Skipped => tn!(agent_run_skipped, self.count, self.count),
            HappenedKind::Note => self.note.clone().unwrap_or_default(),
        }
    }
    /// Whether its songs are no longer there.
    pub fn is_gone(&self) -> bool {
        matches!(self.kind, HappenedKind::Removed | HappenedKind::Skipped)
    }
}

/// A change to a playlist that is not made before the user has said yes.
#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub id: i64,
    /// Asked by the agent, and so shown in its chat. Any other is an AI app's.
    pub is_agent: bool,
    pub caller: String,
    pub kind: PreviewKind,
    pub name: String,
    pub new_name: Option<String>,
    /// Of a move: the song it is to come after, None for the top.
    pub after: Option<String>,
    /// Of a new order only the first ones, when it is very long.
    pub songs: Vec<Track>,
    /// How many songs the playlist has now.
    pub total: u32,
    pub can_leave_out: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PreviewKind {
    Create,
    Add,
    Remove,
    Rename,
    Move,
    Delete,
    #[serde(other)]
    Order,
}

impl Preview {
    /// Over the songs in the agent's chat.
    pub fn title(&self) -> String {
        let name = self.name.as_str();
        match self.kind {
            PreviewKind::Create => name.to_owned(),
            PreviewKind::Add => t!(ai_preview_add, name),
            PreviewKind::Remove => t!(ai_preview_remove, name),
            PreviewKind::Rename => t!(ai_preview_rename, name),
            PreviewKind::Move => t!(ai_preview_move, name),
            PreviewKind::Order => t!(ai_preview_order, name),
            PreviewKind::Delete => t!(ai_preview_delete, name),
        }
    }

    /// Over the dialog that says which AI app asks.
    pub fn question(&self) -> String {
        let (caller, name) = (self.caller.as_str(), self.name.as_str());
        match self.kind {
            PreviewKind::Create => t!(ai_preview_from_create, caller),
            PreviewKind::Add => t!(ai_preview_from_add, caller, name),
            PreviewKind::Remove => t!(ai_preview_from_remove, caller, name),
            PreviewKind::Rename => t!(ai_preview_from_rename, caller, name),
            PreviewKind::Move | PreviewKind::Order => t!(ai_preview_from_order, caller, name),
            PreviewKind::Delete => t!(ai_preview_from_delete, caller, name),
        }
    }

    /// `left_out` by their places in `songs`.
    pub fn about(&self, left_out: &[usize]) -> String {
        let kept = || {
            self.songs
                .iter()
                .enumerate()
                .filter(|(i, _)| !left_out.contains(i))
        };
        let count = kept().count();
        let songs = tn!(agent_songs, count, count);
        match self.kind {
            PreviewKind::Create => {
                let seconds: i64 = kept()
                    .filter_map(|(_, it)| it.duration_seconds)
                    .map(i64::from)
                    .sum();
                let time = crate::i18n::figures::listening_time(seconds);
                t!(ai_preview_new, format!("{songs} · {time}"))
            }
            PreviewKind::Add | PreviewKind::Remove => t!(ai_preview_has, songs, self.total),
            PreviewKind::Move => match self.after.as_deref() {
                Some(song) => t!(ai_preview_after, song),
                None => t!(ai_preview_to_top).to_owned(),
            },
            PreviewKind::Order => tn!(agent_songs, self.total, self.total),
            PreviewKind::Rename => t!(
                ai_preview_rename_to,
                self.new_name.as_deref().unwrap_or_default()
            ),
            PreviewKind::Delete => t!(
                ai_preview_delete_text,
                tn!(agent_songs, self.total, self.total)
            ),
        }
    }

    /// On the button that shows the songs that do not show yet.
    pub fn more(&self) -> String {
        let count = self.songs.len();
        if self.kind == PreviewKind::Order && count < self.total as usize {
            t!(ai_preview_show_first, count)
        } else {
            t!(ai_preview_show_all, count)
        }
    }

    pub fn confirm(&self) -> &'static str {
        match self.kind {
            PreviewKind::Create => t!(create),
            PreviewKind::Add => t!(add),
            PreviewKind::Remove => t!(ai_preview_remove_button),
            PreviewKind::Rename => t!(ai_preview_rename_button),
            PreviewKind::Move | PreviewKind::Order => t!(ai_preview_order_button),
            PreviewKind::Delete => t!(delete),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Chat, Deed, Line, Mood, Preview, Run};
    use crate::models::player::Event;

    #[test]
    fn a_chat_is_read_with_lines_this_app_does_not_know() {
        let event = r#"{"type":"agent","isOn":true,"isSetUp":true,"provider":"kilo","mood":"working","doing":"new_deed",
            "run":null,"problem":null,"said":null,"isUnseen":false,"lines":[{"type":"asked","id":1,"text":"Hi"},
            {"type":"did","id":2,"deed":"search"},{"type":"hologram","id":3}]}"#;
        let Event::Agent(chat) = serde_json::from_str(event).unwrap() else {
            panic!("no chat");
        };
        let Chat {
            mood, doing, lines, ..
        } = *chat;
        assert_eq!((mood, doing), (Mood::Working, Some(Deed::Think)));
        assert!(matches!(
            lines.as_slice(),
            [
                Line::Asked { id: 1, .. },
                Line::Did {
                    deed: Deed::Search,
                    ..
                },
                Line::Unknown
            ]
        ));
    }

    #[test]
    fn a_run_tells_how_much_of_it_is_over() {
        let run = |until, ended_at| Run {
            id: 1,
            title: "Soft".into(),
            started_at: 1_000,
            until,
            ended_at,
            played: 0,
            events: Vec::new(),
        };
        assert_eq!(run(Some(3_000), None).share(2_000), Some(0.5));
        assert_eq!(run(Some(3_000), None).share(9_000), Some(1.));
        assert_eq!(run(None, None).share(2_000), None);
        assert_eq!(run(None, Some(1_500)).share(2_000), Some(1.));
    }

    #[test]
    fn a_preview_counts_what_is_not_left_out() {
        let preview: Preview = serde_json::from_str(
            r#"{"id":1,"isAgent":false,"caller":"Claude","kind":"delete","name":"Old","newName":null,"songs":[],
            "total":2,"canLeaveOut":false}"#,
        )
        .unwrap();
        assert_eq!(preview.question(), "Claude wants to delete Old");
        assert_eq!(preview.about(&[]), "2 songs. This can’t be undone.");
    }
}

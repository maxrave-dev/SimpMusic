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

//! What an empty chat begins with: a row of things to say to the agent with one press (AgentSuggestions.kt).

use super::{
    now,
    talk::{Talk, clock},
};
use crate::{
    api::{
        self,
        agent::{Moment, Suggested},
    },
    components::agent::Suggestions,
    t,
    ui::session,
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;

/// Asked once each time the chat opens with nothing in it, and nothing shows before the answer: no chip makes way for
/// another under the pointer.
#[derive(Default)]
enum Asking {
    #[default]
    Due,
    Asked {
        _answer: Task<()>,
    },
    Answered,
}

#[derive(Default)]
pub(super) struct Beginning {
    /// The last answer, None when the history has nothing to suggest.
    suggested: Option<Suggested>,
    asking: Asking,
}

impl Beginning {
    /// The next row is for another chat, or another time.
    pub fn restart(&mut self) {
        self.asking = Asking::Due;
    }

    pub fn row(&mut self, about_song: bool, cx: &mut Context<Talk>) -> Div {
        if matches!(self.asking, Asking::Due) {
            self.ask(cx);
        }
        let playing = session::playing(cx);
        let has_song = playing
            .read(cx)
            .player
            .as_ref()
            .is_some_and(|player| player.video_id.is_some());
        let talk = cx.weak_entity();
        // Until the answer is there it only keeps its room, so that the sheet need not grow.
        div()
            .when(!matches!(self.asking, Asking::Answered), |row| {
                row.invisible()
            })
            .child(Suggestions {
                words: words(self.suggested.as_ref(), has_song, about_song, now()),
                pick: Rc::new(move |text, _, cx| {
                    let _ = talk.update(cx, |talk, cx| talk.send(text, cx));
                }),
            })
    }

    fn ask(&mut self, cx: &mut Context<Talk>) {
        let Some(client) = session::client(cx) else {
            self.answered(None);
            return;
        };
        let answer = api::agent::suggestions(&client);
        self.asking = Asking::Asked {
            _answer: cx.spawn(async move |talk, cx| {
                // One that does not come is not worth a word: there is something to say without it.
                let suggested = answer.await.ok().flatten();
                let _ = talk.update(cx, |talk, cx| {
                    talk.beginning.answered(suggested);
                    cx.notify();
                });
            }),
        };
    }

    fn answered(&mut self, suggested: Option<Suggested>) {
        self.suggested = suggested;
        self.asking = Asking::Answered;
    }
}

/// The full hour before `at` by the listener's own clock: the hours of some time zones do not begin with those of UTC.
fn full_hour(at: i64) -> i64 {
    let zone = jiff::tz::TimeZone::system();
    let minute = jiff::Timestamp::from_millisecond(at)
        .map_or(0, |at| i64::from(at.to_zoned_datetime(zone).minute()));
    at - at % MINUTE_MS - minute * MINUTE_MS
}

fn words(
    suggested: Option<&Suggested>,
    has_song: bool,
    about_song: bool,
    now: i64,
) -> Vec<SharedString> {
    let mut words: Vec<SharedString> = Vec::new();
    if about_song {
        words.push(t!(agent_chip_about).into());
        words.push(t!(agent_chip_more).into());
    }
    let Some(suggested) = suggested else {
        // The full hour about three hours from now: an evening's work, a dinner with friends.
        let end = full_hour(now + 3 * HOUR_MS + HOUR_MS / 2);
        words.push(t!(agent_chip_until, clock(end)).into());
        if has_song && !about_song {
            words.push(t!(agent_chip_more).into());
        }
        words.push(t!(agent_chip_new).into());
        return words;
    };
    let end = || suggested.until.map(clock).unwrap_or_default();
    words.push(match suggested.moment {
        Moment::Morning => t!(agent_chip_morning).into(),
        Moment::Day => t!(agent_chip_work, end()).into(),
        Moment::Evening => t!(agent_chip_until, end()).into(),
        Moment::Night => t!(agent_chip_sleep, end()).into(),
    });
    if let Some(artist) = suggested.artist.as_deref().filter(|_| !about_song) {
        words.push(t!(agent_chip_artist, artist).into());
    }
    words.push(match suggested.genre.as_deref() {
        Some(genre) => t!(agent_chip_genre, genre).into(),
        None => t!(agent_chip_new).into(),
    });
    if !about_song {
        words.push(t!(agent_chip_most).into());
    }
    words
}

#[cfg(test)]
mod tests {
    use super::{HOUR_MS, Moment, Suggested, clock, words};

    const NOW: i64 = 1_800_000_000_000;

    fn suggested(moment: Moment, until: Option<i64>) -> Suggested {
        Suggested {
            moment,
            until,
            artist: Some("Adele".into()),
            genre: Some("Vietnamese R&B".into()),
        }
    }

    #[test]
    fn without_a_history_the_row_is_the_same_for_everybody() {
        // A full hour wherever this runs.
        let until = format!(
            "Until {}:00, soft music",
            &clock(NOW + 3 * HOUR_MS + HOUR_MS / 2)[..2]
        );
        let row = |has_song, about_song| words(None, has_song, about_song, NOW);
        assert_eq!(row(false, false), [until.as_str(), "New music for me"]);
        assert_eq!(
            row(true, false),
            [until.as_str(), "More like this song", "New music for me"]
        );
        assert_eq!(
            row(true, true),
            [
                "What is this song about?",
                "More like this song",
                until.as_str(),
                "New music for me"
            ]
        );
    }

    #[test]
    fn with_one_it_goes_by_the_time_of_day_and_what_was_played() {
        let end = NOW + 3_600_000;
        let at = clock(end);
        for (moment, until, first) in [
            (Moment::Morning, None, "Music to start the day".to_owned()),
            (
                Moment::Day,
                Some(end),
                format!("Until {at}, music to work to"),
            ),
            (
                Moment::Evening,
                Some(end),
                format!("Until {at}, soft music"),
            ),
            (
                Moment::Night,
                Some(end),
                format!("Until {at}, music to fall asleep"),
            ),
        ] {
            let mut suggested = suggested(moment, until);
            assert_eq!(
                words(Some(&suggested), true, false, NOW),
                [
                    first.as_str(),
                    "More like Adele",
                    "New Vietnamese R&B",
                    "What did I play most this week?"
                ]
            );
            assert_eq!(
                words(Some(&suggested), true, true, NOW),
                [
                    "What is this song about?",
                    "More like this song",
                    first.as_str(),
                    "New Vietnamese R&B"
                ]
            );
            (suggested.artist, suggested.genre) = (None, None);
            assert_eq!(
                words(Some(&suggested), true, false, NOW),
                [
                    first.as_str(),
                    "New music for me",
                    "What did I play most this week?"
                ]
            );
        }
    }
}

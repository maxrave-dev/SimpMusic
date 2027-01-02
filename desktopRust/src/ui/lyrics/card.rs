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

//! The lyrics as a card of the Classic and the Expressive style, the picture some of them are shared as, and the votes on them.

use super::{credit, fetch::Voting, lines::Lines, state::PlayerLyrics};
use crate::{
    components::{
        dialog::{AlertDialog, DialogAction},
        lyrics::{
            card::LyricsCard,
            copies::{VoteRow, VoteState},
        },
        song_cards::CardLook,
    },
    models::now_playing::Style,
    t,
    theme::typography::Role,
    ui::{
        player::{self, NowPlaying},
        share,
    },
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

pub struct Card {
    player: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    lines: Entity<Lines>,
    offset_open: bool,
    /// Whether some of the card is in view: it stands under the fold.
    seen: bool,
    _changes: [Subscription; 2],
}

impl Card {
    pub fn new(
        player: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&player, |card: &mut Self, _, cx| card.changed(cx)),
                cx.observe(&lyrics, |card: &mut Self, _, cx| card.changed(cx)),
            ],
            lines: cx.new(|cx| Lines::new(player.clone(), lyrics.clone(), cx)),
            player,
            lyrics,
            offset_open: false,
            seen: false,
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let now = self.player.read(cx);
        // Under the page that has the window nobody sees it.
        let shown = now.is_open()
            && matches!(now.session.style, Style::Classic | Style::Expressive)
            && !self.lyrics.read(cx).full_window;
        let seen = shown && self.seen;
        self.lines.update(cx, |lines, cx| lines.show(seen, cx));
        if shown {
            cx.notify();
        }
    }
}

/// Opens the sheet a card of these lyrics is made in, on the line being sung.
pub(in crate::ui) fn share_lyrics(
    player: &Entity<NowPlaying>,
    lyrics: &Entity<PlayerLyrics>,
    cx: &mut App,
) {
    let (now, lyrics) = (player.read(cx), lyrics.read(cx));
    let Some(document) = lyrics.document() else {
        return;
    };
    let line = document.sung(now.timeline.position_ms, lyrics.offset_ms);
    let shared = share::Lyrics {
        lines: document.sheet(),
        title: now.player.title.clone().into(),
        artists: now.artists().into(),
        artwork: now.player.artwork_url.clone().map(Into::into),
        seed: now.accent(),
        line: line.unwrap_or(0),
    };
    share::lyrics(shared, cx);
}

impl Render for Card {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lyrics = self.lyrics.read(cx);
        let shown = lyrics.shown();
        let timed = lyrics
            .document()
            .is_some_and(|document| document.is_timed());
        let votes = lyrics.ballots().iter().any(Option::is_some);
        let credit = shown.map_or_else(Default::default, |shown| {
            [credit::timing(shown), credit::provider(shown.provider)]
        });
        let (stepping, view) = (self.lyrics.clone(), cx.weak_entity());
        let (sharing, player) = (self.lyrics.clone(), self.player.clone());
        let whole = div().size_full().style().clone();
        let card = LyricsCard {
            shown: shown.is_some(),
            look: match self.player.read(cx) {
                now if now.session.style == Style::Expressive => CardLook::Tonal,
                now => CardLook::Raised(now.accent()),
            },
            ai: shown.is_some_and(credit::is_ai_translated),
            lines: self.lines.clone().cached(whole).into_any_element(),
            credit,
            offset_ms: lyrics.offset_ms,
            offset_open: self.offset_open,
            step: Rc::new(move |step, _, cx| {
                stepping.update(cx, |lyrics, cx| lyrics.adjust_offset(step, cx));
            }),
            vote: votes.then(|| Rc::new(|_: &mut Window, cx: &mut App| player::show_vote(cx)) as _),
            timing: timed.then(|| {
                Rc::new(move |_: &mut Window, cx: &mut App| {
                    let _ = view.update(cx, |card, cx| {
                        card.offset_open = !card.offset_open;
                        cx.notify();
                    });
                }) as _
            }),
            share: Rc::new(move |_, cx| share_lyrics(&player, &sharing, cx)),
            show: Rc::new(|_, cx| player::open_lyrics(cx)),
        };
        let (was, view) = (self.seen, cx.weak_entity());
        let watch = canvas(
            move |bounds, window, cx| {
                let seen = window.content_mask().bounds.intersects(&bounds);
                if seen != was {
                    cx.defer(move |cx| {
                        let _ = view.update(cx, |card, cx| {
                            card.seen = seen;
                            card.changed(cx);
                        });
                    });
                }
            },
            |_, (), _, _| {},
        );
        div()
            .relative()
            .child(card)
            .child(watch.absolute().inset_0())
    }
}

/// Votes on the community's lyrics on screen and on their translation.
pub struct Votes {
    lyrics: Entity<PlayerLyrics>,
    open: bool,
    _changes: Subscription,
}

impl Votes {
    pub fn new(lyrics: Entity<PlayerLyrics>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&lyrics, |votes: &mut Self, _, cx| {
                if votes.open {
                    cx.notify();
                }
            }),
            lyrics,
            open: false,
        }
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        cx.notify();
    }
}

impl Render for Votes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ballots = self.lyrics.read(cx).ballots();
        let rows: Vec<_> = [false, true]
            .into_iter()
            .zip(ballots)
            .filter_map(|(translated, ballot)| {
                let ballot = ballot?;
                let lyrics = self.lyrics.clone();
                Some(VoteRow {
                    translated,
                    id: ballot.id.clone().into(),
                    count: ballot.count,
                    state: match &ballot.state {
                        Voting::Idle => VoteState::Idle,
                        Voting::Sending => VoteState::Sending,
                        Voting::Sent { up } => VoteState::Sent { up: *up },
                        Voting::Failed(error) => VoteState::Failed(error.clone().into()),
                    },
                    vote: Rc::new(move |up, _, cx| {
                        lyrics.update(cx, |lyrics, cx| lyrics.vote(translated, up, cx));
                    }),
                })
            })
            .collect();
        let view = cx.weak_entity();
        let close = move |_: &mut Window, cx: &mut App| {
            let _ = view.update(cx, |votes, cx| {
                votes.open = false;
                cx.notify();
            });
        };
        AlertDialog::new("lyrics-votes", t!(vote_for_lyrics))
            .open(self.open)
            .plain()
            .role(Role::BodySmall)
            .title_role(Role::LabelSmall)
            .on_dismiss(close.clone())
            .child(move || VoteRow::list(rows.clone()))
            .action(DialogAction::new(t!(cancel), close))
    }
}

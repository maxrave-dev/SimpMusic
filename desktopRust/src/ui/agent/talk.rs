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

//! The agent's chat, all of it, as its sheet shows it (AgentConversation in AgentSheet.kt).

use super::{Agent, ask, draft, now, state, suggestions::Beginning, tail::Tail};
use crate::{
    api,
    artwork::Artwork,
    components::{
        Act,
        agent::{
            AboutSong, Asked, Beta, Deed, Event, PreviewCard, ProblemCard, RememberedCard, RunCard,
            Said, SongsCard, WriteBox,
        },
        button::{Button, ButtonKind},
        dialog::{AlertDialog, DialogAction},
        icon_button::IconButton,
        scrollbar::Scrollbar,
        sheet::{Sheet, SheetHandle, SheetRest},
        text::Text,
        window_bar::raised,
    },
    i18n::figures,
    icons::Icon,
    models::agent::{Chat, Line, PreviewKind, Problem, Run},
    t,
    theme::{Theme, typography::Role},
    tn,
    ui::{
        menus::SongMenu,
        nav::{self, Route},
        pages::picture,
        session,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{collections::HashSet, rc::Rc};

/// From the edge of the sheet.
const GUTTER: f32 = 16.;

/// What stands under the lines of the chat.
#[derive(Clone, Copy, PartialEq)]
enum Foot {
    Doing,
    Preview,
    /// Nothing more can be asked before the user has set a provider up.
    NoKey,
    Problem,
    /// Nothing but its room.
    End,
}

pub(crate) struct Talk {
    /// Its sheet is open.
    open: bool,
    /// Opened from the player: what is asked is about the song that plays.
    about_song: bool,
    agent: Entity<Agent>,
    /// What is typed and not sent.
    draft: Entity<SharedString>,
    pub(super) beginning: Beginning,
    tail: Tail,
    /// How much of the width the lines have.
    width: f32,
    /// As tall as all of the chat, up to half of the window.
    rest: SheetRest,
    /// The chat its rows were counted for, and what stood under it.
    shown: (Rc<Chat>, Foot),
    /// Lines whose songs all show.
    whole: HashSet<i64>,
    /// Whether to drop this run is being asked.
    asks_about: Option<i64>,
    /// The server knows already that the answer in it was seen.
    told_seen: bool,
    _changes: [Subscription; 3],
}

impl Talk {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (agent, draft) = (state(cx), draft(cx));
        let mut talk = Self {
            open: false,
            about_song: false,
            _changes: [
                cx.observe(&agent, |talk, _, cx| talk.changed(cx)),
                cx.observe(&draft, |_, _, cx| cx.notify()),
                // It says which song plays.
                cx.observe(&session::playing(cx), |_, _, cx| cx.notify()),
            ],
            agent,
            draft,
            beginning: Beginning::default(),
            tail: Tail::new(),
            width: 0.,
            rest: SheetRest::default(),
            shown: (Rc::default(), Foot::End),
            whole: HashSet::new(),
            asks_about: None,
            told_seen: false,
        };
        talk.changed(cx);
        talk
    }

    /// Its sheet opens, or closes.
    pub fn opened(&mut self, open: bool, about_song: bool, cx: &mut Context<Self>) {
        (self.open, self.about_song) = (open, about_song);
        self.asks_about = None;
        if open {
            self.tail.restart();
            self.beginning.restart();
        }
        cx.notify();
    }

    pub fn rows(&self) -> ListState {
        self.tail.list.clone()
    }

    pub fn rest(&self) -> SheetRest {
        self.rest.clone()
    }

    /// Called as it is drawn, which it is in no hidden window: only an answer that is on the screen has been seen.
    fn see(&mut self, cx: &mut Context<Self>) {
        // On its way out the sheet is drawn as well.
        if !self.open {
            return;
        }
        let is_unseen = self.shown.0.is_unseen;
        if is_unseen && !self.told_seen {
            ask(api::agent::seen, cx);
        }
        self.told_seen = is_unseen;
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let state = self.agent.read(cx);
        let chat = state.chat.clone();
        let foot = if state.asked().is_some() {
            Foot::Preview
        } else if chat.doing.is_some() {
            Foot::Doing
        } else if !chat.is_set_up {
            Foot::NoKey
        } else if chat.problem.is_some() {
            Foot::Problem
        } else {
            Foot::End
        };
        let (before, old_foot) = self.shown.clone();
        let (old, new) = (before.lines.len(), chat.lines.len());
        let lines = before.lines.iter().zip(&chat.lines);
        let kept = lines.take_while(|(old, new)| old == new).count();
        let same = old == new && foot == old_foot;
        if same {
            // The same rows with something else in them: whoever reads one of them stays where they are.
            self.tail.list.remeasure_items(kept..new + 1);
        } else {
            // Lines come at the end, and only a new chat takes any away.
            let kept = if new >= old { old } else { 0 };
            self.tail.list.remeasure_items(0..kept);
            self.tail.list.splice(kept..old + 1, new + 1 - kept);
        }
        if new > 0 {
            self.beginning.restart();
        }
        self.shown = (chat, foot);
        if !same {
            self.tail.follow();
        }
        cx.notify();
    }

    pub(super) fn send(&mut self, text: SharedString, cx: &mut Context<Self>) {
        // While a change is shown the agent waits, and what is said is about that change.
        let busy = self.shown.0.doing.is_some() && self.shown.1 != Foot::Preview;
        if busy || text.trim().is_empty() {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        let answer = api::agent::send(&client, &text);
        let draft = self.draft.clone();
        type_in(&draft, SharedString::default(), cx);
        cx.spawn(async move |_, cx| {
            let Err(error) = answer.await else {
                return;
            };
            cx.update(|cx| {
                session::fail(error, cx);
                // It was not heard, and is there to be said again.
                if draft.read(cx).is_empty() {
                    type_in(&draft, text, cx);
                }
            });
        })
        .detach();
    }

    fn row(&self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let chat = self.shown.0.clone();
        let Some(line) = chat.lines.get(index) else {
            return self.foot(&chat, cx);
        };
        match line {
            Line::Asked { text, .. } => Asked(text.clone().into()).into_any_element(),
            Line::Said { id, text } => Said {
                id: *id,
                text: text.clone().into(),
                width: self.width,
            }
            .into_any_element(),
            Line::Did { deed, .. } => Deed {
                text: deed.done().into(),
                working: false,
                in_vain: deed.is_in_vain(),
            }
            .into_any_element(),
            Line::Songs {
                id,
                songs,
                is_saved,
            } => {
                let id = *id;
                let whole = self.whole.contains(&id);
                let count = if whole { songs.len() } else { SongsCard::FEW };
                let rows = songs.iter().take(count).enumerate().map(|(place, song)| {
                    let options = RowOptions {
                        menu: SongMenu::default(),
                        play: Some(Rc::new(move |_, cx: &mut App| {
                            ask(|client| api::agent::play(client, id, place), cx);
                        })),
                        still: true,
                        ..RowOptions::default()
                    };
                    let row = SharedString::from(format!("agent-song-{id}-{place}"));
                    song_row(row, song, options, window, cx).into_any_element()
                });
                let rows = rows.collect();
                let page = cx.weak_entity();
                let more = (count < songs.len()).then(|| -> Act {
                    Rc::new(move |_, cx| {
                        let _ = page.update(cx, |page, cx| {
                            page.whole.insert(id);
                            page.tail.stay();
                            page.tail.list.remeasure_items(index..index + 1);
                            cx.notify();
                        });
                    })
                });
                SongsCard {
                    id,
                    rows,
                    more,
                    saved: *is_saved,
                    save: save(id),
                }
                .into_any_element()
            }
            Line::Remembered {
                id,
                text,
                is_undone,
            } => {
                let id = *id;
                RememberedCard {
                    id,
                    text: text.clone().into(),
                    undone: *is_undone,
                    undo: Rc::new(move |_, cx| {
                        ask(|client| api::agent::undo(client, id), cx);
                    }),
                }
                .into_any_element()
            }
            Line::Run { id, run, is_saved } => self.run(*id, run, *is_saved, cx).into_any_element(),
            Line::Unknown => div().into_any_element(),
        }
    }

    fn run(&self, id: i64, run: &Run, saved: bool, cx: &App) -> RunCard {
        let over = run.ended_at.is_some();
        let playing = session::playing(cx);
        let sounding = playing.read(cx).player.as_ref();
        let events = run.events.iter().map(|it| {
            let title = it.title();
            Event {
                at: clock(it.at).into(),
                note: it
                    .note
                    .clone()
                    .filter(|note| *note != title)
                    .map(Into::into),
                title: title.into(),
                covers: it.covers.iter().map(|url| picture(Some(url), cx)).collect(),
                gone: it.is_gone(),
            }
        });
        RunCard {
            id,
            title: run.title.clone().into(),
            span: span(run, now()).into(),
            share: run.share(now()),
            over,
            sounding: sounding.is_some_and(|player| player.is_playing),
            events: events.collect(),
            change: self
                .shown
                .0
                .doing
                .is_none()
                .then(|| -> Act { Rc::new(|_, cx| ask(api::agent::change_run, cx)) }),
            stop: Rc::new(|_, cx| ask(api::agent::stop_run, cx)),
            saved: (over && run.played > 0).then_some(saved),
            save: save(id),
        }
    }

    fn foot(&self, chat: &Chat, cx: &App) -> AnyElement {
        match self.shown.1 {
            Foot::End => div().h(px(1.)).into_any_element(),
            Foot::NoKey => no_key().into_any_element(),
            Foot::Doing => chat.doing().map_or_else(
                || div().into_any_element(),
                |text| {
                    Deed {
                        text: text.into(),
                        working: true,
                        in_vain: false,
                    }
                    .into_any_element()
                },
            ),
            Foot::Preview => {
                let state = self.agent.read(cx);
                let Some(preview) = state.asked() else {
                    return div().into_any_element();
                };
                let (agent, id) = (self.agent.clone(), preview.id);
                PreviewCard {
                    title: (preview.kind != PreviewKind::Create).then(|| preview.title().into()),
                    body: state.body(preview, cx),
                    refuse: if preview.kind == PreviewKind::Delete {
                        t!(ai_preview_keep)
                    } else {
                        t!(cancel)
                    },
                    accept: preview.confirm(),
                    acceptable: state.acceptable(),
                    answer: Rc::new(move |yes, _, cx| {
                        agent.update(cx, |agent, cx| agent.answer(id, yes, cx));
                    }),
                }
                .into_any_element()
            }
            Foot::Problem => chat.problem.map_or_else(
                || div().into_any_element(),
                |it| problem(it, chat).into_any_element(),
            ),
        }
    }

    fn head(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::current(cx);
        let (scheme, glass) = (&theme.scheme, theme.appearance.liquid_glass);
        let new = (!self.shown.0.lines.is_empty()).then(|| {
            Button::new("agent-new", t!(agent_new_chat))
                .role(Role::LabelSmall)
                .kind(ButtonKind::Text)
                .glass()
                .color(scheme.on_surface)
                .compact()
                .leading_icon(Icon::Add)
                .on_click(cx.listener(|talk, _, _, cx| {
                    if let Some(run) = &talk.shown.0.run {
                        talk.asks_about = Some(run.id);
                        cx.notify();
                    } else {
                        begin_anew(&talk.draft, cx);
                    }
                }))
        });
        let close = IconButton::new("agent-close", Icon::Close, t!(agent_close))
            .icon_size(20.)
            .color(scheme.on_surface)
            .on_click(|_, _, cx| super::sheet(cx).update(cx, |sheet, cx| sheet.close(cx)));
        // On glass it ends where everything under it does; bare, its icon does.
        let end = if glass { GUTTER } else { 4. };
        div()
            .w_full()
            .flex_shrink_0()
            .pl(px(GUTTER))
            .pr(px(end))
            .flex()
            .items_center()
            .gap(px(8.))
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse().pl(px(end)).pr(px(GUTTER))
            })
            .child(
                div()
                    .min_w_0()
                    .child(Text::new(t!(agent)).role(Role::TitleMedium).lines(1)),
            )
            .child(Beta)
            .child(div().flex_1())
            .children(new.map(|new| div().flex_shrink_0().child(new)))
            .child(if glass {
                raised(&theme, close.size(36.).dense().glass()).into_any_element()
            } else {
                close.into_any_element()
            })
    }

    /// The song that plays, when the sheet was opened from the player.
    fn about_song(&self, cx: &App) -> Option<AboutSong> {
        let playing = session::playing(cx);
        let player = playing.read(cx).player.as_ref()?;
        (self.about_song && player.video_id.is_some()).then(|| AboutSong {
            title: player.title.clone().into(),
            artists: player.artists.join(", ").into(),
            cover: picture(player.artwork_url.as_deref(), cx),
        })
    }

    fn write_box(&self, about_song: bool, cx: &mut Context<Self>) -> WriteBox {
        let (chat, foot) = &self.shown;
        let (typed, sent) = (self.draft.clone(), cx.weak_entity());
        WriteBox {
            draft: self.draft.read(cx).clone(),
            placeholder: if *foot == Foot::Preview {
                t!(agent_say_change)
            } else if !chat.lines.is_empty() {
                t!(reply)
            } else if about_song {
                t!(agent_ask_song)
            } else {
                t!(agent_ask)
            }
            .into(),
            working: chat.doing.is_some() && *foot != Foot::Preview,
            on_type: Rc::new(move |text, _, cx| type_in(&typed, text, cx)),
            on_send: Rc::new(move |_, cx| {
                let _ = sent.update(cx, |page, cx| {
                    let said = page.draft.read(cx).clone();
                    page.send(said, cx);
                });
            }),
            on_stop: Rc::new(|_, cx| ask(api::agent::stop, cx)),
        }
    }

    /// Whether to begin anew while the agent looks after a run.
    pub fn question(&self, cx: &mut Context<Self>) -> AlertDialog {
        let run = self.shown.0.run.as_ref();
        let text = run.map(|run| match run.until {
            Some(until) => t!(agent_new_chat_run_until, run.title, clock(until)),
            None => t!(agent_new_chat_run, run.title.as_str()),
        });
        let page = cx.weak_entity();
        let close = move |cx: &mut App| {
            let _ = page.update(cx, |page, cx| {
                page.asks_about = None;
                cx.notify();
            });
        };
        let (dismiss, cancel, draft) = (close.clone(), close.clone(), self.draft.clone());
        AlertDialog::new("agent-new-question", t!(agent_new_chat_question))
            .open(self.asks_about.is_some() && self.asks_about == run.map(|run| run.id))
            .text(text.unwrap_or_default())
            .on_dismiss(move |_, cx| dismiss(cx))
            .action(DialogAction::new(t!(cancel), move |_, cx| cancel(cx)))
            .action(DialogAction::new(t!(agent_new_chat), move |_, cx| {
                close(cx);
                begin_anew(&draft, cx);
            }))
    }
}

impl Talk {
    fn lines(&mut self, window: &mut Window, cx: &mut Context<Self>) -> List {
        self.tail.glide(window, cx);
        // As wide as the rows were drawn last; before that, as wide as the sheet is going to be. Not asked for by the
        // rows themselves: the list is busy while they are made.
        let drawn = f32::from(self.tail.list.viewport_bounds().size.width);
        let sheet = if drawn > 0. {
            drawn
        } else {
            Sheet::content_width(window.viewport_size().width.into(), cx)
        };
        self.width = sheet - 2. * GUTTER;
        let page = cx.entity();
        list(self.tail.list.clone(), move |index, window, cx| {
            page.update(cx, |page, cx| {
                div()
                    .w_full()
                    .px(px(GUTTER))
                    .py(px(5.))
                    .child(page.row(index, window, cx))
                    .into_any_element()
            })
        })
        .size_full()
    }

    /// Reads how tall what is under it came out, the lines of the chat or what stands in their place, and has the window
    /// drawn again when something has to move. Around it the sheet has `around` more.
    fn measure(&self, around: f32) -> impl IntoElement + use<> {
        let (tail, natural) = (self.tail.clone(), self.rest.natural.clone());
        let (chat, foot) = &self.shown;
        let last = (!chat.lines.is_empty()).then_some(chat.lines.len());
        // Of a change to a playlist the beginning, which says what it is: its buttons can be a long way down.
        let whole = *foot == Foot::Preview;
        canvas(
            move |bounds, window, _| {
                let half = f32::from(window.viewport_size().height) / 2.;
                let measured = match last {
                    Some(last) => tail.measure(last, whole, half),
                    None => Some((bounds.size.height.into(), false)),
                };
                let Some((tall, moves)) = measured else {
                    return;
                };
                let all = tall.min(half) + around;
                if natural.replace(all) != all || moves {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    fn whole(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        const HEAD: f32 = 48.;
        const GAP: f32 = 12.;
        let chat = self.shown.0.clone();
        let song = self.about_song(cx);
        let about_song = song.is_some();
        let write = self.can_write().then(|| self.write_box(about_song, cx));
        let foot = write.as_ref().map_or(0., |_| GAP + WriteBox::HEIGHT) + GAP;
        let around = SheetHandle::HEIGHT + HEAD + foot;
        let room = div().relative().flex_1().min_h_0().w_full();
        let body = if !chat.lines.is_empty() {
            let bar = Scrollbar::vertical("agent-scrollbar", self.tail.list.clone());
            room.child(self.lines(window, cx))
                .child(self.measure(around))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(4.))
                        .child(bar),
                )
        } else {
            let column = div()
                .relative()
                .w_full()
                .flex_shrink_0()
                .px(px(GUTTER))
                .pt(px(4.))
                .flex()
                .flex_col()
                .gap(px(12.));
            let column = if self.is_ready() {
                let words = chat.is_on.then(|| self.beginning.row(about_song, cx));
                column.children(song).children(words)
            } else {
                column.child(no_key())
            };
            // Beside the box to write in, however far the sheet is pulled up.
            room.flex()
                .flex_col()
                .justify_end()
                .overflow_hidden()
                .child(column.child(self.measure(around)))
        };
        let write = write.map(|write| {
            div()
                .flex_shrink_0()
                .px(px(GUTTER))
                .pt(px(GAP))
                .child(write)
        });
        div()
            .id("agent-sheet")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_shrink_0().child(SheetHandle))
            .child(self.head(cx).h(px(HEAD)))
            .child(body)
            .children(write)
            .child(div().flex_shrink_0().h(px(GAP)))
    }

    /// It can be switched off while its sheet is open: settings come from the phone as well.
    fn can_write(&self) -> bool {
        self.shown.0.is_on && self.is_ready()
    }

    /// What goes on already, and a change that waits for a yes or a no, are there whatever becomes of the provider.
    fn is_ready(&self) -> bool {
        self.shown.1 != Foot::NoKey
    }
}

impl Render for Talk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        self.see(cx);
        self.whole(window, cx)
    }
}

/// What was typed was meant for the chat that goes.
fn begin_anew(draft: &Entity<SharedString>, cx: &mut App) {
    type_in(draft, SharedString::default(), cx);
    ask(api::agent::new_chat, cx);
}

fn type_in(draft: &Entity<SharedString>, text: SharedString, cx: &mut App) {
    draft.update(cx, |draft, cx| {
        *draft = text;
        cx.notify();
    });
}

fn save(line: i64) -> Act {
    Rc::new(move |_, cx| ask(|client| api::agent::save(client, line), cx))
}

fn open_settings() -> Act {
    Rc::new(|_, cx| nav::open(Route::Settings, cx))
}

/// "23:00", as the agent itself writes a time.
pub(in crate::ui) fn clock(at: i64) -> String {
    jiff::Timestamp::from_millisecond(at).map_or_else(
        |_| String::new(),
        |at| {
            figures::time(
                at.to_zoned_datetime(jiff::tz::TimeZone::system())
                    .datetime(),
            )
        },
    )
}

/// When a run ends, or from when to when it went.
fn span(run: &Run, now: i64) -> String {
    match (run.ended_at, run.until) {
        (Some(end), _) => format!(
            "{} · {}",
            t!(agent_run_over, clock(run.started_at), clock(end)),
            tn!(agent_songs, run.played, run.played)
        ),
        (None, Some(until)) => {
            let left = figures::listening_time((until - now).max(60_000) / 1_000);
            t!(agent_run_left, clock(until), left)
        }
        (None, None) => t!(agent_run_no_end).into(),
    }
}

fn no_key() -> ProblemCard {
    ProblemCard {
        title: t!(agent_no_key).into(),
        text: t!(agent_no_key_text).into(),
        first: (
            t!(agent_use_kilo),
            Rc::new(|_, cx| ask(api::agent::use_kilo, cx)),
        ),
        second: (t!(agent_add_key), open_settings()),
    }
}

fn problem(problem: Problem, chat: &Chat) -> ProblemCard {
    let provider = chat.provider.as_deref().unwrap_or(t!(ai_provider));
    let (title, text) = match problem {
        Problem::Limit => (t!(agent_limit, provider), t!(agent_limit_text).to_owned()),
        Problem::Rejected => (
            t!(agent_rejected, provider),
            chat.said
                .clone()
                .filter(|said| !said.trim().is_empty())
                .unwrap_or_else(|| t!(agent_rejected_text).into()),
        ),
        Problem::NoConnection => (
            t!(agent_no_connection).into(),
            t!(agent_no_connection_text).into(),
        ),
        Problem::Failed => (t!(agent_failed).into(), t!(agent_failed_text).into()),
    };
    ProblemCard {
        title: title.into(),
        text: text.into(),
        first: (t!(agent_settings), open_settings()),
        second: (
            t!(agent_try_again),
            Rc::new(|_, cx| ask(api::agent::retry, cx)),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{clock, span};
    use crate::models::agent::Run;

    #[test]
    fn a_run_says_when_it_ends_and_afterwards_how_long_it_went() {
        let mut run = Run {
            id: 1,
            title: "Soft".into(),
            started_at: 1_800_000_000_000,
            until: None,
            ended_at: None,
            played: 1,
            events: Vec::new(),
        };
        let now = run.started_at;
        assert_eq!(span(&run, now), "No end time");
        let end = now + 2 * 3_600_000 + 60_000;
        run.until = Some(end);
        assert_eq!(
            span(&run, now),
            format!("Until {} · 2 h 1 min left", clock(end))
        );
        run.ended_at = Some(end);
        assert_eq!(
            span(&run, now),
            format!("{} – {} · 1 song", clock(now), clock(end))
        );
    }
}

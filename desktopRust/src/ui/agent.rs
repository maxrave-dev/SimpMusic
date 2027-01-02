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

//! The agent as every place of the window shows it: its chat, and the change to a playlist that waits for the user. Both
//! belong to the server, and are told whole whenever something in them changes. The sheet its marks open is here too.

mod suggestions;
mod tail;
mod talk;

use self::talk::Talk;
pub(super) use self::talk::clock;
use super::{menus, nav, player::loudness, session};
use crate::{
    api::{self, Client, Request},
    artwork::Picture,
    components::{
        agent::{PreviewBody, PreviewSong},
        agent_mark::AgentMark,
        sheet::Sheet,
    },
    models::agent::{Chat, Preview, PreviewKind},
    t,
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

/// What the user has made of the change that is shown.
#[derive(Clone, Default)]
pub(crate) struct Edits {
    pub name: SharedString,
    /// The places of the songs that are left out.
    pub without: Vec<usize>,
    pub whole: bool,
}

pub(crate) struct Agent {
    pub chat: Rc<Chat>,
    /// The server has told of it. Until then it is not known whether it is switched on.
    is_told: bool,
    /// The last one there was, kept while its dialog fades out.
    preview: Option<Rc<Preview>>,
    waiting: bool,
    edits: Edits,
    /// Draws what counts down in minutes again.
    clock: Option<Task<()>>,
}

struct Installed {
    agent: Entity<Agent>,
    draft: Entity<SharedString>,
}
impl Global for Installed {}

struct Opened(Entity<AgentSheet>);
impl Global for Opened {}

pub(crate) fn install(cx: &mut App) -> Entity<Agent> {
    let agent = cx.new(|_| Agent {
        chat: Rc::default(),
        is_told: false,
        preview: None,
        waiting: false,
        edits: Edits::default(),
        clock: None,
    });
    let draft = cx.new(|_| SharedString::default());
    cx.set_global(Installed {
        agent: agent.clone(),
        draft,
    });
    let sheet = cx.new(AgentSheet::new);
    cx.set_global(Opened(sheet));
    agent
}

pub(crate) fn state(cx: &App) -> Entity<Agent> {
    cx.global::<Installed>().agent.clone()
}

/// What is typed to it and not sent yet.
fn draft(cx: &App) -> Entity<SharedString> {
    cx.global::<Installed>().draft.clone()
}

pub(crate) fn sheet(cx: &App) -> Entity<AgentSheet> {
    cx.global::<Opened>().0.clone()
}

/// Opens the chat over whatever is there, about the song that plays when the player asks for it.
pub(crate) fn show(about_song: bool, cx: &mut App) {
    sheet(cx).update(cx, |sheet, cx| sheet.show(about_song, cx));
}

/// The chat over the page it is asked from (AgentSheet.kt). It grows with what is said, up to half of the window, and is
/// pulled up to all of it.
pub(crate) struct AgentSheet {
    open: bool,
    about_song: bool,
    talk: Entity<Talk>,
    /// It makes way for any page that is opened, by the user or by what they have asked for.
    _left: Option<Subscription>,
    /// The change to a playlist that waits for the user, by its number.
    asks: Option<i64>,
    _asked: Subscription,
}

impl AgentSheet {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            about_song: false,
            talk: cx.new(Talk::new),
            _left: nav::on_change(cx, Self::close),
            asks: None,
            _asked: cx.observe(&state(cx), Self::come_back),
        }
    }

    /// Closed by the user or out of the way of a page, it comes back with a change that waits for a yes or a no, once for
    /// each: nothing else would say what the agent waits for.
    fn come_back(&mut self, agent: Entity<Agent>, cx: &mut Context<Self>) {
        let asks = agent.read(cx).asked().map(|preview| preview.id);
        let is_new = asks.is_some() && asks != self.asks;
        self.asks = asks;
        if is_new && self.open {
            // The menu of a song in the chat would stand in front of it.
            menus::clear(cx);
        } else if is_new {
            self.set(true, cx);
        }
    }

    fn show(&mut self, about_song: bool, cx: &mut Context<Self>) {
        self.about_song = about_song;
        self.set(true, cx);
    }

    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.set(false, cx);
        }
    }

    fn set(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        let about_song = self.about_song;
        self.talk
            .update(cx, |talk, cx| talk.opened(open, about_song, cx));
        cx.notify();
    }
}

impl Render for AgentSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (sheet, talk) = (cx.weak_entity(), self.talk.clone());
        let question = talk.update(cx, |talk, cx| talk.question(cx));
        let sheet = Sheet::new("agent-chat")
            .rests_at(talk.read(cx).rest())
            .rows(talk.read(cx).rows())
            .label(t!(agent))
            .open(self.open)
            .on_dismiss(move |_, cx| {
                let _ = sheet.update(cx, Self::close);
            })
            .child(move || talk.clone());
        div().child(sheet).child(question)
    }
}

/// The mark for a button, None while the agent is switched off in Settings.
pub(crate) fn mark(cx: &App) -> Option<AgentMark> {
    let chat = &cx.try_global::<Installed>()?.agent.read(cx).chat;
    chat.is_on.then(|| AgentMark {
        mood: chat.mood,
        share: chat
            .run
            .as_ref()
            .and_then(|run| run.share(now()))
            .unwrap_or(1.),
        sound: loudness::sound(cx),
        ink: white(),
        size: 24.,
    })
}

/// It is known to be switched off in Settings.
pub(crate) fn is_off(cx: &App) -> bool {
    cx.try_global::<Installed>().is_some_and(|it| {
        let agent = it.agent.read(cx);
        agent.is_told && !agent.chat.is_on
    })
}

/// Milliseconds since 1970.
pub(crate) fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// Asks the server for something. What comes of it is told with the chat.
pub(crate) fn ask(request: impl FnOnce(&Client) -> Request<()>, cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let answer = request(&client);
    cx.spawn(async move |cx| {
        if let Err(error) = answer.await {
            cx.update(|cx| session::fail(error, cx));
        }
    })
    .detach();
}

impl Agent {
    pub(crate) fn changed(&mut self, chat: Chat, cx: &mut Context<Self>) {
        let counts = chat.run.as_ref().is_some_and(|run| run.until.is_some());
        if !counts {
            self.clock = None;
        } else if self.clock.is_none() {
            self.clock = Some(cx.spawn(async move |agent, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_secs(20))
                        .await;
                    if agent.update(cx, |_, cx| cx.notify()).is_err() {
                        return;
                    }
                }
            }));
        }
        self.chat = Rc::new(chat);
        self.is_told = true;
        cx.notify();
    }

    pub(crate) fn preview_changed(&mut self, preview: Option<Preview>, cx: &mut Context<Self>) {
        self.waiting = preview.is_some();
        if let Some(preview) = preview {
            if self.preview.as_ref().is_none_or(|old| old.id != preview.id) {
                self.edits = Edits {
                    name: preview.name.clone().into(),
                    ..Edits::default()
                };
            }
            self.preview = Some(Rc::new(preview));
        }
        cx.notify();
    }

    /// The change that waits for the user, or the last one that did.
    fn last(&self, is_agent: bool) -> Option<&Rc<Preview>> {
        self.preview.as_ref().filter(|it| it.is_agent == is_agent)
    }

    /// The agent's own, for its chat.
    pub(crate) fn asked(&self) -> Option<&Rc<Preview>> {
        self.last(true).filter(|_| self.waiting)
    }

    /// An AI app's, for a dialog, and whether it still waits.
    pub(crate) fn asked_from_outside(&self) -> Option<(&Rc<Preview>, bool)> {
        self.last(false).map(|preview| (preview, self.waiting))
    }

    /// Whether anything is left to say yes to.
    pub(crate) fn acceptable(&self) -> bool {
        let Some(preview) = &self.preview else {
            return false;
        };
        let has_songs = !preview.can_leave_out || self.edits.without.len() < preview.songs.len();
        has_songs && !self.edits.name.trim().is_empty()
    }

    /// Answers the change `id`. A press on one that has made way for another since it was drawn is about neither.
    pub(crate) fn answer(&mut self, id: i64, accepted: bool, cx: &mut Context<Self>) {
        let waits = self.preview.clone().filter(|_| self.waiting);
        let Some(preview) = waits.filter(|preview| preview.id == id) else {
            return;
        };
        let edits = self.edits.clone();
        let name = (preview.kind == PreviewKind::Create).then(|| edits.name.trim().to_owned());
        ask(
            |client| {
                api::agent::answer(
                    client,
                    preview.id,
                    accepted,
                    name.as_deref(),
                    &edits.without,
                )
            },
            cx,
        );
    }

    fn edit(agent: &WeakEntity<Self>, id: i64, cx: &mut App, edit: impl FnOnce(&mut Edits)) {
        let _ = agent.update(cx, |agent, cx| {
            if agent.preview.as_ref().is_some_and(|it| it.id == id) {
                edit(&mut agent.edits);
                cx.notify();
            }
        });
    }

    /// What `preview` would do, with what the user has made of it.
    pub(crate) fn body(&self, preview: &Preview, cx: &App) -> PreviewBody {
        let agent = state(cx).downgrade();
        let art = session::artwork(cx);
        let songs = preview.songs.iter().enumerate().map(|(place, song)| {
            let cover = song.thumbnails.as_ref().and_then(|all| all.last());
            PreviewSong {
                title: song.title.clone().into(),
                artists: song.artist_names().into(),
                cover: cover.map_or(Picture::None, |cover| {
                    Picture::Remote(art.clone(), cover.url.clone().into())
                }),
                left_out: self.edits.without.contains(&place),
            }
        });
        let (named, turned, opened) = (agent.clone(), agent.clone(), agent);
        let id = preview.id;
        PreviewBody {
            name: (preview.kind == PreviewKind::Create).then(|| self.edits.name.clone()),
            about: preview.about(&self.edits.without).into(),
            songs: songs.collect(),
            whole: self.edits.whole,
            more: preview.more().into(),
            can_leave_out: preview.can_leave_out,
            on_name: Rc::new(move |name, _, cx| {
                Self::edit(&named, id, cx, |edits| edits.name = name)
            }),
            on_song: Rc::new(move |place, _, cx| {
                Self::edit(&turned, id, cx, |edits| {
                    let left = edits.without.len();
                    edits.without.retain(|it| *it != place);
                    if edits.without.len() == left {
                        edits.without.push(place);
                    }
                });
            }),
            on_whole: Rc::new(move |_, cx| Self::edit(&opened, id, cx, |edits| edits.whole = true)),
        }
    }
}

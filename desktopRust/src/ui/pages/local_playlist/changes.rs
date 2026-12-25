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

//! What changes the playlist: its songs, its name and cover, and the one on YouTube it goes with.

use super::{HEADER, Joining, LocalPlaylist};
use crate::{
    api::{self, Client, Request},
    icons::Icon,
    models::{collection::Message, local::Done, track::Track},
    t,
    ui::{
        menus::{self, Extra, LocalPlaylistMenu},
        nav,
        selection::Extras,
        session,
    },
};
use gpui_kit::*;
use std::rc::Rc;

impl LocalPlaylist {
    /// Sends a change that says nothing unless it fails.
    pub(super) fn post(request: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = request(&client);
            cx.spawn(async move |_, cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    /// Sends a change and hands over the answer, also when the page is one step further by then. YouTube takes a long
    /// playlist a hundred songs at a time, which can go on for minutes.
    fn change<T: 'static>(
        &mut self,
        request: impl FnOnce(&Client, i64) -> Request<T>,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        let request = session::client(cx).map(|client| request(&client.patient(), self.id));
        let Some(request) = request else {
            self.busy.0 = false;
            return session::toast(t!(unavailable), cx);
        };
        cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| {
                playlist.busy.0 = false;
                done(playlist, answer, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Says how it went, and shows the playlist as it now is.
    fn said(&mut self, answer: anyhow::Result<Message>, cx: &mut Context<Self>) {
        match answer {
            Ok(said) => session::toast(said.message, cx),
            Err(error) => session::fail(error, cx),
        }
        self.look_again(cx);
    }

    /// The song stands in its new place at once, and goes back should the playlist not take it there.
    pub(super) fn move_song(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let synced = self.page.as_ref().is_some_and(|page| page.synced);
        if from == to || to >= self.rows.len() || session::client(cx).is_none() {
            return;
        }
        let Some(row) = self.rows.get(from).and_then(|track| track.row) else {
            return;
        };
        self.place(from, to);
        if synced {
            self.busy = (true, t!(updating));
        }
        let request =
            |client: &Client, id| api::local_playlist::move_song(client, id, from, to, synced);
        self.change(request, cx, move |this, answer, cx| {
            if let Err(error) = answer {
                session::fail(error, cx);
                if from < this.rows.len()
                    && this.rows.get(to).and_then(|track| track.row) == Some(row)
                {
                    this.place(to, from);
                }
            }
        });
    }

    fn place(&mut self, from: usize, to: usize) {
        let rows = Rc::make_mut(&mut self.rows);
        if from < to {
            rows[from..=to].rotate_left(1);
        } else {
            rows[to..=from].rotate_right(1);
        }
        let (first, last) = (from.min(to), from.max(to));
        self.frame
            .scroll
            .remeasure_items(HEADER + first..HEADER + last + 1);
    }

    /// Takes this copy of the song out, and no other.
    pub(super) fn remove(&mut self, track: &Track, cx: &mut Context<Self>) {
        let Some(row) = track.row else { return };
        let request =
            |client: &Client, id| api::local_playlist::remove(client, id, row, &track.video_id);
        self.change(request, cx, move |this, answer, cx| {
            // A row the database no longer has must not stay on screen either.
            this.drop_rows(|track| track.row == Some(row), cx);
            this.said(answer, cx);
        });
    }

    /// What can be done with the picked songs here alone.
    pub(super) fn removal(&self, cx: &Context<Self>) -> Extras {
        let playlist = cx.weak_entity();
        Rc::new(move |_| {
            let playlist = playlist.clone();
            vec![Extra {
                icon: Icon::Delete,
                label: t!(remove_from_playlist).into(),
                tint: Some(red()),
                act: Rc::new(move |_, cx| {
                    let _ = playlist.update(cx, Self::remove_picked);
                }),
            }]
        })
    }

    fn remove_picked(&mut self, cx: &mut Context<Self>) {
        let picked = self.frame.selection.read(cx).tracks().to_vec();
        self.frame
            .selection
            .update(cx, |picked, cx| picked.exit(cx));
        let rows: Vec<_> = picked
            .iter()
            .filter_map(|track| Some((track.row?, track.video_id.as_str())))
            .collect();
        if rows.is_empty() {
            return;
        }
        let gone: Vec<_> = picked.iter().map(|track| track.row).collect();
        self.drop_rows(|track| gone.contains(&track.row), cx);
        let request = |client: &Client, id| api::local_playlist::remove_rows(client, id, &rows);
        self.change(request, cx, |this, answer, cx| {
            if answer.is_err() {
                // They are still in it.
                this.read_again(cx);
            }
            let answer = answer.map(|_| Message {
                message: t!(delete_song_from_playlist).into(),
            });
            this.said(answer, cx);
        });
    }

    pub(super) fn add_suggested(&mut self, video_id: &str, cx: &mut Context<Self>) {
        let Some(suggestions) = &mut self.suggestions else {
            return;
        };
        let Some(index) = suggestions
            .tracks
            .iter()
            .position(|track| track.video_id == video_id)
        else {
            return;
        };
        let track = suggestions.tracks.remove(index);
        let added = track.clone();
        let request = |client: &Client, id| api::local_playlist::add(client, id, &added);
        self.change(request, cx, move |this, answer, cx| {
            let added = match answer {
                Ok(added) => added,
                Err(error) => return session::fail(error, cx),
            };
            session::toast(added.message, cx);
            // It goes to the end of a list that is all here; a longer one gets to it by itself.
            let whole = this.next.is_none() && this.reading.is_none();
            let there = this.rows.iter().any(|row| row.video_id == track.video_id);
            if whole && !there && added.row.is_some() {
                let end = HEADER + this.rows.len();
                Rc::make_mut(&mut this.rows).push(Track {
                    row: added.row,
                    ..track
                });
                this.frame.splice(end..end, 1);
            }
            this.look_again(cx);
        });
    }

    pub(super) fn menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        let act = |act: fn(&mut Self, &mut Context<Self>)| -> menus::Act {
            let playlist = cx.weak_entity();
            Rc::new(move |_, cx| {
                let _ = playlist.update(cx, act);
            })
        };
        let text = |edit: fn(&mut Self, String, &mut Context<Self>)| -> menus::Text {
            let playlist = cx.weak_entity();
            Rc::new(move |text, _, cx| {
                let _ = playlist.update(cx, |this, cx| edit(this, text, cx));
            })
        };
        let menu = LocalPlaylistMenu {
            id: self.id,
            title: page.title.clone().into(),
            artwork: page.thumbnail.clone().map(Into::into),
            youtube_id: page.youtube_id.clone(),
            edit_title: text(Self::rename),
            edit_artwork: text(Self::set_cover),
            add_to_queue: act(Self::add_to_queue),
            sync: act(|this, cx| {
                let synced = this.page.as_ref().is_some_and(|page| page.synced);
                let question = if synced {
                    Joining::Unsync
                } else {
                    Joining::Sync
                };
                this.question = (true, question);
                cx.notify();
            }),
            update: act(Self::update_songs),
            delete: act(Self::delete),
        };
        menus::local_playlist(menu, window, cx);
    }

    fn rename(&mut self, title: String, cx: &mut Context<Self>) {
        self.busy = (true, t!(updating));
        self.change(
            |client, id| api::local_playlist::rename(client, id, &title),
            cx,
            Self::said,
        );
    }

    fn set_cover(&mut self, cover: String, cx: &mut Context<Self>) {
        self.busy = (true, t!(updating));
        let request = |client: &Client, id| api::local_playlist::set_cover(client, id, &cover);
        self.change(request, cx, |this, answer, cx| {
            let answer = answer.map(|_| Message {
                message: t!(updated).into(),
            });
            this.said(answer, cx);
        });
    }

    fn add_to_queue(&mut self, cx: &mut Context<Self>) {
        self.busy = (true, t!(add_to_queue));
        self.change(
            api::local_playlist::add_to_queue,
            cx,
            |_, answer, cx| match answer {
                Ok(Done { done: true }) => session::toast(t!(added_to_queue), cx),
                Ok(_) => session::toast(t!(playlist_is_empty), cx),
                Err(error) => session::fail(error, cx),
            },
        );
    }

    pub(super) fn answer(&mut self, yes: bool, cx: &mut Context<Self>) {
        self.question.0 = false;
        cx.notify();
        match self.question.1 {
            Joining::Sync if yes => self.sync(cx),
            Joining::Unsync if yes => self.unsync(cx),
            _ => {}
        }
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        session::toast(t!(syncing), cx);
        self.busy = (true, t!(syncing));
        self.change(api::local_playlist::sync, cx, |this, answer, cx| {
            let Some(page) = &mut this.page else { return };
            match answer {
                Ok(there) => {
                    page.synced = true;
                    page.linked = true;
                    page.youtube_id = Some(there.youtube_id);
                    session::toast(t!(synced), cx);
                }
                Err(error) => {
                    page.synced = false;
                    session::fail(error, cx);
                }
            }
            this.look_again(cx);
        });
    }

    fn unsync(&mut self, cx: &mut Context<Self>) {
        session::toast(t!(unsyncing), cx);
        self.busy = (true, t!(unsyncing));
        self.change(api::local_playlist::unsync, cx, |this, answer, cx| {
            if let (Ok(_), Some(page)) = (&answer, &mut this.page) {
                page.synced = false;
                page.linked = false;
                page.youtube_id = None;
            }
            let answer = answer.map(|_| Message {
                message: t!(unsynced).into(),
            });
            this.said(answer, cx);
        });
    }

    /// Brings the songs of the playlist on YouTube here.
    fn update_songs(&mut self, cx: &mut Context<Self>) {
        session::toast(t!(syncing), cx);
        self.busy = (true, t!(syncing));
        self.change(
            api::local_playlist::update,
            cx,
            |this, answer, cx| match answer {
                Ok(Done { done: true }) => {
                    session::toast(t!(updated), cx);
                    this.look_again(cx);
                    this.read_again(cx);
                }
                Ok(_) => {}
                Err(error) => session::fail(error, cx),
            },
        );
    }

    /// The page goes at once; what became of the playlist is said wherever that leads.
    fn delete(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let request = api::local_playlist::delete(&client, self.id);
        cx.spawn(async move |_, cx| {
            let answer = request.await;
            cx.update(|cx| match answer {
                Ok(()) => session::toast(t!(delete), cx),
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
        nav::back(cx);
    }
}

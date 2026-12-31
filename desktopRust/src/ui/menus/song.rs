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

//! The ⋯ of a song: NowPlayingBottomSheet, row by row in its order.

use super::{
    Act, Host, Me, Menu, ShareKind, SongMenu, ask, begin_pictures, block, client, end, facts, host,
    leave, lyrics, picture, pin::PinRow, playlists, post_for, queue_row, share, share_image,
    simple, sleep, wire::Download,
};
use crate::{
    api::{
        self, Client, Request,
        menu::{Count, Facts, Rated, SleepChoice, Song},
    },
    components::{
        dialog::{AlertDialog, DialogAction},
        menu_parts::{LikeRow, SheetGrip},
        reveal::Crossfade,
        sheet::{SheetHeader, SheetRow},
        tip::Tipped,
    },
    icons::Icon,
    models::{
        home::Endpoint,
        speed_dial::{Pin, PinKind},
        track::{QueueSource, Track},
    },
    t,
    theme::{self, Theme, typography::Role},
    ui::{nav::Route, play::radio_name, session, songs},
};
use gpui_kit::*;
use std::slice::from_ref;

#[derive(Clone, Copy, PartialEq)]
enum Asking {
    StopSleeping,
    DeleteLyrics,
}

pub(super) struct SongSheet {
    me: Me,
    song: Song,
    menu: SongMenu,
    pin: Entity<PinRow>,
    /// The dislike is on its way.
    disliking: bool,
    asking: Option<Asking>,
    /// What the dialog asked last, which it goes on showing while it leaves.
    asked: Asking,
    reading: Task<()>,
    _stored: Subscription,
    /// Its place in the queue decides what can be done with it.
    _queue: Option<Subscription>,
}

pub(super) fn open(track: &Track, menu: SongMenu, cx: &mut App) {
    let Some(client) = client(cx) else {
        return;
    };
    let over_dark = theme::pressed_over_dark(cx);
    let song = api::menu::song_of(&client, track);
    let facts = api::menu::facts(&client);
    host(cx).update(cx, |host, cx| {
        host.opening = cx.spawn(async move |host: WeakEntity<Host>, cx| {
            let (song, facts) = (song.await, facts.await);
            let _ = host.update(cx, |host, cx| {
                if let Ok(facts) = facts {
                    host.facts = facts;
                }
                match song {
                    Ok(song) => {
                        host.show(over_dark, cx, |me, cx| SongSheet::new(me, song, menu, cx))
                    }
                    Err(error) => session::fail(error, cx),
                }
            });
        });
    });
}

impl SongSheet {
    fn new(me: Me, song: Song, menu: SongMenu, cx: &mut Context<Self>) -> Self {
        let stored = cx.observe(&songs::store(cx), |this, _, cx| this.read(cx));
        let now = menu.queue_row.as_ref().and_then(|(_, now)| now.upgrade());
        let queue = now.map(|now| cx.observe(&now, |_, _, cx| cx.notify()));
        let pin = Pin {
            artists: song.artists.clone(),
            ..Pin::new(PinKind::Song, &song.video_id, &song.title).thumbnail(song.thumbnail.clone())
        };
        Self {
            me,
            pin: PinRow::new(pin, cx),
            song,
            menu,
            disliking: false,
            asking: None,
            asked: Asking::StopSleeping,
            reading: Task::ready(()),
            _stored: stored,
            _queue: queue,
        }
    }

    /// Reads the song's row again: something here or elsewhere changed it.
    fn read(&mut self, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let song = api::menu::song(&client, &self.song.video_id);
            self.reading = cx.spawn(async move |this, cx| {
                if let Ok(song) = song.await {
                    let _ = this.update(cx, |this, cx| {
                        this.song = song;
                        cx.notify();
                    });
                }
            });
        }
    }

    fn like(&mut self, cx: &mut Context<Self>) {
        let liked = !self.song.liked;
        self.song.liked = liked;
        cx.notify();
        self.change(
            |client, id| api::menu::like(client, from_ref(id), liked),
            None,
            cx,
        );
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        if self.song.download() == Download::None {
            self.change(
                |client, id| api::menu::download(client, from_ref(id)),
                None,
                cx,
            );
        } else {
            self.change(
                |client, id| api::menu::remove_download(client, id),
                Some(t!(removed_download)),
                cx,
            );
        }
    }

    /// Asks for a change of the song's row, and shows what the row says then, whether it worked or not.
    fn change(
        &mut self,
        change: impl FnOnce(&Client, &String) -> Request<()>,
        said: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let Some(client) = client(cx) else {
            return self.read(cx);
        };
        let (this, request) = (cx.weak_entity(), change(&client, &self.song.video_id));
        cx.spawn(async move |_, cx| {
            let result = request.await;
            cx.update(|cx| {
                match result {
                    Ok(()) => {
                        if let Some(said) = said {
                            session::toast(said, cx);
                        }
                    }
                    Err(error) => session::fail(error, cx),
                }
                let _ = this.update(cx, |this, cx| this.read(cx));
            });
        })
        .detach();
    }

    fn queue_change(
        &self,
        change: fn(&Client, &[String]) -> Request<Count>,
        said: &'static str,
        cx: &mut App,
    ) {
        post_for(
            |client| change(client, from_ref(&self.song.video_id)),
            cx,
            move |_, cx| {
                session::toast(said, cx);
                ask(cx);
            },
        );
    }

    fn dislike(&mut self, disliked: bool, cx: &mut Context<Self>) {
        let Some(client) = client(cx) else {
            return;
        };
        self.disliking = true;
        cx.notify();
        let (this, request) = (
            cx.weak_entity(),
            api::menu::dislike(&client, &self.song.video_id, !disliked),
        );
        cx.spawn(async move |_, cx| {
            let result = request.await;
            cx.update(|cx| {
                let done = matches!(&result, Ok(Rated { done: true }));
                match result {
                    Ok(_) if done && disliked => session::toast(t!(dislike_removed), cx),
                    Ok(_) if done => session::toast(t!(disliked), cx),
                    Ok(_) => session::toast(t!(error), cx),
                    Err(error) => session::fail(error, cx),
                }
                let _ = this.update(cx, |this, cx| {
                    this.disliking = false;
                    if done {
                        this.menu.disliked = Some(!disliked);
                    }
                    cx.notify();
                });
            });
        })
        .detach();
    }

    fn ask(&mut self, question: Asking, cx: &mut Context<Self>) {
        self.asking = Some(question);
        self.asked = question;
        cx.notify();
    }

    fn question(&self, cx: &mut Context<Self>) -> AlertDialog {
        let this = cx.weak_entity();
        let dismiss = move |cx: &mut App| {
            let _ = this.update(cx, |this, cx| {
                this.asking = None;
                cx.notify();
            });
        };
        let (cancel, yes) = (dismiss.clone(), dismiss.clone());
        let (title, text, answer, act): (_, _, _, Act) = match self.asked {
            Asking::StopSleeping => (
                t!(warning),
                t!(sleep_timer_warning),
                t!(yes),
                std::rc::Rc::new(|_, cx| {
                    sleep::set(SleepChoice::Off, cx);
                }),
            ),
            Asking::DeleteLyrics => {
                let (me, delete) = (self.me, self.menu.delete_lyrics.clone());
                (
                    "",
                    t!(delete_lyrics_confirm),
                    t!(delete),
                    std::rc::Rc::new(move |window, cx| {
                        if let Some(delete) = &delete {
                            delete(window, cx);
                        }
                        me.close(cx);
                    }),
                )
            }
        };
        AlertDialog::new("menu-question", title)
            .open(self.asking.is_some())
            .role(Role::LabelSmall)
            .text(text)
            .on_dismiss(move |_, cx| dismiss(cx))
            .action(DialogAction::new(t!(cancel), move |_, cx| cancel(cx)))
            .action(DialogAction::new(answer, move |window, cx| {
                yes(cx);
                act(window, cx);
            }))
    }

    /// Closes the menu while `act` runs.
    fn acting(&self, act: &Act) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let (me, act) = (self.me, act.clone());
        move |_, window, cx| {
            me.close(cx);
            act(window, cx);
        }
    }

    fn queue_rows(&self, cx: &mut Context<Self>) -> Vec<SheetRow> {
        let Some((id, now)) = &self.menu.queue_row else {
            return Vec::new();
        };
        let Some(now) = now.upgrade() else {
            return Vec::new();
        };
        let id = *id;
        let upcoming = now.read(cx).upcoming();
        let Some(place) = upcoming.iter().position(|row| row.row_id == id) else {
            return Vec::new();
        };
        // A queued song that is already next has nowhere to go.
        let is_next = place == 0 && upcoming[0].queue_source == QueueSource::Queued;
        let mut rows = Vec::new();
        for (down, symbol, label) in [
            (false, Icon::KeyboardDoubleArrowUp, t!(move_up)),
            (true, Icon::KeyboardDoubleArrowDown, t!(move_down)),
        ] {
            if now.read(cx).adjacent_queue_anchor(id, down).is_none() {
                continue;
            }
            let now = now.clone();
            rows.push(
                SheetRow::new(
                    if down {
                        "menu-move-down"
                    } else {
                        "menu-move-up"
                    },
                    symbol,
                    label,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    now.update(cx, |now, cx| {
                        if let Some(after) = now.adjacent_queue_anchor(id, down) {
                            now.move_row(id, after, cx);
                        }
                    });
                    this.me.close(cx);
                })),
            );
        }
        if !is_next {
            rows.push(
                SheetRow::new("menu-move-next", Icon::SkipNext, t!(move_to_play_next)).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Some(client) = client(cx) {
                            api::player::move_rows_up(&client, vec![id]);
                        }
                        this.me.close(cx);
                    }),
                ),
            );
        }
        rows.push(
            SheetRow::new(
                "menu-remove-from-queue",
                Icon::Delete,
                t!(delete_from_queue),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                now.read(cx).remove_row(id, cx);
                this.me.close(cx);
            })),
        );
        rows
    }

    fn download_row(&self, cx: &mut Context<Self>) -> SheetRow {
        let refused = self.song.download_refused();
        let (symbol, label) = match self.song.download() {
            Download::None => (Icon::DownloadForOfflineOutlined, t!(download)),
            Download::Running => (Icon::Downloading, t!(cancel_download)),
            Download::Done => (Icon::DownloadForOffline, t!(remove_download)),
        };
        let row = SheetRow::new(
            "menu-download",
            symbol,
            if refused {
                t!(download_disabled_live)
            } else {
                label
            },
        )
        .disabled(refused)
        .on_click(cx.listener(|this, _, _, cx| this.download(cx)));
        if self.song.download() == Download::Done {
            row.icon_color(Theme::current(cx).downloaded())
        } else {
            row
        }
    }

    fn album_row(&self, cx: &mut Context<Self>) -> SheetRow {
        let label: SharedString = match &self.song.album {
            None => t!(no_album).into(),
            Some(album) if album.name.trim().is_empty() => t!(album).into(),
            Some(album) => album.name.clone().into(),
        };
        SheetRow::new("menu-album", Icon::Album, label)
            .disabled(self.song.album.is_none())
            .on_click(cx.listener(|this, _, window, cx| {
                if let Some(album) = &this.song.album {
                    let route = Route::Album(album.id.clone());
                    leave(route, this.menu.on_leave.clone(), window, cx);
                }
            }))
    }

    fn now_playing_rows(&self, facts: &Facts, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let sleep = host(cx).read(cx).sleep;
        let running = sleep.running();
        let timer = if running {
            Tipped::plain(
                SheetRow::new("menu-sleep-timer", Icon::AccessAlarm, sleep.label())
                    .color(Theme::seed())
                    .on_click(cx.listener(|this, _, _, cx| this.ask(Asking::StopSleeping, cx))),
            )
        } else {
            Tipped::new(
                "menu_sleep_timer",
                SheetRow::new("menu-sleep-timer", Icon::AccessAlarm, t!(sleep_timer_off))
                    .on_click(|_, _, cx| sleep::open(cx)),
            )
        };
        let speed = SheetRow::new(
            "menu-speed",
            Icon::Speed,
            if facts.crossfade {
                t!(playback_speed_pitch_disabled)
            } else {
                t!(playback_speed_pitch)
            },
        )
        .disabled(facts.crossfade)
        .on_click(|_, _, cx| simple::speed(cx));
        vec![
            Crossfade::new("menu-sleep-state", running as usize, timer).into_any_element(),
            speed.into_any_element(),
        ]
    }
}

impl Menu for SongSheet {}

impl Render for SongSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_pictures(window, cx);
        // Asking is what makes the store watch this song's row.
        let _ = songs::stored(&self.song.video_id, cx);
        let facts = facts(cx);
        let (song, menu) = (&self.song, &self.menu);
        let artwork = picture(song.thumbnail.as_deref(), cx).paint("menu-artwork", 4.);
        let act_row = |id: &'static str, symbol, label: &'static str, act: &Option<Act>| {
            act.as_ref()
                .map(|act| SheetRow::new(id, symbol, label).on_click(self.acting(act)))
        };
        div()
            .id("song-menu")
            .child(SheetGrip::new(32., 8., 6.))
            .child(SheetHeader::new(song.title.clone(), artwork).subtitle(song.artist_names()))
            .children(self.queue_rows(cx))
            .children(act_row(
                "menu-remove",
                Icon::Delete,
                t!(delete_song_from_playlist),
                &menu.remove,
            ))
            .children(act_row(
                "menu-library-delete",
                Icon::Delete,
                t!(delete),
                &menu.library_delete,
            ))
            .children(act_row(
                "menu-remove-from-cache",
                Icon::Delete,
                t!(remove_from_cache),
                &menu.remove_from_cache,
            ))
            .child(LikeRow::new("menu-like", song.liked, {
                let this = cx.weak_entity();
                move |_, cx| {
                    let _ = this.update(cx, |this, cx| this.like(cx));
                }
            }))
            .children(menu.disliked.map(|disliked| {
                let (symbol, label) = if self.disliking {
                    (Icon::ThumbDownOutline, t!(disliking))
                } else if disliked {
                    (Icon::ThumbDown, t!(remove_dislike))
                } else {
                    (Icon::ThumbDownOutline, t!(dislike_on_youtube))
                };
                SheetRow::new("menu-dislike", symbol, label)
                    .disabled(self.disliking)
                    .on_click(cx.listener(move |this, _, _, cx| this.dislike(disliked, cx)))
            }))
            .child(self.download_row(cx))
            .child(
                SheetRow::new(
                    "menu-add-to-playlist",
                    Icon::PlaylistAdd,
                    t!(add_to_a_playlist),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    playlists::open_song(this.song.video_id.clone(), cx)
                })),
            )
            .child(self.pin.clone())
            .children(menu.queue_row.is_none().then(|| {
                div()
                    .child(
                        SheetRow::new("menu-play-next", Icon::PlayCircle, t!(play_next)).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.queue_change(api::menu::play_next, t!(play_next), cx)
                            }),
                        ),
                    )
                    .child(queue_row(
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.queue_change(api::menu::add_to_queue, t!(added_to_queue), cx)
                        }),
                    ))
            }))
            .child(
                SheetRow::new("menu-artists", Icon::PeopleAlt, t!(artists)).on_click(cx.listener(
                    |this, _, _, cx| {
                        let leave = this.menu.on_leave.clone();
                        simple::artists(this.song.artists.clone(), leave, cx);
                    },
                )),
            )
            .child(self.album_row(cx))
            .child(
                SheetRow::new("menu-radio", Icon::Sensors, t!(start_radio)).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(client) = client(cx) {
                            let id = &this.song.video_id;
                            client.endpoint(
                                Endpoint {
                                    video_id: Some(id.clone()),
                                    playlist_id: Some(format!("RDAMVM{id}")),
                                    ..Endpoint::default()
                                },
                                radio_name(&this.song.title),
                            );
                        }
                        this.me.close(cx);
                    },
                )),
            )
            .children(menu.now_playing.then(|| {
                SheetRow::new("menu-lyrics-sources", Icon::Lyrics, t!(lyrics_sources))
                    .on_click(|_, _, cx| lyrics::sources(cx))
            }))
            // Nothing looks for the words of a broadcast.
            .children(
                act_row(
                    "menu-find-lyrics",
                    Icon::Search,
                    t!(find_other_lyrics),
                    &menu.find_lyrics.clone().filter(|_| !song.is_live),
                )
                .map(|row| Tipped::new("menu_find_lyrics", row)),
            )
            .children(act_row(
                "menu-add-lyrics",
                Icon::Edit,
                t!(add_lyrics),
                &menu.add_lyrics,
            ))
            .children(menu.delete_lyrics.is_some().then(|| {
                SheetRow::new("menu-delete-lyrics", Icon::Delete, t!(delete_lyrics))
                    .on_click(cx.listener(|this, _, _, cx| this.ask(Asking::DeleteLyrics, cx)))
            }))
            .children(if menu.now_playing {
                self.now_playing_rows(&facts, cx)
            } else {
                Vec::new()
            })
            .child(Tipped::new(
                "menu_block",
                SheetRow::new("menu-block", Icon::Block, t!(block_song_or_artist))
                    .on_click(cx.listener(|this, _, _, cx| block::open(this.song.clone(), cx))),
            ))
            .child(
                SheetRow::new("menu-share", Icon::Share, t!(share)).on_click(cx.listener(
                    |this, _, _, cx| share(ShareKind::Song.link(&this.song.video_id), cx),
                )),
            )
            .child(Tipped::new(
                "menu_share_image",
                share_image(
                    self.me,
                    ShareKind::Song,
                    song.title.clone().into(),
                    song.artist_names(),
                    song.thumbnail.clone().map(Into::into),
                ),
            ))
            .child(end())
            .child(self.question(cx))
    }
}

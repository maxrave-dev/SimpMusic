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

//! What the song's menu does with its lyrics: finding other ones, adding some, deleting them, and the sources they are
//! looked for in.

use super::{Me, Menu, SongMenu, client, show};
use crate::{
    api::{
        self, Client, Request,
        lyrics::{Candidate, Candidates},
    },
    components::{
        button::Button,
        divider::Divider,
        lyrics::{
            copies::{AutomaticLyrics, LyricsCopy, SearchState},
            draft::{DraftFooter, DraftHeader, DraftState, Ink, LyricsDraft},
        },
        scrollbar::Scrollbar,
        sheet::Sheet,
        sheet_lists::{SheetSwitch, SheetTitle, Source as SourceRow, SourceList},
        text_field::OutlinedTextField,
    },
    icons::Icon,
    models::{
        lyrics::{Lyrics, Preferences, Source},
        player::format_duration,
    },
    t,
    theme::typography::Role,
    tn,
    ui::{
        lyrics::{
            fetch::Song,
            read::{Timing, decode_entities},
            server::lookup,
            state::PlayerLyrics,
            user_lrc::{self, MarkKind, Problem, ProblemKind},
        },
        pages::settings::lyrics::source_name,
        player, session,
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::rc::Rc;

/// How many lines of a copy are shown before it is chosen, and how many problems are named at once.
const PREVIEW: usize = 8;
const NAMED: usize = 3;

/// Fills in what the menu of the song playing can do with its lyrics as they are now.
pub fn actions(menu: &mut SongMenu, cx: &App) {
    let player = player::lyrics_state(cx);
    let state = player.read(cx);
    let Some(song) = state.song(cx) else {
        return;
    };
    let (finding, target) = (song.clone(), player.clone());
    menu.find_lyrics = Some(Rc::new(move |_, cx| {
        find(finding.clone(), target.clone(), cx)
    }));
    if state.is_missing() {
        let target = player.clone();
        menu.add_lyrics = Some(Rc::new(move |_, cx| add(song.clone(), target.clone(), cx)));
    }
    if let Some(shown) = state.shown().cloned() {
        menu.delete_lyrics = Some(Rc::new(move |_, cx| {
            player.update(cx, |lyrics, cx| lyrics.delete(shown.clone(), cx));
        }));
    }
}

struct AddLyrics {
    me: Me,
    song: Song,
    player: Entity<PlayerLyrics>,
    text: SharedString,
}

fn add(song: Song, player: Entity<PlayerLyrics>, cx: &mut App) {
    show(cx, |me, _| AddLyrics {
        me,
        song,
        player,
        text: SharedString::default(),
    });
}

fn problem(problem: &Problem) -> (Option<SharedString>, SharedString) {
    let said = match problem.kind {
        ProblemKind::NoTime => t!(add_lyrics_no_time).into(),
        ProblemKind::BadTime => t!(add_lyrics_bad_time, problem.value).into(),
        ProblemKind::BadWordTime => t!(add_lyrics_bad_word_time, problem.value).into(),
        ProblemKind::WordTimeBackwards => t!(add_lyrics_word_time_backwards, problem.value).into(),
        ProblemKind::RepeatedWordLine => t!(add_lyrics_repeated_word_line).into(),
        ProblemKind::BadOffset => t!(add_lyrics_bad_offset).into(),
        ProblemKind::NoTimedLines => t!(add_lyrics_no_timed_lines).into(),
    };
    let line = (problem.line > 0).then(|| t!(add_lyrics_line, problem.line).into());
    (line, said)
}

fn timing(lyrics: &Lyrics) -> &'static str {
    match lyrics.timing() {
        Timing::Word => t!(rich_synced),
        Timing::Line => t!(line_synced),
        Timing::Plain => t!(unsynced),
    }
}

impl Menu for AddLyrics {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet.label(t!(add_lyrics)).height(f32::INFINITY)
    }
}

impl Render for AddLyrics {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = self.me;
        let checked = user_lrc::check(&self.text);
        let state = match &checked.lyrics {
            _ if self.text.trim().is_empty() => DraftState::Empty,
            Some(lyrics) => {
                let lines = lyrics.lines().len();
                let said = tn!(add_lyrics_lines, lines, lines);
                DraftState::Good(format!("{said} · {}", timing(lyrics)).into())
            }
            None => {
                let first = checked.problems.iter().take(NAMED).map(problem);
                DraftState::Problems(checked.problems.len(), first.collect())
            }
        };
        let marks = checked.marks.into_iter().map(|mark| {
            let ink = match mark.kind {
                MarkKind::LineTime => Ink::LineTime,
                MarkKind::WordTime => Ink::WordTime,
                MarkKind::Tag => Ink::Tag,
                MarkKind::Problem => Ink::Problem,
            };
            (mark.bytes, ink)
        });
        let marks = marks.collect();
        let names = [self.song.title.clone(), self.song.artists.join(", ")];
        let names: Vec<_> = names
            .into_iter()
            .filter(|name| !name.trim().is_empty())
            .collect();
        let (saving, typing) = (cx.weak_entity(), cx.weak_entity());
        div()
            .id("add-lyrics")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .child(DraftHeader {
                song: names.join(" · ").into(),
                can_save: checked.lyrics.is_some(),
                save: Rc::new(move |_, cx| {
                    let _ = saving.update(cx, |view, cx| {
                        let Some(lyrics) = user_lrc::check(&view.text).lyrics else {
                            return;
                        };
                        let song = view.song.clone();
                        view.player
                            .update(cx, |player, cx| player.add(song, lyrics, cx));
                        view.me.close(cx);
                    });
                }),
                close: Rc::new(move |_, cx| me.close(cx)),
            })
            .child(LyricsDraft {
                text: self.text.clone(),
                marks,
                on_type: Rc::new(move |text, _, cx| {
                    let _ = typing.update(cx, |view, cx| {
                        view.text = text;
                        cx.notify();
                    });
                }),
            })
            .child(DraftFooter(state))
    }
}

struct FindLyrics {
    me: Me,
    song: Song,
    player: Entity<PlayerLyrics>,
    title: SharedString,
    artist: SharedString,
    /// The sources asked, in the user's order, and what each has said.
    sources: Vec<(Source, Option<Candidates>)>,
    /// The copy that is open.
    open: Option<SharedString>,
    settings: Option<Task<()>>,
    tasks: Vec<Task<()>>,
    scroll: ScrollHandle,
    _changes: Subscription,
}

fn find(song: Song, player: Entity<PlayerLyrics>, cx: &mut App) {
    show(cx, |me, cx| {
        let mut view = FindLyrics {
            _changes: cx.observe(&player, |_, _, cx| cx.notify()),
            me,
            title: song.title.clone().into(),
            artist: song.artists.first().cloned().unwrap_or_default().into(),
            song,
            player,
            sources: Vec::new(),
            open: None,
            settings: None,
            tasks: Vec::new(),
            scroll: ScrollHandle::new(),
        };
        view.search(cx);
        view
    });
}

impl FindLyrics {
    /// Asks every source that is on, all at once; what each has is shown as it comes.
    fn search(&mut self, cx: &mut Context<Self>) {
        let Some(client) = client(cx).filter(|_| !self.title.trim().is_empty()) else {
            return;
        };
        self.open = None;
        self.sources.clear();
        self.tasks.clear();
        let song = Song {
            title: self.title.trim().into(),
            ..self.song.clone()
        };
        let artist = self.artist.trim().to_owned();
        let settings = api::lyrics::preferences(&client);
        self.settings = Some(cx.spawn(async move |view, cx| {
            let settings = settings.await;
            let _ = view.update(cx, |view, cx| {
                view.settings = None;
                match settings {
                    Ok(settings) => {
                        let sources: Vec<_> = settings.enabled_sources().collect();
                        view.tasks = sources
                            .iter()
                            .map(|&source| {
                                let song = lookup(source, &song, &artist);
                                view_answer(source, api::lyrics::search(&client, &song), cx)
                            })
                            .collect();
                        view.sources = sources.into_iter().map(|source| (source, None)).collect();
                    }
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Each copy once, by the source it is from, in the order of the sources whichever answered first.
    fn copies(&self) -> Vec<(SharedString, Source, &Candidate)> {
        let mut copies: Vec<(SharedString, Source, &Candidate)> = Vec::new();
        for (source, found) in &self.sources {
            for copy in found.iter().flat_map(|found| &found.candidates) {
                let id = copy.lyrics.id.as_deref().unwrap_or("null");
                let key = SharedString::from(format!("{}/{id}", source.id()));
                if !copies.iter().any(|(other, ..)| *other == key) {
                    copies.push((key, *source, copy));
                }
            }
        }
        copies
    }

    fn state(&self, is_empty: bool) -> SearchState {
        let waiting = self.sources.iter().any(|(_, found)| found.is_none());
        let failed = self
            .sources
            .iter()
            .filter(|(_, found)| found.as_ref().is_some_and(|found| found.failed));
        let failed: Vec<_> = failed.map(|(source, _)| source_name(source.id())).collect();
        let nothing = if self.sources.is_empty() {
            t!(lyrics_sources_off)
        } else {
            t!(find_lyrics_nothing)
        };
        SearchState {
            searching: self.settings.is_some() || waiting,
            nothing: is_empty.then(|| nothing.into()),
            unanswered: (!failed.is_empty())
                .then(|| t!(find_lyrics_no_answer, failed.join(", ")).into()),
        }
    }

    fn field(
        &self,
        id: &'static str,
        value: &SharedString,
        label: &'static str,
        set: fn(&mut Self, SharedString),
        cx: &Context<Self>,
    ) -> OutlinedTextField {
        let (typing, searching) = (cx.weak_entity(), cx.weak_entity());
        OutlinedTextField::new(id, value.clone(), label)
            .role(Role::BodyMedium)
            .fill_width()
            .on_change(move |text, _, cx| {
                let _ = typing.update(cx, |view, cx| {
                    set(view, text);
                    cx.notify();
                });
            })
            .on_submit(move |_, cx| {
                let _ = searching.update(cx, Self::search);
            })
    }
}

fn view_answer(
    source: Source,
    found: Request<Candidates>,
    cx: &mut Context<FindLyrics>,
) -> Task<()> {
    cx.spawn(async move |view, cx| {
        let found = found.await.unwrap_or(Candidates {
            candidates: Vec::new(),
            failed: true,
        });
        let _ = view.update(cx, |view, cx| {
            if let Some(row) = view.sources.iter_mut().find(|(asked, _)| *asked == source) {
                row.1 = Some(found);
            }
            cx.notify();
        });
    })
}

/// The first lines of a copy that say something.
fn preview(lyrics: &Lyrics) -> Vec<SharedString> {
    let lyrics = lyrics.by_line();
    let lines = lyrics.lines().iter().map(|line| {
        let words = decode_entities(&line.words);
        words.trim().to_owned()
    });
    lines
        .filter(|line| !line.is_empty() && line != "♫")
        .take(PREVIEW)
        .map(Into::into)
        .collect()
}

impl Menu for FindLyrics {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet
            .label(t!(find_other_lyrics))
            .height(f32::INFINITY)
            .scrolls(self.scroll.clone())
    }
}

impl Render for FindLyrics {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = self.me;
        let shown = self.player.read(cx).shown();
        let shown = shown.filter(|shown| shown.id == self.song.id);
        let picked = shown.is_some_and(|shown| shown.picked);
        let copies = self.copies();
        let state = self.state(copies.is_empty());
        let rows: Vec<_> = copies
            .into_iter()
            .map(|(key, source, copy)| {
                let in_use = shown.is_some_and(|shown| {
                    shown.provider.source() == Some(source) && shown.lyrics.id == copy.lyrics.id
                });
                let length = copy.duration_seconds.filter(|&seconds| seconds > 0);
                let length = length.map(|seconds| format_duration(seconds * 1_000));
                let about = [Some(copy.title.clone()), Some(copy.artist.clone()), length];
                let about = about
                    .into_iter()
                    .flatten()
                    .filter(|part| !part.trim().is_empty());
                let open = self.open.as_ref() == Some(&key);
                let (view, player) = (cx.weak_entity(), self.player.clone());
                let (song, lyrics, pressed) = (self.song.clone(), copy.lyrics.clone(), key.clone());
                LyricsCopy {
                    id: key,
                    source: source_name(source.id()).into(),
                    about: about.collect::<Vec<_>>().join(" · ").into(),
                    timing: timing(&copy.lyrics).into(),
                    by_word: copy.lyrics.timing() == Timing::Word,
                    in_use,
                    preview: open.then(|| preview(&copy.lyrics)),
                    toggle: Rc::new(move |_, cx| {
                        let _ = view.update(cx, |view, cx| {
                            let closes = view.open.as_ref() == Some(&pressed);
                            view.open = (!closes).then(|| pressed.clone());
                            cx.notify();
                        });
                    }),
                    choose: (!(in_use && picked)).then(|| {
                        Rc::new(move |_: &mut Window, cx: &mut App| {
                            player.update(cx, |player, cx| {
                                player.pick(song.clone(), source, lyrics.clone(), cx);
                            });
                            me.close(cx);
                        }) as _
                    }),
                }
            })
            .collect();
        let automatic = picked.then(|| {
            let (player, id) = (self.player.clone(), self.song.id.clone());
            AutomaticLyrics(Rc::new(move |_, cx| {
                player.update(cx, |player, cx| player.automatic(id.clone(), cx));
                me.close(cx);
            }))
        });
        let title = self.field(
            "find-lyrics-title",
            &self.title,
            t!(title),
            |view, text| view.title = text,
            cx,
        );
        let artist = self.field(
            "find-lyrics-artist",
            &self.artist,
            t!(artist),
            |view, text| view.artist = text,
            cx,
        );
        div()
            .id("find-lyrics")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .child(SheetTitle::new(t!(find_other_lyrics), move |_, cx| {
                me.close(cx)
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("find-lyrics-copies")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div()
                                    .w_full()
                                    .px(px(20.))
                                    .pt(px(8.))
                                    .pb(px(10.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child(title)
                                    .child(artist)
                                    .child(
                                        Button::new("find-lyrics-search", t!(search))
                                            .leading_icon(Icon::Search)
                                            .fill_width()
                                            .disabled(self.title.trim().is_empty())
                                            .on_click(
                                                cx.listener(|view, _, _, cx| view.search(cx)),
                                            ),
                                    ),
                            )
                            .children(automatic)
                            .children(rows)
                            .child(state),
                    )
                    .child(Scrollbar::vertical("find-lyrics-bar", self.scroll.clone())),
            )
    }
}

/// The sources lyrics are looked for in, from the first asked to the last.
struct Sources {
    me: Me,
    settings: Preferences,
    /// Spotify is asked only with an account.
    spotify: bool,
    task: Option<Task<()>>,
}

pub(super) fn sources(cx: &mut App) {
    let Some(client) = client(cx) else { return };
    show(cx, |me, cx| {
        let settings = api::lyrics::preferences(&client);
        let accounts = api::settings::signed_in(&client);
        let task = cx.spawn(async move |view: WeakEntity<Sources>, cx| {
            let (settings, accounts) = (settings.await, accounts.await);
            let _ = view.update(cx, |view, cx| {
                match settings {
                    Ok(settings) => view.settings = settings,
                    Err(error) => session::fail(error, cx),
                }
                view.spotify = accounts.is_ok_and(|answer| answer.accounts.spotify);
                cx.notify();
            });
        });
        Sources {
            me,
            settings: Preferences::default(),
            spotify: false,
            task: Some(task),
        }
    });
}

impl Sources {
    fn save(&mut self, cx: &mut Context<Self>) {
        let sources = self.settings.sources.clone();
        self.write(
            |client| {
                let sources = sources.iter();
                let sources = sources.map(|source| (source.id.as_str(), source.enabled));
                api::settings::set_lyrics_sources(client, sources)
            },
            cx,
        );
    }

    fn write(&mut self, write: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        cx.notify();
        let Some(client) = client(cx) else { return };
        let written = write(&client);
        self.task = Some(cx.spawn(async move |_, cx| {
            if let Err(error) = written.await {
                cx.update(|cx| session::fail(error, cx));
            }
        }));
    }
}

impl Menu for Sources {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet.label(t!(lyrics_sources))
    }
}

impl Render for Sources {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = self.me;
        let rows = self.settings.sources.iter().map(|source| {
            let needs_login = source.id == "spotify" && !self.spotify;
            let by_word = Source::named(&source.id).is_some_and(Source::has_word_times);
            let about = if needs_login {
                t!(log_in_to_spotify_first)
            } else if by_word {
                t!(rich_synced)
            } else {
                t!(line_synced)
            };
            SourceRow {
                id: source.id.clone().into(),
                title: source_name(&source.id).into(),
                subtitle: about.into(),
                on: source.enabled && !needs_login,
                enabled: !needs_login,
            }
        });
        let (toggling, sorting, preferring) =
            (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        div()
            .id("lyrics-sources")
            .test_support()
            .w_full()
            .child(SheetTitle::new(t!(lyrics_sources), move |_, cx| {
                me.close(cx)
            }))
            .child(SourceList::new(
                rows.collect(),
                move |index, on, _, cx| {
                    let _ = toggling.update(cx, |view, cx| {
                        view.settings.sources[index].enabled = on;
                        view.save(cx);
                    });
                },
                move |from, to, _, cx| {
                    let _ = sorting.update(cx, |view, cx| {
                        let source = view.settings.sources.remove(from);
                        let to = to.min(view.settings.sources.len());
                        view.settings.sources.insert(to, source);
                        view.save(cx);
                    });
                },
            ))
            .child(
                div()
                    .w_full()
                    .px(px(20.))
                    .py(px(8.))
                    .child(Divider::horizontal()),
            )
            .child(SheetSwitch::new(
                "prefer-word-synced",
                t!(prefer_word_by_word),
                t!(prefer_word_by_word_description),
                self.settings.prefer_word_synced,
                move |on, _, cx| {
                    let _ = preferring.update(cx, |view, cx| {
                        view.settings.prefer_word_synced = on;
                        view.write(
                            |client| {
                                let key = "prefer_word_synced_lyrics";
                                api::settings::set(client, key, &on.into())
                            },
                            cx,
                        );
                    });
                },
            ))
            .child(div().h(px(8.)))
    }
}

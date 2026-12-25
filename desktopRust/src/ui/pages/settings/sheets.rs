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

//! The sheets of Settings: lyrics sources in the order they are asked (LyricsSourcesSheet.kt), what is blocked
//! (BlockedContentSheets.kt) and the libraries the app is built with.

use super::{lyrics::source_name, page::SettingsPage, store::Store};
use crate::{
    api,
    artwork::Picture,
    components::{
        chip::Chip,
        divider::Divider,
        icon_button::IconButton,
        libraries::{LibraryRow, libraries},
        setting::words,
        sheet as layer,
        sheet_lists::{BlockedRow, SheetSwitch, SheetTitle, Source, SourceList, empty_list},
        top_bar::TopBar,
    },
    icons::Icon,
    models::settings::{LyricsSource, keys},
    t,
    theme::Theme,
    ui::session,
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
pub enum Sheet {
    Sources,
    Blocked,
    Libraries,
}

/// What the sheets keep between two frames.
pub struct Sheets {
    /// The order just made, shown until the server has it too: a dropped row would jump back meanwhile.
    order: Option<(i64, Vec<LyricsSource>)>,
    songs: bool,
    rows: ListState,
    expanded: Option<usize>,
}

impl Default for Sheets {
    fn default() -> Self {
        Self {
            order: None,
            songs: false,
            rows: ListState::new(libraries().len() + 1, ListAlignment::Top, px(200.)),
            expanded: None,
        }
    }
}

impl Sheets {
    /// Opens each sheet the way it always opens.
    pub fn start(&mut self) {
        self.songs = false;
        self.expanded = None;
        self.rows.scroll_to(ListOffset::default());
    }
}

fn moved(sources: &[LyricsSource], from: usize, to: usize) -> Vec<LyricsSource> {
    let mut sources = sources.to_vec();
    let source = sources.remove(from);
    sources.insert(to.min(sources.len()), source);
    sources
}

fn save(sources: Vec<LyricsSource>, page: &mut SettingsPage, cx: &mut Context<SettingsPage>) {
    let saved = sources.clone();
    let revision = page.frame.settings.revision;
    page.sheets.order = Some((revision, sources));
    page.frame.store.update(cx, |store, cx| {
        store.write(
            move |client| {
                let sources = saved.iter().map(|it| (it.id.as_str(), it.enabled));
                api::settings::set_lyrics_sources(client, sources)
            },
            cx,
        )
    });
    cx.notify();
}

pub fn show(
    page: &SettingsPage,
    sheet: Sheet,
    open: bool,
    window: &Window,
    cx: &mut Context<SettingsPage>,
) -> AnyElement {
    let weak = cx.weak_entity();
    let close = move |_: &mut Window, cx: &mut App| {
        let _ = weak.update(cx, SettingsPage::close);
    };
    match sheet {
        Sheet::Sources => sources(page, open, close, cx),
        Sheet::Blocked => blocked(page, open, close, cx),
        Sheet::Libraries => library_list(page, open, close, window, cx),
    }
}

fn sources(
    page: &SettingsPage,
    open: bool,
    close: impl Fn(&mut Window, &mut App) + Clone + 'static,
    cx: &mut Context<SettingsPage>,
) -> AnyElement {
    let settings = &page.frame.settings;
    let spotify = settings.accounts.spotify;
    let shown: Rc<Vec<LyricsSource>> = Rc::new(match &page.sheets.order {
        Some((revision, order)) if *revision == settings.revision => order.clone(),
        _ => settings.lyrics_sources.clone(),
    });
    let word_first = settings.on(keys::PREFER_WORD_SYNCED);
    let (store, weak) = (page.frame.store.clone(), cx.weak_entity());
    let leave = close.clone();
    layer::Sheet::new("lyrics-sources-sheet")
        .label(t!(lyrics_sources))
        .open(open)
        .on_dismiss(close)
        .child(move || {
            let rows = shown
                .iter()
                .map(|it| {
                    let needs_login = it.id == "spotify" && !spotify;
                    Source {
                        id: it.id.clone().into(),
                        title: source_name(&it.id).into(),
                        subtitle: if needs_login {
                            t!(log_in_to_spotify_first)
                        } else if it.word_times {
                            t!(rich_synced)
                        } else {
                            t!(line_synced)
                        }
                        .into(),
                        on: it.enabled && !needs_login,
                        enabled: !needs_login,
                    }
                })
                .collect();
            let (toggled, sorted) = (shown.clone(), shown.clone());
            let (toggling, sorting) = (weak.clone(), weak.clone());
            let store: Entity<Store> = store.clone();
            div()
                .w_full()
                .child(SheetTitle::new(t!(lyrics_sources), leave.clone()))
                .child(SourceList::new(
                    rows,
                    move |index, on, _, cx| {
                        let mut sources = toggled.to_vec();
                        sources[index].enabled = on;
                        let _ = toggling.update(cx, |page, cx| save(sources, page, cx));
                    },
                    move |from, to, _, cx| {
                        let sources = moved(&sorted, from, to);
                        let _ = sorting.update(cx, |page, cx| save(sources, page, cx));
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
                    keys::PREFER_WORD_SYNCED.0,
                    t!(prefer_word_by_word),
                    t!(prefer_word_by_word_description),
                    word_first,
                    move |on, _, cx| {
                        store.update(cx, |store, cx| {
                            store.switch(keys::PREFER_WORD_SYNCED, on, cx)
                        })
                    },
                ))
                .child(div().h(px(8.)))
        })
        .into_any_element()
}

fn blocked(
    page: &SettingsPage,
    open: bool,
    close: impl Fn(&mut Window, &mut App) + Clone + 'static,
    cx: &mut Context<SettingsPage>,
) -> AnyElement {
    let settings = page.frame.settings.clone();
    let songs = page.sheets.songs;
    let (store, weak, art) = (
        page.frame.store.clone(),
        cx.weak_entity(),
        session::artwork(cx),
    );
    let rtl = LayoutDirection::global(cx).is_rtl();
    let leave = close.clone();
    layer::Sheet::new("blocked-sheet")
        .label(t!(blocked_songs_and_artists))
        .open(open)
        .on_dismiss(close)
        .child(move || {
            let tab = |id: &'static str, name: &'static str, to: bool| {
                let weak = weak.clone();
                Chip::new(id, name)
                    .selected(songs == to)
                    .on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |page, cx| {
                            page.sheets.songs = to;
                            cx.notify();
                        });
                    })
            };
            let picture = |url: &Option<String>| {
                url.as_ref()
                    .filter(|url| !url.is_empty())
                    .map(|url| Picture::Remote(art.clone(), url.clone().into()))
            };
            let rows: Vec<BlockedRow> = if songs {
                settings
                    .blocked_songs
                    .iter()
                    .map(|song| {
                        let (store, id) = (store.clone(), song.id.clone());
                        BlockedRow {
                            id: format!("song-{}", song.id).into(),
                            title: song.title.clone().into(),
                            subtitle: song.artists.clone().into(),
                            artist: false,
                            picture: picture(&song.thumbnail),
                            unblock: Rc::new(move |_, cx| {
                                let id = id.clone();
                                store.update(cx, |store, cx| {
                                    store.write(
                                        move |client| api::settings::unblock_song(client, &id),
                                        cx,
                                    )
                                })
                            }),
                        }
                    })
                    .collect()
            } else {
                settings
                    .blocked_artists
                    .iter()
                    .map(|artist| {
                        let (store, blocked) = (store.clone(), artist.clone());
                        let id = artist.id.as_ref().unwrap_or(&artist.name);
                        BlockedRow {
                            id: format!("artist-{id}").into(),
                            title: artist.name.clone().into(),
                            subtitle: SharedString::default(),
                            artist: true,
                            picture: picture(&artist.thumbnail),
                            unblock: Rc::new(move |_, cx| {
                                let blocked = blocked.clone();
                                store.update(cx, |store, cx| {
                                    store.write(
                                        move |client| {
                                            api::settings::unblock_artist(client, &blocked)
                                        },
                                        cx,
                                    )
                                })
                            }),
                        }
                    })
                    .collect()
            };
            div()
                .w_full()
                .child(SheetTitle::new(
                    t!(blocked_songs_and_artists),
                    leave.clone(),
                ))
                .child(
                    div()
                        .px(px(20.))
                        .pb(px(8.))
                        .flex()
                        .gap(px(8.))
                        .when(rtl, |el| el.flex_row_reverse())
                        .child(tab("blocked-artists", t!(artists), false))
                        .child(tab("blocked-songs", t!(songs), true)),
                )
                .child(if rows.is_empty() {
                    EmptyBlocked.into_any_element()
                } else {
                    div().w_full().children(rows).into_any_element()
                })
                .child(div().h(px(8.)))
        })
        .into_any_element()
}

#[derive(IntoElement)]
struct EmptyBlocked;
impl RenderOnce for EmptyBlocked {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        empty_list(t!(blocked_empty), cx)
    }
}

/// Full height, and a page of its own but for the way it comes up.
fn library_list(
    page: &SettingsPage,
    open: bool,
    close: impl Fn(&mut Window, &mut App) + Clone + 'static,
    _: &Window,
    cx: &mut Context<SettingsPage>,
) -> AnyElement {
    let scheme = Theme::current(cx).scheme;
    let (rows, expanded, weak) = (
        page.sheets.rows.clone(),
        page.sheets.expanded,
        cx.weak_entity(),
    );
    let leave = close.clone();
    let ink = scheme.on_surface;
    let row = move |index: usize| -> AnyElement {
        let Some(index) = index.checked_sub(1) else {
            let leave = leave.clone();
            return TopBar::new("libraries-bar", t!(third_party_libraries))
                .of_sheet()
                .navigation(
                    div().px(px(5.)).child(
                        IconButton::new("libraries-back", Icon::ArrowBackIosNew, words::BACK)
                            .size(32.)
                            .fill()
                            .color(ink)
                            .on_click(move |_, window, cx| leave(window, cx)),
                    ),
                )
                .into_any_element();
        };
        let weak = weak.clone();
        LibraryRow::new(
            &libraries()[index],
            expanded == Some(index),
            move |_, cx| {
                let _ = weak.update(cx, |page, cx| {
                    let expanded = &mut page.sheets.expanded;
                    *expanded = (*expanded != Some(index)).then_some(index);
                    cx.notify();
                });
            },
            |url, _, cx| super::open_link(url, cx),
        )
        .into_any_element()
    };
    let row = Rc::new(row);
    layer::Sheet::new("libraries-sheet")
        .label(t!(third_party_libraries))
        .open(open)
        .on_dismiss(close)
        .page()
        .color(scheme.surface)
        .rows(rows.clone())
        .child(move || {
            let row = row.clone();
            list(rows.clone(), move |index, _, _| row(index)).size_full()
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::moved;
    use crate::models::settings::LyricsSource;

    #[test]
    fn a_source_moves_to_where_it_is_dropped() {
        let sources: Vec<_> = ["a", "b", "c"]
            .map(|id| LyricsSource {
                id: id.into(),
                ..LyricsSource::default()
            })
            .to_vec();
        let ids = |from, to| -> String {
            moved(&sources, from, to)
                .iter()
                .map(|it| it.id.as_str())
                .collect()
        };
        assert_eq!(ids(0, 1), "bac");
        assert_eq!(ids(2, 0), "cab");
        assert_eq!(ids(0, 9), "bca", "past the last is last");
    }
}

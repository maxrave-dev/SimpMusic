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

use super::{NowPlaying, apple::queue as apple, close_panel};
use crate::{
    artwork::{Artwork, Picture},
    components::{
        media_row::{MediaRow, RowKind},
        now_playing::{PageTopBar, QueueHeading, QueueSection},
        reorder::{Reorder, ReorderList},
        sheet::Sheet,
        states::{EndOfPage, LoadingIndicator},
    },
    i18n,
    models::track::Track,
    t,
    theme::motion::Motion,
    ui::{
        menus::{Act, SongMenu},
        session,
        song_row::{RowOptions, song_row},
        songs,
    },
};
use gpui_kit::{prelude::*, *};
use std::{collections::HashMap, rc::Rc, time::Instant};

const ROW: f32 = 60.;
const DOWNLOADED: i32 = 3; // DownloadState.STATE_DOWNLOADED
/// Under the songs: more of them on their way, and the end of the page.
const EXTRA: usize = 2;

/// Names for the rows that hold while a radio drops what it has played off the front: the song, and which of its
/// places in the queue this is.
fn row_keys(tracks: &[Track]) -> Vec<SharedString> {
    let mut seen: HashMap<&str, usize> = HashMap::with_capacity(tracks.len());
    tracks
        .iter()
        .map(|track| {
            let times = seen.entry(&track.video_id).or_default();
            let key = format!("{}#{times}", track.video_id).into();
            *times += 1;
            key
        })
        .collect()
}

/// Where the row at `top` has gone, so that the list can stay on it.
fn anchor(before: &[SharedString], after: &[SharedString], top: usize) -> Option<usize> {
    let key = before.get(top)?;
    after.iter().position(|other| other == key)
}

/// Whether the last row on screen is one of the last three, which is when more songs are asked for.
fn near_end(top: ListOffset, viewport: Pixels, total: usize) -> bool {
    let seen = f32::from(top.offset_in_item + viewport) / ROW;
    let last = (top.item_ix + (seen.ceil() as usize).saturating_sub(1)).min(total - 1);
    last + 3 >= total
}

/// The queue over the app, or over the panel it was opened from.
pub(crate) struct QueueSheet {
    open: bool,
    rows: Entity<Rows>,
}

impl QueueSheet {
    pub(super) fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        let sheet = cx.weak_entity();
        let close: Rc<dyn Fn(&mut App)> = Rc::new(move |cx| {
            let _ = sheet.update(cx, Self::close);
        });
        Self {
            open: false,
            rows: cx.new(|cx| Rows::new(now, close, cx)),
        }
    }

    pub(super) fn show(&mut self, from_panel: bool, cx: &mut Context<Self>) {
        self.open = true;
        self.rows.update(cx, |rows, cx| rows.opened(from_panel, cx));
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.rows.update(cx, |rows, _| rows.open = false);
        cx.notify();
    }
}

impl Render for QueueSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (rows, sheet) = (self.rows.clone(), cx.weak_entity());
        Sheet::new("queue-sheet")
            .page()
            .rows(self.rows.read(cx).list.clone())
            .label(t!(queue))
            .open(self.open)
            .on_dismiss(move |_, cx| {
                let _ = sheet.update(cx, Self::close);
            })
            .child(move || rows.clone())
    }
}

pub(super) struct Rows {
    now: Entity<NowPlaying>,
    close: Rc<dyn Fn(&mut App)>,
    open: bool,
    from_panel: bool,
    upcoming: bool,
    first: usize,
    list: ListState,
    reorder: Reorder,
    tracks: Rc<[Track]>,
    keys: Rc<[SharedString]>,
    loading: bool,
    near_end: bool,
    width: Pixels,
    /// On its way back to its first row, how far from it when the song changed.
    gliding: Option<(f32, Instant)>,
    _changes: [Subscription; 2],
}

impl Rows {
    pub(super) fn new(
        now: Entity<NowPlaying>,
        close: Rc<dyn Fn(&mut App)>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |this, _, cx| {
                    if this.open {
                        this.sync(cx);
                        cx.notify();
                    }
                }),
                cx.observe(&songs::store(cx), |this, _, cx| {
                    if this.open {
                        cx.notify();
                    }
                }),
            ],
            now,
            close,
            open: false,
            from_panel: false,
            upcoming: false,
            first: 0,
            list: ListState::new(EXTRA, ListAlignment::Top, px(200.)),
            reorder: Reorder::default(),
            tracks: Rc::default(),
            keys: Rc::default(),
            loading: false,
            near_end: false,
            width: px(0.),
            gliding: None,
        }
    }

    /// Only the songs still to come, for a page that has a header of its own (AppleMusicQueueView.kt).
    pub(super) fn upcoming(mut self) -> Self {
        self.upcoming = true;
        self
    }

    /// What the list holds over the songs and under them: room for its fading edges where only the songs to come are.
    fn around(&self) -> (usize, usize) {
        if self.upcoming { (1, 1) } else { (0, EXTRA) }
    }

    pub(super) fn opened(&mut self, from_panel: bool, cx: &mut Context<Self>) {
        self.open = true;
        self.from_panel = from_panel;
        self.reorder.cancel();
        self.sync(cx);
        self.gliding = None;
        let now = self.now.read(cx);
        self.list.scroll_to(ListOffset {
            item_ix: if self.upcoming { 0 } else { now.index() },
            offset_in_item: px(0.),
        });
        // Nothing is on screen yet, which counts as being at the end.
        self.near_end = true;
        now.load_more(cx);
        cx.notify();
    }

    pub(super) fn closed(&mut self) {
        self.open = false;
    }

    /// Takes over the queue as it is now, with the list still on the row it was on.
    fn sync(&mut self, cx: &App) {
        let now = self.now.read(cx);
        let first = if self.upcoming {
            (now.index() + 1).min(now.tracks.len())
        } else {
            0
        };
        let old_first = std::mem::replace(&mut self.first, first);
        let keys = if Rc::ptr_eq(&self.tracks, &now.tracks) {
            self.keys.clone()
        } else {
            self.tracks = now.tracks.clone();
            Rc::<[SharedString]>::from(row_keys(&self.tracks))
        };
        let count = keys.len().saturating_sub(first);
        let (over, under) = self.around();
        let items = over + count + under;
        if first != old_first || self.keys[..] != keys[..] {
            let grown =
                first == old_first && keys.len() > self.keys.len() && keys.starts_with(&self.keys);
            if grown {
                let end = self.keys.len().saturating_sub(first);
                self.list.splice(over + end..over + end, count - end);
                self.measure();
            } else {
                // The list stays on the row it was on, wherever that has gone.
                let top = self.list.logical_scroll_top();
                let place = top
                    .item_ix
                    .checked_sub(over)
                    .and_then(|row| anchor(&self.keys, &keys, old_first + row))
                    .and_then(|index| index.checked_sub(first))
                    .map_or(top.item_ix, |row| over + row);
                self.reorder.cancel();
                self.list.reset_with_uniform_height(items, px(ROW));
                self.list.scroll_to(ListOffset {
                    item_ix: place.min(over + count),
                    offset_in_item: top.offset_in_item,
                });
            }
        }
        // The song that played has left the top of what is to come, and the next one belongs there.
        if self.upcoming && first != old_first {
            let top = self.list.logical_scroll_top();
            let room = if top.item_ix == 0 {
                0.
            } else {
                apple::TOP_FADE
            };
            let away =
                room + top.item_ix.saturating_sub(1) as f32 * ROW + f32::from(top.offset_in_item);
            self.gliding = (away > 0.).then(|| (away, cx.background_executor().now()));
        }
        self.keys = keys;
        if now.queue.is_loading_more != self.loading {
            self.loading = now.queue.is_loading_more;
            self.list.remeasure_items(over + count..items);
        }
    }

    /// Rows not seen yet count as a row high, for the scrollbar and for a wheel turned further than what is drawn.
    fn measure(&self) {
        let _ = self.list.clone().with_uniform_item_height(px(ROW));
    }

    /// Moves a row on the listener's own hand: the list has nothing to catch up with.
    fn moved(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        self.now.update(cx, |now, cx| now.move_row(from, to, cx));
        self.tracks = self.now.read(cx).tracks.clone();
        self.keys = row_keys(&self.tracks).into();
        cx.notify();
    }

    fn ask_for_more(&mut self, cx: &App) {
        let viewport = self.list.viewport_bounds().size.height;
        if viewport <= px(0.) {
            return;
        }
        // Only the rows count: the room at the ends of the songs to come is not one.
        let under = if self.upcoming { 0 } else { EXTRA };
        let total = self.tracks.len().saturating_sub(self.first) + under;
        if total == 0 {
            return;
        }
        let near = near_end(self.list.logical_scroll_top(), viewport, total);
        if near && !self.near_end {
            self.now.read(cx).load_more(cx);
        }
        self.near_end = near;
    }

    /// Takes the list on towards its first row (animateScrollToItem).
    fn glide(&mut self, window: &Window, cx: &App) {
        let Some((from, since)) = self.gliding else {
            return;
        };
        let now = cx.background_executor().now();
        let left = from * (1. - Motion::Default.sample(now.saturating_duration_since(since)));
        let (item_ix, into) = if left < apple::TOP_FADE {
            (0, left)
        } else {
            let rows = (left - apple::TOP_FADE) / ROW;
            (1 + rows as usize, rows.fract() * ROW)
        };
        self.list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: px(into),
        });
        if left < 0.5 || cx.reduce_motion() {
            self.list.scroll_to(ListOffset::default());
            self.gliding = None;
        } else {
            window.request_animation_frame();
        }
    }

    /// Leaving for a page from a row's own menu.
    fn leave(&self) -> Act {
        let (close, from_panel) = (self.close.clone(), self.from_panel);
        Rc::new(move |_, cx| {
            close(cx);
            if from_panel {
                close_panel(cx);
            }
        })
    }

    /// The song playing, over the queue it comes from. Nothing happens on it.
    fn playing(&self, cx: &App) -> MediaRow {
        let player = &self.now.read(cx).player;
        let picture = player.artwork_url.clone().map_or(Picture::None, |url| {
            Picture::Remote(session::artwork(cx), url.into())
        });
        let id = player.video_id.as_deref().unwrap_or_default();
        let stored = songs::stored(id, cx).unwrap_or_default();
        MediaRow::new("queue-playing", RowKind::Song, player.title.clone())
            .subtitle(player.artists.join(", "))
            .artwork(picture)
            .downloaded(stored.download_state == DOWNLOADED)
            .explicit(player.is_explicit)
            .live(player.is_live || stored.is_live)
    }

    fn rows(&self, cx: &mut Context<Self>) -> ReorderList {
        let (tracks, keys, loading) = (self.tracks.clone(), self.keys.clone(), self.loading);
        let (now, leave, this) = (self.now.clone(), self.leave(), cx.weak_entity());
        let first = self.first;
        let songs = tracks.len().saturating_sub(first);
        // In the tab a song cannot be swiped into the queue it is in already (AppleMusicQueueView.kt).
        let still = self.upcoming;
        // The one playing is not among the songs to come, and a song that comes again is not marked there.
        let playing = (!self.upcoming)
            .then(|| self.now.read(cx).player.video_id.clone())
            .flatten();
        let rows = ReorderList::new(
            "queue-rows",
            self.list.clone(),
            self.reorder.clone(),
            songs,
            move |row, window, cx| {
                let index = first + row;
                if let Some((track, key)) = tracks.get(index).zip(keys.get(index)) {
                    let now = now.clone();
                    let id = track.video_id.clone();
                    let options = RowOptions {
                        menu: SongMenu {
                            queue_position: Some(index),
                            on_leave: Some(leave.clone()),
                            ..SongMenu::default()
                        },
                        play: Some(Rc::new(move |_, cx| {
                            let now = now.read(cx);
                            if now
                                .tracks
                                .get(index)
                                .is_some_and(|track| track.video_id == id)
                            {
                                now.play_row(index, cx);
                            }
                        })),
                        still,
                        ..RowOptions::default()
                    };
                    let row = song_row(key.clone(), track, options, window, cx);
                    // Marked here even while it is paused.
                    let playing = playing.as_ref() == Some(&track.video_id);
                    return row.playing(playing).into_any_element();
                }
                if row == songs {
                    return if loading {
                        LoadingRow.into_any_element()
                    } else {
                        Empty.into_any_element()
                    };
                }
                EndOfPage::with_credit(i18n::year(), env!("SIMPMUSIC_VERSION")).into_any_element()
            },
        )
        .on_move(move |from, to, _, cx| {
            let _ = this.update(cx, |this, cx| {
                if this.first == first {
                    this.moved(first + from, first + to, cx);
                }
            });
        });
        if self.upcoming {
            rows.room(apple::TOP_FADE, apple::FOOT_FADE)
        } else {
            rows
        }
    }
}

#[derive(IntoElement)]
struct LoadingRow;
impl RenderOnce for LoadingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .h(px(80.))
            .flex()
            .items_center()
            .justify_center()
            .child(LoadingIndicator::new("queue-loading"))
    }
}

impl Render for Rows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        // A list forgets every height when it is laid out at another width.
        let width = self.list.viewport_bounds().size.width;
        if std::mem::replace(&mut self.width, width) != width {
            self.measure();
        }
        self.ask_for_more(cx);
        if self.upcoming {
            self.glide(window, cx);
            return self.rows(cx).into_any_element();
        }
        let state = self.now.read(cx);
        let (name, endless) = (state.queue.name.clone(), state.queue.is_endless);
        let (close, now) = (self.close.clone(), self.now.clone());
        let bar = PageTopBar::new("queue-bar", name.unwrap_or_default(), 32., move |_, cx| {
            close(cx);
        });
        let heading = QueueHeading::new(endless, move |on, _, cx| {
            now.update(cx, |now, cx| now.set_endless(on, cx));
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(bar)
            .child(
                div()
                    .mt(px(20.))
                    .child(QueueSection::new(t!(now_playing)))
                    .child(div().p(px(20.)).child(self.playing(cx))),
            )
            .child(heading)
            .child(div().mt(px(10.)).flex_1().min_h_0().child(self.rows(cx)))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::pager::tests::track;
    use super::{ROW, Track, anchor, near_end, row_keys};
    use gpui_kit::{ListOffset, px};

    fn queue(ids: &str) -> Vec<Track> {
        ids.split(' ').map(track).collect()
    }

    #[::core::prelude::v1::test]
    fn rows_keep_their_names_when_the_front_is_trimmed() {
        let before = row_keys(&queue("a b c d e f"));
        let after = row_keys(&queue("c d e f g"));
        assert_eq!(before[2..], after[..4]);
        assert_eq!(anchor(&before, &after, 4), Some(2));
        assert_eq!(anchor(&before, &after, 1), None, "it was dropped");
    }

    #[::core::prelude::v1::test]
    fn a_song_that_comes_twice_has_two_names() {
        let keys = row_keys(&queue("a b a a"));
        assert_eq!(keys, ["a#0", "b#0", "a#1", "a#2"]);
    }

    #[::core::prelude::v1::test]
    fn more_songs_are_asked_for_at_the_third_row_from_the_end() {
        let at = |row: usize, into: f32| ListOffset {
            item_ix: row,
            offset_in_item: px(into),
        };
        // Ten rows high: rows 0 to 9, and a part of row 10 once it moves.
        let viewport = px(10. * ROW);
        assert!(!near_end(at(0, 0.), viewport, 13));
        assert!(near_end(at(0, 1.), viewport, 13));
        assert!(near_end(at(0, 0.), viewport, 12));
        assert!(near_end(at(0, 0.), viewport, 4), "it fits whole");
    }
}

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

use super::{NowPlaying, apple::queue as apple, close_panel, state::Tick};
use crate::{
    api::{Client, player},
    artwork::{Artwork, Picture},
    components::{
        crossfade::crossfade,
        icon_button::{IconButton, IconButtonKind},
        media_row::{MediaRow, RowKind, Selection},
        now_playing::QueueHeading,
        progress::Sound,
        queue::{Pill, QueueControl, QueueControls, QueueEditActions, QueueFoot, Rise, UndoBar},
        reorder::{OVERDRAW, Placed, Reorder, ReorderList},
        sheet::Sheet,
        states::{EndOfPage, LoadingIndicator},
        text::Text,
    },
    i18n,
    icons::Icon,
    models::{
        player::Repeat,
        track::{QueueSource, Track},
    },
    t,
    theme::{Theme, motion::Motion, typography::Role},
    ui::{
        menus::{self, Act, SongMenu},
        session,
        song_row::{RowOptions, song_row},
        songs,
    },
};
use gpui_kit::{prelude::*, *};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Instant,
};

const ROW: f32 = 60.;
const DIVIDER: f32 = 46.;
const DIVIDER_NAME: &str = "recommended";
/// The round button beside the song playing.
const PLAY: f32 = 40.;
const DOWNLOADED: i32 = 3; // DownloadState.STATE_DOWNLOADED
/// Half of a lower window has no room for a song under what the queue is set with.
const LOW_WINDOW: f32 = 640.;
/// The bars know this much of a song at once: a mix of three hours would be an answer of megabytes.
const LISTENED_MS: i64 = 600_000;
/// Under the songs: more of them on their way, and the end of the page.
const EXTRA: usize = 2;

/// Real rows keep their names through repeated songs, edits and playback.
fn row_keys(tracks: &[Track]) -> Vec<SharedString> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    tracks
        .iter()
        .map(|track| {
            if track.row_id != 0 {
                return track.row_id.to_string().into();
            }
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

/// A drop names the moving row and its predecessor once it lands, not a position in a changing list.
fn drop_ids(ids: &[i64], playing: i64, from: usize, to: usize) -> Option<(i64, i64)> {
    if from == to {
        return None;
    }
    let after = if to > from {
        *ids.get(to)?
    } else {
        to.checked_sub(1).map_or(playing, |at| ids[at])
    };
    Some((*ids.get(from)?, after))
}

fn rebase_drag(before: &[i64], after: &[i64], from: usize, to: usize) -> Option<(usize, usize)> {
    let id = *before.get(from)?;
    let from_now = after.iter().position(|&row| id != 0 && row == id)?;
    let to_now = if from == to {
        from_now
    } else {
        drop_ids(before, 0, from, to)
            .and_then(|(_, anchor)| after.iter().position(|&row| anchor != 0 && row == anchor))
            .map_or(0, |at| at + usize::from(at < from_now))
    };
    Some((from_now, to_now))
}

fn track_slot(item: usize, divider: Option<usize>) -> Option<usize> {
    (divider != Some(item)).then(|| item - usize::from(divider.is_some_and(|line| item > line)))
}

fn list_slot(row: usize, divider: Option<usize>) -> usize {
    row + usize::from(divider.is_some_and(|line| row >= line))
}

/// What the rows and the line between them are told apart by, in the order of the list.
fn names(keys: &[SharedString], divider: Option<usize>) -> Rc<[SharedString]> {
    let mut names = keys.to_vec();
    if let Some(line) = divider {
        names.insert(line, DIVIDER_NAME.into());
    }
    names.into()
}

/// Where each of them stands under the top edge of a list that is scrolled to `top`, with `room` over the first.
fn placed(names: &[SharedString], room: Option<f32>, top: ListOffset) -> Vec<Placed> {
    let height = |name: &SharedString| if name == DIVIDER_NAME { DIVIDER } else { ROW };
    let over = usize::from(room.is_some());
    let mut y = -f32::from(top.offset_in_item);
    if top.item_ix >= over {
        let above = names.iter().take(top.item_ix - over);
        y -= room.unwrap_or_default() + above.map(height).sum::<f32>();
    }
    y += room.unwrap_or_default();
    names
        .iter()
        .map(|name| {
            let row = (name.clone(), y, height(name));
            y += row.2;
            row
        })
        .collect()
}

/// A piece of a song: its id, and where the piece starts and how long it is, in milliseconds.
type Piece = (String, i64, i64);

/// How loud the song playing is, as far as the server has measured it, for the bars beside it to follow.
struct Loudness {
    piece: Piece,
    levels: Rc<[u8]>,
}

/// The song above the list, told apart from the next by its name alone.
#[derive(Clone)]
struct Pinned {
    name: SharedString,
    title: SharedString,
    artists: SharedString,
    picture: Picture,
    downloaded: bool,
    explicit: bool,
    live: bool,
    queued: bool,
    sound: Sound,
}
impl PartialEq for Pinned {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
impl Pinned {
    fn row(self) -> MediaRow {
        let id = ElementId::Name(format!("queue-playing-{}", self.name).into());
        MediaRow::new(id, RowKind::Song, self.title)
            .subtitle(self.artists)
            .artwork(self.picture)
            .downloaded(self.downloaded)
            .explicit(self.explicit)
            .live(self.live)
            .queued(self.queued)
            .sounding(self.sound)
            // Its button stands still beside the songs that pass.
            .trailing(div().size(px(PLAY)).flex_shrink_0())
    }
}

fn queue_action(command: fn(&Client)) -> Act {
    Rc::new(move |_, cx| {
        if let Some(client) = session::client(cx) {
            command(&client);
        }
    })
}

pub(super) fn toggle_endless(now: Entity<NowPlaying>) -> Act {
    Rc::new(move |_, cx| now.update(cx, |now, cx| now.toggle_endless(cx)))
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
        self.rows.update(cx, |rows, _| rows.closed());
        cx.notify();
    }
}

impl Render for QueueSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (rows, sheet) = (self.rows.clone(), cx.weak_entity());
        let shown = self.rows.read(cx);
        Sheet::new("queue-sheet")
            .rows(shown.list.clone())
            .expand(shown.expand.clone())
            .label(t!(queue))
            .open(self.open)
            .on_dismiss(move |_, cx| {
                let _ = sheet.update(cx, Self::close);
            })
            .child(move || rows.clone())
            .map(|sheet| {
                if window.viewport_size().height < px(LOW_WINDOW) {
                    sheet.height(f32::INFINITY)
                } else {
                    sheet.half_open()
                }
            })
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
    /// Set to open the sheet the rest of the way.
    expand: Rc<Cell<bool>>,
    reorder: Reorder,
    tracks: Rc<[Track]>,
    keys: Rc<[SharedString]>,
    ids: Rc<[i64]>,
    names: Rc<[SharedString]>,
    divider: Option<usize>,
    editing: bool,
    selected: HashSet<i64>,
    /// Asking whether the running sleep timer is to stop.
    stopping_sleep: bool,
    loading: bool,
    near_end: bool,
    width: Pixels,
    /// On its way back to its first row, how far from it when the song changed.
    gliding: Option<(f32, Instant)>,
    /// How many the bar that offers them back last spoke of, for while it goes.
    undone: Cell<usize>,
    loudness: Option<Loudness>,
    listening: Task<()>,
    /// When the player last said where in the song it is.
    told: Instant,
    _changes: [Subscription; 4],
}

/// Whether the levels told up to `until` are all there will be of a piece, `before` being as far as they went the last
/// time. A song ends a little before or after it says it does.
fn is_whole(until: i64, before: i64, length: i64) -> bool {
    until >= length || until == before && until > length - 2_000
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
                        this.listen(cx);
                        cx.notify();
                    }
                }),
                cx.observe(&songs::store(cx), |this, _, cx| {
                    if this.open {
                        cx.notify();
                    }
                }),
                cx.subscribe(&now, |this, _, _: &Tick, cx| {
                    this.told = cx.background_executor().now();
                    if this.open {
                        this.listen(cx);
                    }
                }),
                cx.observe(&menus::sleep_state(cx).0, |this, _, cx| {
                    if this.open && !this.upcoming {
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
            list: ListState::new(EXTRA, ListAlignment::Top, px(OVERDRAW)),
            expand: Rc::default(),
            reorder: Reorder::default(),
            tracks: Rc::default(),
            keys: Rc::default(),
            ids: Rc::default(),
            names: Rc::default(),
            divider: None,
            editing: false,
            selected: HashSet::new(),
            stopping_sleep: false,
            loading: false,
            near_end: false,
            width: px(0.),
            gliding: None,
            undone: Cell::default(),
            loudness: None,
            listening: Task::ready(()),
            told: cx.background_executor().now(),
        }
    }

    /// Only the songs still to come, for a page that has a header of its own (AppleMusicQueueView.kt).
    pub(super) fn upcoming(mut self) -> Self {
        self.upcoming = true;
        let (over, under) = self.around();
        self.list = ListState::new(over + under, ListAlignment::Top, px(OVERDRAW));
        self
    }

    /// What the list holds over the songs and under them: room for its fading edges where only the songs to come are.
    fn around(&self) -> (usize, usize) {
        if self.upcoming { (1, 2) } else { (0, EXTRA) }
    }

    pub(super) fn opened(&mut self, from_panel: bool, cx: &mut Context<Self>) {
        self.open = true;
        self.from_panel = from_panel;
        self.reorder.cancel();
        self.sync(cx);
        self.listen(cx);
        self.reorder.settle();
        self.gliding = None;
        let now = self.now.read(cx);
        self.list.scroll_to(ListOffset::default());
        // Nothing is on screen yet, which counts as being at the end.
        self.near_end = true;
        now.load_more(cx);
        cx.notify();
    }

    pub(super) fn closed(&mut self) {
        self.open = false;
        self.editing = false;
        self.selected.clear();
        self.stopping_sleep = false;
        self.reorder.cancel();
        self.reorder.settle();
        self.loudness = None;
        self.listening = Task::ready(());
    }

    /// Asks how loud the song playing is, for the bars beside it to follow.
    fn listen(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let (player, length) = (&now.player, now.timeline.duration_ms);
        let wanted = self.open && !self.upcoming && !player.is_live && length > 0;
        let from = now.timeline.position_ms.max(0) / LISTENED_MS * LISTENED_MS;
        let length = (length - from).min(LISTENED_MS);
        let song = player.video_id.clone().filter(|_| wanted && length > 0);
        let piece = song.map(|id| (id, from, length));
        if self.loudness.as_ref().map(|loudness| &loudness.piece) == piece.as_ref() {
            return;
        }
        self.loudness = piece.clone().map(|piece| Loudness {
            piece,
            levels: Rc::default(),
        });
        let Some((id, from, length)) = piece else {
            self.listening = Task::ready(());
            return;
        };
        self.listening = cx.spawn(async move |rows, cx| {
            let ask = |client: &Client| player::levels(client, &id, from, length);
            let mut before = 0;
            let told = |levels: Rc<[u8]>, cx: &mut AsyncApp| {
                let until = Sound::told_ms(&levels);
                let whole = is_whole(until, before, length);
                before = until;
                let _ = rows.update(cx, |rows, cx| {
                    if let Some(loudness) = &mut rows.loudness {
                        loudness.levels = levels;
                    }
                    cx.notify();
                });
                whole
            };
            session::measured(ask, told, cx).await;
            // Asked for a moment of the next song, the server has measured it by the time that one starts.
            let next = rows.update(cx, |rows, cx| {
                let next = rows.tracks.get(rows.first)?;
                let client = session::client(cx).filter(|_| crate::platform::is_on_screen(cx))?;
                Some(player::levels(&client, &next.video_id, 0, 1_000))
            });
            if let Ok(Some(asked)) = next {
                let _ = asked.await;
            }
        });
    }

    fn room(&self) -> Option<f32> {
        self.upcoming.then_some(apple::TOP_FADE)
    }

    /// How far the list is from its first row.
    fn scrolled(&self) -> f32 {
        let top = self.list.logical_scroll_top();
        match self.room() {
            Some(_) if top.item_ix == 0 => 0.,
            room => {
                let above = top.item_ix - usize::from(room.is_some());
                room.unwrap_or_default() + above as f32 * ROW + f32::from(top.offset_in_item)
            }
        }
    }

    /// Takes the list back to its first row, over some frames.
    fn back_up(&mut self, cx: &App) {
        let away = self.scrolled();
        self.gliding = (away > 0.).then(|| (away, cx.background_executor().now()));
    }

    /// Takes over the queue as it is now, with the list and any held row still on their own tracks.
    fn sync(&mut self, cx: &App) {
        self.take_over(false, cx);
    }

    /// `dropped`: the change is the row just let go here, and the list stays where it is.
    fn take_over(&mut self, dropped: bool, cx: &App) {
        let now = self.now.read(cx);
        let first = now.upcoming_start();
        let (over, under) = self.around();
        if first != self.first || !Rc::ptr_eq(&self.tracks, &now.tracks) {
            let upcoming = now.upcoming();
            let keys = row_keys(upcoming);
            let divider = upcoming
                .iter()
                .position(|row| row.queue_source == QueueSource::Recommended);
            if self.keys.as_ref() != keys || self.divider != divider {
                self.reorder.cancel_pending_press();
                let ids: Rc<[i64]> = upcoming.iter().map(|row| row.row_id).collect();
                if let Some((from, to)) = self.reorder.positions() {
                    let row = |item: usize| track_slot(item.checked_sub(over)?, self.divider);
                    let rebased = row(from)
                        .zip(row(to))
                        .and_then(|(from, to)| rebase_drag(&self.ids, &ids, from, to));
                    if let Some((from, to)) = rebased {
                        let (from, to) = (list_slot(from, divider), list_slot(to, divider));
                        let to = if divider.is_some_and(|line| (from < line) != (to < line)) {
                            from
                        } else {
                            to
                        };
                        self.reorder.rebase(over + from, over + to);
                    } else {
                        self.reorder.cancel();
                    }
                }
                let top = self.list.logical_scroll_top();
                let before = placed(&self.names, self.room(), top);
                let named = names(&keys, divider);
                let place = top
                    .item_ix
                    .checked_sub(over)
                    .and_then(|item| track_slot(item, self.divider))
                    // At the very top it stays there, or a row put in front would land out of sight. On its way there
                    // it goes on.
                    .filter(|_| !dropped && top.item_ix > 0 && self.gliding.is_none())
                    .and_then(|row| anchor(&self.keys, &keys, row))
                    .map_or(top.item_ix, |row| over + list_slot(row, divider));
                let count = keys.len() + usize::from(divider.is_some());
                let old_count = self.keys.len() + usize::from(self.divider.is_some());
                if self.divider == divider
                    && keys.len() > self.keys.len()
                    && keys.starts_with(&self.keys)
                {
                    self.list
                        .splice(over + old_count..over + old_count, count - old_count);
                    self.measure();
                } else {
                    self.list
                        .reset_with_uniform_height(over + count + under, px(ROW));
                    self.list.scroll_to(ListOffset {
                        item_ix: place.min(over + count),
                        offset_in_item: top.offset_in_item,
                    });
                }
                let view = f32::from(self.list.viewport_bounds().size.height);
                // Those a drop moves are there already: they made way under the hand.
                if !dropped && !self.reorder.is_carrying() && view > 0. {
                    let after = placed(&named, self.room(), self.list.logical_scroll_top());
                    let now = cx.background_executor().now();
                    self.reorder.flow(&before, &after, view, now);
                }
                self.names = named;
                self.selected.retain(|id| ids.contains(id));
                let old_playing = self.first.checked_sub(1).and_then(|at| self.tracks.get(at));
                let playing = first.checked_sub(1).and_then(|at| now.tracks.get(at));
                if self.upcoming
                    && !self.reorder.is_carrying()
                    && old_playing.map(|t| (t.row_id, &t.video_id))
                        != playing.map(|t| (t.row_id, &t.video_id))
                {
                    self.back_up(cx);
                }
                self.keys = keys.into();
                self.ids = ids;
                self.divider = divider;
            }
            self.first = first;
            self.tracks = now.tracks.clone();
        }
        if now.queue.is_loading_more != self.loading {
            self.loading = now.queue.is_loading_more;
            let end = over + self.keys.len() + usize::from(self.divider.is_some());
            self.list.remeasure_items(end..end + under);
        }
    }

    /// Rows not seen yet count as a row high, for the scrollbar and for a wheel turned further than what is drawn.
    fn measure(&self) {
        let _ = self.list.clone().with_uniform_item_height(px(ROW));
    }

    fn edit_selected(&mut self, edit: fn(&Client, Vec<i64>), cx: &mut Context<Self>) {
        NowPlaying::edit_rows(edit, self.selected.drain().collect(), cx);
        cx.notify();
    }

    pub(super) fn editing(&self) -> bool {
        self.editing
    }

    pub(super) fn heading(&self, rows: Entity<Self>, cx: &App) -> QueueHeading {
        let now = self.now.read(cx);
        let source = if now.queue.from_queue {
            t!(playing_from_queue).into()
        } else if self.upcoming || now.queue_name().is_empty() {
            now.queue_name().into()
        } else {
            t!(playing_from, now.queue_name()).into()
        };
        QueueHeading {
            title: if !self.upcoming {
                t!(queue)
            } else if now.queue.is_radio {
                t!(radio_mix)
            } else {
                t!(now_playing)
            },
            source,
            editing: self.editing,
            count: self.selected.len(),
            compact: self.upcoming,
            clear: now
                .upcoming()
                .iter()
                .any(|row| row.queue_source == QueueSource::Queued)
                .then(|| queue_action(player::clear_queue)),
            edit: Rc::new(move |_, cx| {
                rows.update(cx, |rows, cx| {
                    rows.editing = !rows.editing;
                    rows.expand.set(rows.editing);
                    rows.selected.clear();
                    rows.reorder.cancel();
                    cx.notify();
                })
            }),
        }
    }

    pub(super) fn edit_bar(&self, rows: WeakEntity<Self>) -> QueueEditActions {
        let act = |edit: fn(&mut Self, &mut Context<Self>)| -> Act {
            let rows = rows.clone();
            Rc::new(move |_, cx| {
                let _ = rows.update(cx, edit);
            })
        };
        QueueEditActions {
            selected: self.selected.len(),
            clear: act(|rows, cx| {
                rows.selected.clear();
                cx.notify();
            }),
            up: act(|rows, cx| {
                rows.edit_selected(player::move_rows_up, cx);
                rows.back_up(cx);
            }),
            remove: act(|rows, cx| rows.edit_selected(player::remove_rows, cx)),
        }
    }

    fn ask_to_stop_sleep(&mut self, ask: bool, cx: &mut Context<Self>) {
        self.stopping_sleep = ask;
        cx.notify();
    }

    fn controls(&self, cx: &Context<Self>) -> QueueControls {
        let rows = cx.weak_entity();
        let now = self.now.read(cx);
        let send = |command| -> Act {
            let now = self.now.clone();
            Rc::new(move |_, cx| now.read(cx).send(command, cx))
        };
        let (repeat, repeats) = match now.player.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        QueueControls([
            QueueControl {
                id: "queue-shuffle",
                icon: Icon::Shuffle,
                label: t!(shuffle),
                on: now.player.is_shuffle,
                locked: false,
                action: send("shuffle"),
            },
            QueueControl {
                id: "queue-repeat",
                icon: repeat,
                label: repeats,
                on: now.player.repeat != Repeat::None,
                locked: false,
                action: send("repeat"),
            },
            QueueControl {
                id: "queue-timer",
                icon: Icon::AvTimer,
                label: t!(timer),
                on: menus::sleep_state(cx).1,
                locked: false,
                action: Rc::new(move |window, cx| {
                    if menus::sleep_state(cx).1 {
                        let _ = rows.update(cx, |rows, cx| rows.ask_to_stop_sleep(true, cx));
                    } else {
                        menus::sleep_timer(window, cx);
                    }
                }),
            },
            QueueControl {
                id: "endless-queue",
                icon: Icon::AllInclusive,
                label: t!(endless),
                on: now.queue.is_radio || now.queue.is_endless,
                locked: now.queue.is_radio,
                action: toggle_endless(self.now.clone()),
            },
            QueueControl {
                id: "queue-mix",
                icon: Icon::GraphicEq,
                label: t!(mixes_queue_order_button),
                on: false,
                locked: now.player.is_remote || self.keys.len() < 2,
                action: queue_action(player::mix_queue),
            },
        ])
    }

    fn ask_for_more(&mut self, cx: &App) {
        let viewport = self.list.viewport_bounds().size.height;
        if viewport <= px(0.) {
            return;
        }
        let (over, _) = self.around();
        let total = over + self.keys.len() + usize::from(self.divider.is_some());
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
        if self.reorder.is_carrying() {
            self.gliding = None;
        }
        let Some((from, since)) = self.gliding else {
            return;
        };
        let now = cx.background_executor().now();
        let left = from * (1. - Motion::Default.sample(now.saturating_duration_since(since)));
        let room = self.room();
        let (item_ix, into) = match room {
            Some(room) if left < room => (0, left),
            _ => {
                let rows = (left - room.unwrap_or_default()) / ROW;
                (
                    usize::from(room.is_some()) + rows as usize,
                    rows.fract() * ROW,
                )
            }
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

    /// The playing song stays above the list as the upcoming rows change; the next one pushes it out.
    fn playing(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let state = self.now.read(cx);
        let player = &state.player;
        let id = player.video_id.clone().unwrap_or_default();
        let stored = songs::stored(&id, cx).unwrap_or_default();
        let row = self
            .first
            .checked_sub(1)
            .and_then(|at| self.tracks.get(at))
            .filter(|row| row.video_id == id && row.row_id != 0);
        let sounds = player.is_playing;
        let since = (cx.background_executor().now()).saturating_duration_since(self.told);
        let heard = self.loudness.as_ref();
        let from = heard.map_or(0, |loudness| loudness.piece.1);
        let sound = Sound {
            playing: sounds,
            position_ms: state.timeline.position_ms + since.as_millis() as i64 - from,
            // Not measured, or not known yet how long it is: it rests.
            levels: (!player.is_live).then(|| {
                heard
                    .map(|loudness| loudness.levels.clone())
                    .unwrap_or_default()
            }),
        };
        let song = Pinned {
            name: row.map_or(id, |row| row.row_id.to_string()).into(),
            title: player.title.clone().into(),
            artists: player.artists.join(", ").into(),
            picture: player.artwork_url.clone().map_or(Picture::None, |url| {
                Picture::Remote(session::artwork(cx), url.into())
            }),
            downloaded: stored.download_state == DOWNLOADED,
            explicit: player.is_explicit,
            live: player.is_live || stored.is_live,
            queued: state.queue.from_queue,
            sound,
        };
        let songs = crossfade("queue-playing", song.clone(), 300, window, cx);
        let newest = songs.len() - 1;
        let (symbol, label) = if sounds {
            (Icon::Pause, t!(pause))
        } else {
            (Icon::PlayArrow, t!(play))
        };
        let now = self.now.clone();
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        div()
            .relative()
            .w_full()
            .h(px(ROW))
            .flex_shrink_0()
            .overflow_hidden()
            .children(
                songs
                    .into_iter()
                    .enumerate()
                    .map(|(index, (passing, shown))| {
                        let (row, way) = if index == newest {
                            (song.clone(), 1.)
                        } else {
                            (passing, -1.)
                        };
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(way * (1. - shown) * ROW))
                            .when(shown < 1., |el| el.layer_opacity(shown))
                            .child(row.row())
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top(px((ROW - PLAY) / 2.))
                    .map(|el| {
                        if rtl {
                            el.left(px(15.))
                        } else {
                            el.right(px(15.))
                        }
                    })
                    .child(
                        IconButton::new("queue-play-pause", symbol, label)
                            .kind(IconButtonKind::Tonal)
                            .size(PLAY)
                            .dense()
                            .on_click(move |_, _, cx| now.read(cx).send("play-pause", cx)),
                    ),
            )
    }

    fn rows(&self, cx: &Context<Self>) -> ReorderList {
        let (tracks, keys) = (self.tracks.clone(), self.keys.clone());
        let (now, leave, this) = (self.now.clone(), self.leave(), cx.weak_entity());
        let (reorder, scroll) = (self.reorder.clone(), self.list.clone());
        let (first, divider, editing, loading) =
            (self.first, self.divider, self.editing, self.loading);
        let picked = editing.then(|| self.selected.clone());
        let songs = keys.len() + usize::from(divider.is_some());
        let (lead, _) = self.around();
        let drawn = this.clone();
        let rows = ReorderList::new(
            "queue-rows",
            self.list.clone(),
            self.reorder.clone(),
            songs,
            move |item, window, cx| {
                if item == songs {
                    return if loading {
                        LoadingRow.into_any_element()
                    } else {
                        Empty.into_any_element()
                    };
                }
                if item > songs {
                    return EndOfPage::with_credit(i18n::year(), env!("SIMPMUSIC_VERSION"))
                        .into_any_element();
                }
                let Some(slot) = track_slot(item, divider) else {
                    let theme = Theme::current(cx);
                    return div()
                        .w_full()
                        .h(px(DIVIDER))
                        .border_t_1()
                        .border_color(theme.item_title().opacity(0.18))
                        .px(px(23.))
                        .flex()
                        .items_center()
                        .child(
                            Text::new(t!(next_recommended))
                                .role(Role::BodySmall)
                                .color(theme.item_title().opacity(0.75)),
                        )
                        .into_any_element();
                };
                let track = &tracks[first + slot];
                let id = track.row_id;
                let play = now.clone();
                let options = RowOptions {
                    menu: SongMenu {
                        queue_row: Some((id, now.downgrade())),
                        on_leave: Some(leave.clone()),
                        ..SongMenu::default()
                    },
                    play: Some(Rc::new(move |_, cx| play.read(cx).play_row(id, cx))),
                    still: true,
                    ..RowOptions::default()
                };
                let (lift, list) = (reorder.clone(), scroll.clone());
                let mut row = song_row(keys[slot].clone(), track, options, window, cx)
                    .playing(false)
                    .queued(track.queue_source == QueueSource::Queued)
                    .drag_handle(move |window, _| {
                        lift.lift_handle(window.mouse_position(), &list, lead + item);
                        window.refresh();
                    });
                if let Some(picked) = &picked {
                    let mark = if picked.contains(&id) {
                        Selection::Selected
                    } else {
                        Selection::Selecting
                    };
                    let drawn = drawn.clone();
                    row = row.selection(mark, move |_, _, cx| {
                        if id == 0 {
                            return;
                        }
                        let _ = drawn.update(cx, |rows, cx| {
                            if rows.ids.contains(&id) {
                                if !rows.selected.remove(&id) {
                                    rows.selected.insert(id);
                                }
                                cx.notify();
                            }
                        });
                    });
                } else if !reorder.is_carrying() && id != 0 {
                    let remove = now.clone();
                    row = row.on_swipe_away(move |_, cx| remove.read(cx).remove_row(id, cx));
                }
                row.into_any_element()
            },
        )
        .by_handle(divider, self.names.clone())
        .on_move(move |from, to, _, cx| {
            let _ = this.update(cx, |this, cx| {
                let row = |slot| track_slot(slot, this.divider);
                let Some((from, to)) = row(from).zip(row(to)) else {
                    return;
                };
                let playing = this
                    .first
                    .checked_sub(1)
                    .and_then(|at| this.tracks.get(at))
                    .map_or(0, |row| row.row_id);
                let Some((id, after)) = drop_ids(&this.ids, playing, from, to) else {
                    return;
                };
                this.now.update(cx, |now, cx| now.move_row(id, after, cx));
                this.take_over(true, cx);
                cx.notify();
            });
        });
        if self.upcoming {
            rows.room(apple::TOP_FADE, apple::FOOT_FADE)
        } else {
            rows
        }
    }

    fn list_view(&self, cx: &Context<Self>) -> Div {
        let state = self.now.read(cx);
        let undo = state.queue.undo_count;
        let shuffle = state.player.is_shuffle && !self.editing && undo == 0;
        if undo > 0 {
            self.undone.set(undo);
        }
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .size_full()
                    .when(self.upcoming, |list| {
                        list.fade_edges(px(apple::TOP_FADE), px(apple::FOOT_FADE))
                    })
                    .child(self.rows(cx)),
            )
            // Without it a click would also take hold of the row underneath.
            .child(Rise::new(
                "queue-reshuffle-bar",
                shuffle,
                div().flex().justify_center().child(
                    div().block_mouse_except_scroll().child(
                        Pill::new(
                            "queue-reshuffle",
                            t!(reshuffle),
                            queue_action(player::reshuffle_queue),
                        )
                        .height(34.),
                    ),
                ),
            ))
            .child(Rise::new(
                "queue-undo-bar",
                undo > 0,
                div().block_mouse_except_scroll().child(UndoBar {
                    count: if undo > 0 { undo } else { self.undone.get() },
                    undo: queue_action(player::undo_queue),
                }),
            ))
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
        self.glide(window, cx);
        if self.upcoming {
            // What stands under the songs is its page's.
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.list_view(cx))
                .into_any_element();
        }
        let rows = cx.weak_entity();
        let dismiss = Rc::new(move |cx: &mut App| {
            let _ = rows.update(cx, |rows, cx| rows.ask_to_stop_sleep(false, cx));
        });
        let plays = self.now.read(cx).player.video_id.is_some();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                // The handle of every sheet that rests half open (CommentsBottomSheet.kt).
                div().flex().justify_center().pt(px(8.)).pb(px(6.)).child(
                    div()
                        .w(px(32.))
                        .h(px(4.))
                        .rounded_full()
                        .bg(Theme::current(cx).sheet_colors().handle),
                ),
            )
            .child(self.heading(cx.entity(), cx))
            .children(plays.then(|| self.playing(window, cx)))
            .child(self.list_view(cx))
            .child(QueueFoot::new(
                self.editing,
                self.edit_bar(cx.weak_entity()),
                self.controls(cx),
            ))
            .child(menus::stop_sleep_question(self.stopping_sleep, dismiss))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::pager::tests::track;
    use super::{ROW, Track, anchor, is_whole, near_end, row_keys};
    use gpui_kit::{ListOffset, px};

    fn queue(ids: &str) -> Vec<Track> {
        ids.split(' ').map(track).collect()
    }

    #[::core::prelude::v1::test]
    fn a_piece_is_asked_for_until_it_is_all_there() {
        let whole = |until, before| is_whole(until, before, 600_000);
        assert!(whole(600_000, 0));
        // Two seconds are left, and the server is still at it.
        assert!(!whole(599_000, 590_000));
        assert!(whole(599_000, 599_000));
        // It has stopped for good a long way before the end: that is asked for again.
        assert!(!whole(300_000, 300_000));
    }

    #[::core::prelude::v1::test]
    fn a_drag_keeps_the_held_row_and_gap_after_a_song_leaves() {
        let before = [11, 12, 13, 14, 15];
        let after = [12, 13, 14, 15];
        let (held, target) = super::rebase_drag(&before, &after, 1, 3).unwrap();
        assert_eq!((held, target), (0, 2));
        assert_eq!(super::drop_ids(&after, 11, held, target), Some((12, 14)));
        assert_eq!(
            super::rebase_drag(&before, &[12, 13, 15], 1, 3),
            Some((0, 0))
        );
        assert_eq!(super::rebase_drag(&before, &after, 0, 3), None);
    }

    #[::core::prelude::v1::test]
    fn a_drop_cannot_cross_the_recommended_divider_in_either_direction() {
        use crate::models::track::QueueSource::Recommended;
        let mut tracks = queue("now queued context rec1 rec2");
        for (i, row) in tracks.iter_mut().enumerate() {
            row.row_id = i as i64 + 10;
        }
        tracks[3].queue_source = Recommended;
        tracks[4].queue_source = Recommended;
        assert_eq!(super::super::state::move_indices(&tracks, 0, 12, 13), None);
        assert_eq!(super::super::state::move_indices(&tracks, 0, 14, 11), None);
        assert_eq!(
            super::super::state::move_indices(&tracks, 0, 14, 12),
            Some((4, 3))
        );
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

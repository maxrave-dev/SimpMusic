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

use super::{
    menus::{self, Act, SongMenu},
    selection::Selection,
    session,
    songs::{self, StoredSong},
};
use crate::{
    artwork::Picture,
    components::media_row::{MediaRow, RowKind, Selection as Mark},
    models::{collection::DOWNLOADED, track::Track},
};
use gpui_kit::*;

#[derive(Clone, Default)]
pub struct RowOptions {
    /// Its place, shown instead of its artwork.
    pub number: Option<usize>,
    pub selection: Option<Entity<Selection>>,
    pub menu: SongMenu,
    pub play: Option<Act>,
    /// Its list is being put in order by hand: a handle at its end, and no long press.
    pub ordering: bool,
    /// It does not go sideways: some row of its list is being carried, or the list is one that takes no swipes.
    pub still: bool,
}

/// What of the world outside a row it shows.
#[derive(Clone, Copy, PartialEq)]
struct Seen {
    playing: bool,
    stored: Option<StoredSong>,
    selecting: bool,
    selected: bool,
    plays_next: bool,
}

impl Seen {
    fn look(track: &Track, selection: Option<&Entity<Selection>>, cx: &App) -> Self {
        let id = &track.video_id;
        let picked = selection.map(|picked| picked.read(cx));
        Self {
            playing: is_playing(id, cx),
            stored: songs::stored(id, cx),
            selecting: picked.is_some_and(Selection::is_active),
            selected: picked.is_some_and(|picked| picked.is_active() && picked.has(track)),
            plays_next: songs::plays_next(cx),
        }
    }
}

/// SharedViewModel's nowPlayingVideoId: empty while nothing plays.
pub(super) fn is_playing(id: &str, cx: &App) -> bool {
    session::playing(cx)
        .read(cx)
        .player
        .as_ref()
        .is_some_and(|player| player.is_playing && player.video_id.as_deref() == Some(id))
}

/// Draws a row again when what it shows has changed, and its page with it only then.
struct Watch {
    track: Option<Track>,
    selection: Option<Entity<Selection>>,
    seen: Option<Seen>,
    _changes: Vec<Subscription>,
}

impl Watch {
    fn new(selection: Option<Entity<Selection>>, cx: &mut Context<Self>) -> Self {
        let mut changes = vec![
            cx.observe(&songs::store(cx), |this, _, cx| this.look(cx)),
            cx.observe(&session::playing(cx), |this, _, cx| this.look(cx)),
        ];
        changes.extend(
            selection
                .as_ref()
                .map(|picked| cx.observe(picked, |this, _, cx| this.look(cx))),
        );
        Self {
            track: None,
            selection,
            seen: None,
            _changes: changes,
        }
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let Some(track) = &self.track else { return };
        let now = Seen::look(track, self.selection.as_ref(), cx);
        if self.seen.replace(now) != Some(now) {
            cx.notify();
        }
    }
}

/// SongFullWidthItems with everything it does by itself. `id` names the song, and its place if it can come twice.
pub fn song_row(
    id: impl Into<ElementId>,
    track: &Track,
    options: RowOptions,
    window: &mut Window,
    cx: &mut App,
) -> MediaRow {
    let id = id.into();
    let selection = options.selection;
    let seen = Seen::look(track, selection.as_ref(), cx);
    window
        .use_keyed_state((id.clone(), "watch"), cx, |_, cx| {
            Watch::new(selection.clone(), cx)
        })
        .update(cx, |watch, _| {
            if watch.track.as_ref() != Some(track) {
                watch.track = Some(track.clone());
            }
            watch.seen = Some(seen);
        });
    let picture = track
        .thumbnails
        .as_ref()
        .and_then(|images| images.last())
        .map_or(Picture::None, |image| {
            Picture::Remote(session::artwork(cx), image.url.clone().into())
        });
    let stored = seen.stored.unwrap_or_default();
    let mut row = MediaRow::new(id, RowKind::Song, track.title.clone())
        .subtitle(track.artist_names())
        .artwork(picture)
        .playing(seen.playing)
        .downloaded(stored.download_state == DOWNLOADED)
        .explicit(track.is_explicit)
        .live(track.is_live() || stored.is_live)
        .draggable(options.ordering);
    if let Some(number) = options.number {
        row = row.position(number);
    }
    if let Some(play) = options.play {
        row = row.on_open(move |_, window, cx| play(window, cx));
    }
    if let Some(selection) = selection {
        let mark = match (seen.selecting, seen.selected) {
            (false, _) => Mark::None,
            (_, false) => Mark::Selecting,
            (_, true) => Mark::Selected,
        };
        let (toggled, held) = (track.clone(), track.clone());
        let toggle = selection.clone();
        row = row.selection(mark, move |_, _, cx| {
            toggle.update(cx, |picked, cx| picked.toggle(&toggled, cx));
        });
        if !options.ordering {
            row = row.on_hold(move |_, _, cx| {
                selection.update(cx, |picked, cx| picked.start(&held, cx))
            });
        }
    }
    let queued = track.clone();
    let (track, menu) = (track.clone(), options.menu);
    if !options.still {
        row = row.on_swipe(seen.plays_next, move |_, cx| {
            songs::add_to_queue(vec![queued.clone()], cx);
        });
    }
    row.on_menu(move |_, window, cx| menus::song(&track, menu.clone(), window, cx))
}

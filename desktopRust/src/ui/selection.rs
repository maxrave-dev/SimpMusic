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
    menus::{self, Extra},
    session,
};
use crate::{
    components::{icon_button::IconButton, top_bar::TopBar},
    icons::Icon,
    models::track::Track,
    t,
};
use gpui_kit::*;
use std::rc::Rc;

/// One request goes out per song, so a gesture may not send hundreds of them (SongSelectionState.kt).
const MAX: usize = 25;

#[derive(Default)]
pub struct Selection {
    active: bool,
    tracks: Vec<Track>,
}
impl Selection {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_active(&self) -> bool {
        self.active
    }
    pub fn contains(&self, id: &str) -> bool {
        self.tracks.iter().any(|track| track.video_id == id)
    }
    /// Whether this very copy of the song is picked.
    pub fn has(&self, track: &Track) -> bool {
        self.tracks.iter().any(|picked| picked.is_same(track))
    }
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }
    pub fn start(&mut self, track: &Track, cx: &mut Context<Self>) {
        if !self.active {
            self.active = true;
            self.pick(track);
            cx.notify();
        }
    }
    pub fn toggle(&mut self, track: &Track, cx: &mut Context<Self>) {
        let room = self.flip(track);
        self.told(room, cx);
    }
    /// Picks the first songs in the order they are shown, or clears once they all are picked.
    pub fn toggle_all(&mut self, tracks: &[Track], cx: &mut Context<Self>) {
        let room = self.flip_all(tracks);
        self.told(room, cx);
    }
    pub fn exit(&mut self, cx: &mut Context<Self>) {
        self.active = false;
        self.tracks.clear();
        cx.notify();
    }
    fn told(&self, room: bool, cx: &mut Context<Self>) {
        if !room {
            session::toast(t!(max_selection_reached, MAX), cx);
        }
        cx.notify();
    }
    /// These three answer whether there was room for the pick.
    fn flip(&mut self, track: &Track) -> bool {
        if !self.active {
            return true;
        }
        let before = self.tracks.len();
        self.tracks.retain(|picked| !picked.is_same(track));
        if self.tracks.len() == before {
            return self.pick(track);
        }
        self.active = !self.tracks.is_empty();
        true
    }
    fn flip_all(&mut self, tracks: &[Track]) -> bool {
        if !self.active {
            return true;
        }
        let mut reachable: Vec<&Track> = Vec::new();
        for track in tracks {
            if !track.video_id.trim().is_empty() && !reachable.iter().any(|one| one.is_same(track))
            {
                reachable.push(track);
            }
        }
        if !reachable.is_empty() && reachable.iter().take(MAX).all(|track| self.has(track)) {
            self.tracks.clear();
            return true;
        }
        reachable.into_iter().all(|track| self.pick(track))
    }
    fn pick(&mut self, track: &Track) -> bool {
        if track.video_id.trim().is_empty() || self.has(track) {
            return true;
        }
        if self.tracks.len() >= MAX {
            return false;
        }
        self.tracks.push(track.clone());
        true
    }
}

type Tracks = Rc<dyn Fn(&App) -> Vec<Track>>;
pub type Extras = Rc<dyn Fn(&App) -> Vec<Extra>>;

/// Stands in for a page's own bar while songs are being picked.
pub fn bar(
    selection: &Entity<Selection>,
    all: Tracks,
    extra: Extras,
    cx: &App,
) -> impl IntoElement + use<> {
    let [exit, every, actions] = std::array::from_fn(|_| selection.clone());
    let count = selection.read(cx).tracks.len();
    let mut bar = TopBar::new("selection-bar", t!(n_selected, count))
        .navigation(
            IconButton::new("exit-selection", Icon::Close, t!(exit_selection))
                .on_click(move |_, _, cx| exit.update(cx, |picked, cx| picked.exit(cx))),
        )
        .action(
            IconButton::new("select-all", Icon::SelectAll, t!(select_all)).on_click(
                move |_, _, cx| {
                    let tracks = all(cx);
                    every.update(cx, |picked, cx| picked.toggle_all(&tracks, cx));
                },
            ),
        );
    if count > 0 {
        bar = bar.action(
            IconButton::new("selection-actions", Icon::MoreVert, t!(more)).on_click(
                move |_, window, cx| {
                    let extra = extra(cx);
                    menus::selected(&actions, extra, window, cx);
                },
            ),
        );
    }
    bar
}

#[cfg(test)]
mod tests {
    use super::{MAX, Selection, Track};

    fn track(id: usize) -> Track {
        serde_json::from_value(serde_json::json!({
            "isAvailable": true, "isExplicit": false, "title": "", "videoId": id.to_string()
        }))
        .unwrap()
    }

    #[test]
    fn picks_stop_at_the_cap_and_picking_all_again_clears() {
        let tracks: Vec<Track> = (0..80).map(|id| track(id / 2)).collect();
        let mut picked = Selection::new();
        assert!(picked.flip(&tracks[0]) && picked.tracks().is_empty());
        picked.active = true;
        assert!(!picked.flip_all(&tracks));
        assert_eq!(picked.tracks().len(), MAX);
        assert!(picked.contains("24") && !picked.contains("25"));
        assert!(!picked.flip(&track(39)));
        assert!(picked.flip_all(&tracks));
        assert!(picked.is_active() && picked.tracks().is_empty());
        picked.flip(&tracks[4]);
        picked.flip(&tracks[4]);
        assert!(!picked.is_active());
    }

    #[test]
    fn a_song_that_is_in_a_playlist_twice_is_picked_by_its_row() {
        let copy = |row| Track {
            row: Some(row),
            ..track(1)
        };
        let mut picked = Selection::new();
        picked.active = true;
        picked.flip(&copy(7));
        assert!(picked.has(&copy(7)) && !picked.has(&copy(8)));
        picked.flip(&copy(8));
        assert_eq!(picked.tracks().len(), 2);
        picked.flip(&copy(7));
        let left: Vec<_> = picked.tracks().iter().map(|track| track.row).collect();
        assert_eq!(left, [Some(8)]);
        assert!(picked.flip_all(&[copy(7), copy(8)]));
        assert_eq!(picked.tracks().len(), 2);
    }
}

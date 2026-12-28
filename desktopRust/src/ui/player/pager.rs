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

//! The rules between the queue and the artwork pager (ArtworkPagerLogic.kt, NowPlayingScreen.kt:246–395).

use super::state::cover;
use crate::{components::pager::Pager, models::track::Track, ui::session};
use gpui_kit::*;

/// Where the song playing stands in the queue. The player's own place is taken when that song is there: a queue
/// can hold a song twice, and only the player knows which one it is on. While the two are out of step, the last
/// row with the song is.
pub fn order_index(queue: &[Track], playing: Option<&str>, player_index: i32) -> usize {
    let playing = playing.filter(|id| !id.is_empty());
    let own = usize::try_from(player_index)
        .ok()
        .filter(|&index| index < queue.len());
    if let Some(index) = own
        && playing.is_none_or(|id| queue[index].video_id == id)
    {
        return index;
    }
    playing
        .and_then(|id| queue.iter().rposition(|track| track.video_id == id))
        .unwrap_or(0)
}

/// What the player does once the listener has turned the pager to another page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek {
    Next,
    Previous,
    Skip(usize),
}

pub fn seek(page: usize, playing: usize) -> Option<Seek> {
    match page as isize - playing as isize {
        0 => None,
        1 => Some(Seek::Next),
        -1 => Some(Seek::Previous),
        _ => Some(Seek::Skip(page)),
    }
}

/// How the pager follows the song: a neighbour slides in, and anything further is not a change of song to watch,
/// such as a radio dropping what it has played off the front of the queue.
pub fn slides(page: usize, playing: usize) -> bool {
    page.abs_diff(playing) <= 1
}

/// The pager of a style's covers, on the song that plays: sent after it when it changes, but never out of the
/// listener's hand.
pub(super) fn following(
    id: &'static str,
    playing: usize,
    row_id: Option<i64>,
    count: usize,
    window: &mut Window,
    cx: &mut App,
) -> Pager {
    let clock = cx.background_executor().now();
    // Where it was last sent: nobody's doing but the player's.
    let sent = window.use_keyed_state((ElementId::from(id), "sent"), cx, |_, _| None);
    let pager = window
        .use_keyed_state(id, cx, |_, _| Pager::default())
        .read(cx)
        .clone();
    let before = sent.update(cx, |sent, _| sent.replace((playing, row_id)));
    match before {
        None => pager.show(playing, count, false, clock),
        Some((index, previous_id)) if index != playing && !pager.is_turned() => {
            // A queued song that leaves shifts the same cover to another page. It is shown there at once,
            // even by a pager that is there already: a slide to the old page may still be on its way.
            let same_row = row_id.is_some() && row_id == previous_id;
            if same_row || playing != pager.page() {
                let slide = !same_row && slides(pager.page(), playing);
                pager.show(playing, count, slide, clock);
            }
        }
        _ => {}
    }
    pager
}

/// Reads the covers on both sides of the song, so that one turned to is there with its colours.
pub fn read_ahead(
    tracks: &[Track],
    playing: usize,
    size: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let art = session::artwork(cx);
    let scale = window.scale_factor();
    let [width, height] =
        [size.width, size.height].map(|side| (f32::from(side).max(1.) * scale).ceil() as u32);
    for index in [playing.checked_sub(1), Some(playing + 1)] {
        if let Some(url) = index.and_then(|index| tracks.get(index)).and_then(cover) {
            art.update(cx, |art, cx| {
                art.original(&url, window, cx);
                art.loaded_backdrop(&url, width, height, window, cx);
            });
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Seek, Track, order_index, seek, slides};

    pub fn track(id: &str) -> Track {
        serde_json::from_value(serde_json::json!({
            "videoId": id, "title": id, "isAvailable": true, "isExplicit": false,
        }))
        .unwrap()
    }
    fn queue(ids: &str) -> Vec<Track> {
        ids.split(' ').map(track).collect()
    }

    #[::core::prelude::v1::test]
    fn a_song_that_comes_twice_is_where_the_player_says() {
        let queue = queue("a b a c");
        assert_eq!(order_index(&queue, Some("a"), 0), 0);
        assert_eq!(order_index(&queue, Some("a"), 2), 2);
        // The player moved on before the queue was read again.
        assert_eq!(order_index(&queue, Some("a"), 3), 2);
        assert_eq!(order_index(&queue, Some("a"), 9), 2);
        assert_eq!(order_index(&queue, Some("c"), -1), 3);
        assert_eq!(order_index(&queue, Some("z"), -1), 0);
        assert_eq!(order_index(&queue, None, 1), 1);
        assert_eq!(order_index(&[], Some("a"), 0), 0);
    }

    #[::core::prelude::v1::test]
    fn a_neighbour_is_next_or_previous_and_the_rest_a_skip() {
        assert_eq!(seek(4, 4), None);
        assert_eq!(seek(5, 4), Some(Seek::Next));
        assert_eq!(seek(3, 4), Some(Seek::Previous));
        assert_eq!(seek(9, 4), Some(Seek::Skip(9)));
        assert!(slides(4, 5) && slides(5, 4) && !slides(120, 73));
    }
}

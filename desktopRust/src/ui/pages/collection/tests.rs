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

use super::{matching, place};
use crate::models::track::Track;

fn track(id: &str, title: &str, artists: &[&str]) -> Track {
    let artists: Vec<_> = artists
        .iter()
        .map(|name| serde_json::json!({ "id": null, "name": name }))
        .collect();
    serde_json::from_value(serde_json::json!({
        "isAvailable": true, "isExplicit": false, "title": title, "videoId": id, "artists": artists,
    }))
    .unwrap()
}

fn list() -> Vec<Track> {
    vec![
        track("a", "Midnight Rain", &["Taylor Swift"]),
        track("b", "Rainy Days", &["V"]),
        track(
            "c",
            "Đáng Lý Anh Nên Yêu Em Hơn",
            &["HIEUTHUHAI", "RainBow"],
        ),
        track("a", "Midnight Rain", &["Taylor Swift"]),
        track("d", "Sunny", &["Boney M."]),
    ]
}

#[test]
fn a_song_found_by_the_search_plays_from_its_place_in_the_whole_list() {
    let list = list();
    let found = matching(&list, "BONEY");
    assert_eq!(found.len(), 1);
    // First on screen, but last in the queue it starts.
    assert_eq!(place(&list, &found[0].video_id), 4);
    // One that is there twice starts where it comes first.
    assert_eq!(place(&list, "a"), 0);
    assert_eq!(place(&list, "gone"), 0);
}

#[test]
fn the_search_looks_in_titles_and_in_every_artist_whatever_the_case() {
    let ids = |query| {
        matching(&list(), query)
            .iter()
            .map(|track| track.video_id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids("rain"), ["a", "b", "c", "a"]);
    assert_eq!(ids("đáng LÝ"), ["c"]);
    assert_eq!(ids("swift"), ["a", "a"]);
    assert!(ids("nothing like it").is_empty());
}

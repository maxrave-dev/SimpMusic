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

use serde_json::json;
use simpmusic_desktop::models::track::Track;

#[test]
fn core_track_round_trips_nested_and_optional_fields() {
    let wire = json!({"album":{"id":"album","name":"Title"},"artists":[{"id":null,"name":"A"},{"id":"UC2","name":"B"}],"duration":"2:32","durationSeconds":152,"isAvailable":true,"isExplicit":false,"likeStatus":"DISLIKE","thumbnails":[{"height":120,"url":"https://example.com/image","width":120}],"title":"Track","videoId":"example","videoType":"MUSIC_VIDEO_TYPE_UGC","category":null,"feedbackTokens":{"add":"add","remove":null},"resultType":"LIVE","year":"2024","views":"42 views"});
    let track: Track = serde_json::from_value(wire.clone()).unwrap();
    assert!(track.is_live());
    assert_eq!(track.artist_names(), "A, B");
    assert_eq!(serde_json::to_value(track).unwrap(), wire);
}

#[test]
fn a_received_queue_row_is_sent_back_as_an_ordinary_track() {
    let id = 9_007_199_254_740_993_i64;
    let wire = json!({"title":"Track","videoId":"example","isAvailable":true,"isExplicit":false,
        "queueSource":"RECOMMENDED","rowId":id});
    let track: Track = serde_json::from_value(wire).unwrap();
    assert_eq!(track.row_id, id);
    assert_eq!(
        track.queue_source,
        simpmusic_desktop::models::track::QueueSource::Recommended
    );
    let sent = serde_json::to_value(track).unwrap();
    assert!(sent.get("rowId").is_none());
    assert!(sent.get("queueSource").is_none());
}

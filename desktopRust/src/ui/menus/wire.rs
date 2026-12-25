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

//! What a menu makes of what the server says about the queue and a song while it is open.

use crate::{
    api::menu::{Facts, Song},
    models::player::Sleep,
    t, tn,
};

/// Why Add to queue is off (MediaPlayerHandler.kt AddToQueueBlock): a queue without an end has nowhere to add.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Block {
    Radio,
    EndlessQueue,
}

/// PlaylistId.kt isEndlessQueueId: any radio or mix, but not the curated `RDCLAK` lists.
fn is_endless(id: &str) -> bool {
    let id = id.strip_prefix("VL").unwrap_or(id);
    id.starts_with("RD") && !id.starts_with("RDCLAK")
}

impl Facts {
    pub(super) fn queue_never_ends(&self) -> bool {
        self.queue.id.as_deref().is_some_and(is_endless)
    }

    pub(super) fn add_to_queue_block(&self) -> Option<Block> {
        if self.queue.size == 0 {
            None
        } else if self.queue_never_ends() {
            Some(Block::Radio)
        } else {
            self.endless_queue.then_some(Block::EndlessQueue)
        }
    }

    pub(super) fn add_to_queue_label(&self) -> &'static str {
        match self.add_to_queue_block() {
            Some(Block::Radio) => t!(add_to_queue_disabled_radio),
            Some(Block::EndlessQueue) => t!(add_to_queue_disabled_endless),
            None if self.queue.size == 0 => t!(create_new_queue_and_play),
            None => t!(add_to_queue),
        }
    }
}

/// entities/DownloadState.kt; anything else reads as not downloaded.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Download {
    None,
    Running,
    Done,
}

impl Song {
    pub(super) fn download(&self) -> Download {
        match self.download_state {
            1 | 2 => Download::Running,
            3 => Download::Done,
            _ => Download::None,
        }
    }
    /// A broadcast has no file to keep.
    pub(super) fn download_refused(&self) -> bool {
        self.is_live && self.download_state == 0
    }
    pub(super) fn artist_names(&self) -> String {
        let names: Vec<_> = self.artists.iter().map(|a| a.name.as_str()).collect();
        names.join(", ")
    }
}

impl Sleep {
    pub(super) fn running(self) -> bool {
        self.minutes > 0 || self.songs > 0 || self.at_queue_end
    }
    pub(super) fn label(self) -> String {
        if self.at_queue_end {
            t!(sleep_timer_end_of_queue).into()
        } else if self.songs == 1 {
            t!(sleep_timer_end_of_song).into()
        } else if self.songs > 1 {
            tn!(sleep_timer_songs_left, self.songs, self.songs)
        } else {
            t!(sleep_timer, self.minutes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Facts};
    use crate::{api::menu::Queue, models::player::Sleep, t};

    fn facts(id: Option<&str>, size: usize, endless_queue: bool) -> Facts {
        Facts {
            endless_queue,
            queue: Queue {
                size,
                id: id.map(Into::into),
                ..Queue::default()
            },
            ..Facts::default()
        }
    }

    #[test]
    fn add_to_queue_is_off_only_where_the_queue_has_no_end() {
        for (id, size, endless, block, label) in [
            (None, 0, true, None, t!(create_new_queue_and_play)),
            (
                Some("RDAMVMx"),
                0,
                false,
                None,
                t!(create_new_queue_and_play),
            ),
            (Some("PLx"), 3, false, None, t!(add_to_queue)),
            (None, 3, false, None, t!(add_to_queue)),
            (
                Some("PLx"),
                3,
                true,
                Some(Block::EndlessQueue),
                t!(add_to_queue_disabled_endless),
            ),
            (
                Some("RDAMVMx"),
                3,
                true,
                Some(Block::Radio),
                t!(add_to_queue_disabled_radio),
            ),
            (
                Some("VLRDTMx"),
                3,
                false,
                Some(Block::Radio),
                t!(add_to_queue_disabled_radio),
            ),
            (Some("VLRDCLAKx"), 3, false, None, t!(add_to_queue)),
        ] {
            let facts = facts(id, size, endless);
            assert_eq!(facts.add_to_queue_block(), block, "{id:?} {size} {endless}");
            assert_eq!(facts.add_to_queue_label(), label);
        }
    }

    #[test]
    fn a_running_timer_names_what_it_waits_for() {
        let sleep = |minutes, songs, at_queue_end| Sleep {
            minutes,
            songs,
            at_queue_end,
            ..Sleep::default()
        };
        assert!(!sleep(0, 0, false).running());
        for (timer, label) in [
            (sleep(12, 0, false), t!(sleep_timer, 12)),
            (sleep(0, 1, false), t!(sleep_timer_end_of_song).into()),
            (sleep(0, 4, false), crate::tn!(sleep_timer_songs_left, 4, 4)),
            (sleep(0, 0, true), t!(sleep_timer_end_of_queue).into()),
        ] {
            assert!(timer.running());
            assert_eq!(timer.label(), label);
        }
    }
}

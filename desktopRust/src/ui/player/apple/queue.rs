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
    super::{queue::toggle_endless, show_info, show_playlists},
    Apple, Tab, Tones, lyrics,
};
use crate::{
    components::{Act, apple::QueuePills, queue::QueueFoot},
    t,
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::rc::Rc;

/// The fade at each edge of the songs, and as much room beyond the first and the last of them.
pub const TOP_FADE: f32 = 24.;
pub const FOOT_FADE: f32 = 48.;

impl Apple {
    /// The songs still to come, under what can be done with the queue.
    pub(super) fn queue_tab(
        &self,
        width: f32,
        tones: Tones,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let state = self.now.read(cx);
        let send = |command: &'static str| -> Act {
            let now = self.now.clone();
            Rc::new(move |_, cx| now.read(cx).send(command, cx))
        };
        let pills = QueuePills {
            tones,
            shuffle: state.player.is_shuffle,
            repeat: state.player.repeat,
            endless: state.queue.is_radio || state.queue.is_endless,
            toggle_endless: toggle_endless(self.now.clone()),
            info: Rc::new(|_, cx| show_info(cx)),
            add_to_playlist: Rc::new(show_playlists),
            toggle_shuffle: send("shuffle"),
            toggle_repeat: send("repeat"),
        };
        let rows = self.queue.read(cx);
        let editing = rows.editing();
        let heading = rows.heading(self.queue.clone(), cx);
        let actions = rows.edit_bar(self.queue.downgrade());
        let mut header = lyrics::header(&self.now, None, cx);
        if state.queue.from_queue {
            header.artists = format!("{} · {}", t!(from_queue), header.artists).into();
        }
        div()
            .id("apple-queue-page")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .child(div().pt(px(20.)).child(header))
            .child(pills)
            .child(heading)
            .child(div().flex_1().min_h_0().child(self.queue.clone()))
            .child(QueueFoot::new(
                editing,
                actions,
                self.dock(Tab::Queue, 8., width, tones, cx),
            ))
    }
}

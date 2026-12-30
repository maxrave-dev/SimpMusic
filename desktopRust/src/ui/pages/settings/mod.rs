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

//! Settings and the pages under it: Media quality, Scrobbling and Credits.

mod ai_apps;
mod alert;
mod autoeq;
mod content;
mod credits;
mod dialogs;
mod effects;
mod equalizer;
mod frame;
mod interface;
pub(crate) mod lyrics;
mod media_quality;
mod memory;
mod page;
mod playback;
mod rows;
mod scrobbling;

pub(in crate::ui::pages) use scrobbling::librefm_callback;

mod services;
mod sheets;
mod store;

pub use credits::Credits;
pub(crate) use interface::synced_ago;
pub use media_quality::MediaQuality;
pub use memory::Memory;
pub use page::SettingsPage;
pub use scrobbling::Scrobbling;

use crate::ui::session;
use gpui_kit::*;
use std::path::PathBuf;

/// In pictures and tests nothing leaves the window: the links that would have been opened are kept here, and the
/// file that is picked is the one put here.
#[cfg(feature = "capture")]
#[derive(Default)]
pub struct Outside {
    pub links: Vec<String>,
    pub file: Option<PathBuf>,
}
#[cfg(feature = "capture")]
impl Global for Outside {}

pub(crate) fn open_link(url: &str, cx: &mut App) {
    #[cfg(feature = "capture")]
    cx.default_global::<Outside>().links.push(url.to_owned());
    #[cfg(not(feature = "capture"))]
    cx.open_url(url);
}

/// The system's own dialog for one file. Nothing happens when it is closed without one.
pub(crate) fn pick_file(cx: &mut App, picked: impl FnOnce(PathBuf, &mut App) + 'static) {
    #[cfg(feature = "capture")]
    if let Some(file) = cx.default_global::<Outside>().file.clone() {
        picked(file, cx);
        return;
    }
    let files = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: None,
    });
    cx.spawn(async move |cx| {
        let answer = files.await;
        cx.update(|cx| match answer {
            Ok(Ok(Some(mut files))) if !files.is_empty() => picked(files.remove(0), cx),
            Ok(Err(error)) => session::fail(error, cx),
            _ => {}
        });
    })
    .detach();
}

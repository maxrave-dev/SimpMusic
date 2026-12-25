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

use serde::Deserialize;

/// What decides which dialog a start of the app opens Home with.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Launch {
    pub open_app_time: i32,
    pub shares_lyrics: bool,
    pub blog_seen: bool,
    pub footguns_starred: bool,
    pub log_in_alert: bool,
}

/// `promos` is the block the remote config carried, as it came; `shown` the app version and the banners it has shown.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Promos {
    pub promos: Option<String>,
    pub shown: Option<String>,
    pub signed_in: bool,
    pub local_tracking: bool,
}

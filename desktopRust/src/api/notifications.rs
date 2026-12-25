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

//! What followed artists have released and the blog has said, and whether the system may show it.

use super::{Client, Request};
use crate::models::analytics::date_time;
use jiff::civil::DateTime;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub id: i64,
    pub channel_id: String,
    pub thumbnail: Option<String>,
    pub name: String,
    pub blog: bool,
    pub link: Option<String>,
    pub description: Option<String>,
    pub releases: Vec<Release>,
    /// When it came, by the clock on the wall.
    #[serde(deserialize_with = "date_time")]
    pub time: DateTime,
}

#[derive(Deserialize)]
pub struct Release {
    pub id: String,
    pub title: String,
    pub artwork: Option<String>,
    pub album: bool,
}

pub fn all(client: &Client) -> Request<Vec<Notice>> {
    client.get("/notifications", &[])
}

/// Whether the user wants no reminder that notifications are switched off for the app.
#[derive(Deserialize)]
pub struct Reminder {
    pub off: bool,
}

pub fn reminder(client: &Client) -> Request<Reminder> {
    client.get("/system-notifications/reminder", &[])
}

pub fn no_reminder(client: &Client) {
    client.play("/system-notifications/reminder-off", ());
}

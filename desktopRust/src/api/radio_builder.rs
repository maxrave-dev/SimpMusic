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

use super::{Client, Request};
use crate::models::radio_builder::{RadioBuilder, Seed};

pub fn page(client: &Client) -> Request<RadioBuilder> {
    client.get("/radio-builder", &[])
}

/// The genres of the songs `ids`.
pub fn genres(client: &Client, ids: &[&str]) -> Request<Vec<Seed>> {
    let query: Vec<_> = ids.iter().map(|id| ("song", *id)).collect();
    client.get("/radio-builder/genres", &query)
}

/// The one radio that all of the seeds and chips make.
pub fn radio<'a>(
    client: &Client,
    seeds: impl Iterator<Item = &'a str>,
    chips: impl Iterator<Item = &'a str>,
) -> Request<Option<String>> {
    let query: Vec<_> = seeds
        .map(|seed| ("seed", seed))
        .chain(chips.map(|chip| ("chip", chip)))
        .collect();
    client.get("/radio-builder/id", &query)
}

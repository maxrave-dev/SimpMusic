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
use std::collections::HashMap;

/// YouTube Music's radio builder. Every label is YouTube's own.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RadioBuilder {
    pub title: String,
    pub tune_label: Option<String>,
    pub tuning_title: Option<String>,
    pub done_label: Option<String>,
    pub seeds: Vec<Seed>,
    pub sections: Vec<Section>,
    /// The artists that come in once the seed with this token is picked.
    pub related: HashMap<String, Vec<Seed>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Seed {
    pub title: String,
    pub thumbnail: Option<String>,
    /// A radio of this one seed, and so its name.
    pub token: String,
    pub kind: SeedKind,
    /// Whose song it is.
    pub subtitle: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum SeedKind {
    Artist,
    Song,
    Genre,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Section {
    pub title: String,
    pub style: Style,
    pub groups: Vec<Group>,
}

/// How a section's choices are drawn.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Style {
    Segmented,
    Circles,
    Chips,
}

/// Choices of which at most one is picked, and always one in a `required` group.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub required: bool,
    pub chips: Vec<Choice>,
    pub initial_chip_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Choice {
    pub label: String,
    pub id: String,
    pub icon: Option<Discovery>,
}

/// The picture a choice of how much is new carries.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Discovery {
    Familiar,
    Blend,
    Discover,
}

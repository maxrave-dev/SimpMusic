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

//! What is picked on the two pages, and what that does to them (RadioBuilderViewModel.kt).

use crate::models::{
    radio_builder::{RadioBuilder, Seed, SeedKind},
    track::Track,
};
use std::{
    collections::{BTreeMap, HashSet},
    hash::{BuildHasher as _, RandomState},
};

/// How many songs of this device's Replay Mix join the grid.
pub(super) const LOCAL_SONGS: usize = 24;

#[derive(Default)]
pub(super) struct Picks {
    pub page: RadioBuilder,
    /// Tokens, in the order they were picked.
    pub seeds: Vec<String>,
    /// The picked choice of each group, groups counted across the sections in the order of the page.
    pub choices: BTreeMap<usize, String>,
}

impl Picks {
    pub fn new(page: RadioBuilder) -> Self {
        let groups = page.sections.iter().flat_map(|section| &section.groups);
        let choices = groups.enumerate().filter_map(|(index, group)| {
            let first = group.initial_chip_id.clone()?;
            Some((index, first))
        });
        Self {
            choices: choices.collect(),
            seeds: Vec::new(),
            page,
        }
    }

    /// Picking an artist brings the related ones in right after it. They stay when it is let go, since some of them
    /// may be picked by then.
    pub fn toggle(&mut self, token: &str) {
        if let Some(index) = self.seeds.iter().position(|seed| seed == token) {
            self.seeds.remove(index);
            return;
        }
        self.seeds.push(token.to_owned());
        let seeds = &mut self.page.seeds;
        let Some(at) = seeds.iter().position(|seed| seed.token == token) else {
            return;
        };
        let related = self.page.related.get(token).into_iter().flatten();
        let related = distinct(related.cloned(), seeds);
        seeds.splice(at + 1..at + 1, related);
    }

    /// A required group always keeps one choice; pressing the picked one of another lets it go.
    pub fn choose(&mut self, group: usize, id: &str, required: bool) {
        if !required && self.choices.get(&group).is_some_and(|picked| picked == id) {
            self.choices.remove(&group);
        } else {
            self.choices.insert(group, id.to_owned());
        }
    }
}

/// Those that are not in `shown`, each once.
fn distinct(seeds: impl Iterator<Item = Seed>, shown: &[Seed]) -> Vec<Seed> {
    let mut seen: HashSet<_> = shown.iter().map(|seed| seed.token.clone()).collect();
    seeds
        .filter(|seed| seen.insert(seed.token.clone()))
        .collect()
}

/// The grid: YouTube's artists, the songs played most on this device and their genres, shuffled together.
pub(super) fn mixed(artists: Vec<Seed>, songs: &[Track], genres: Vec<Seed>) -> Vec<Seed> {
    let songs = songs.iter().take(LOCAL_SONGS).map(|song| Seed {
        title: song.title.clone(),
        thumbnail: song
            .thumbnails
            .as_ref()
            .and_then(|covers| Some(covers.last()?.url.clone())),
        token: format!("RDATv{}", song.video_id),
        kind: SeedKind::Song,
        subtitle: song.artists.as_ref().map(|_| song.artist_names()),
    });
    let mut seeds = distinct(artists.into_iter().chain(songs).chain(genres), &[]);
    let random = RandomState::new();
    for last in (1..seeds.len()).rev() {
        seeds.swap(last, random.hash_one(last) as usize % (last + 1));
    }
    seeds
}

/// Three across a phone's width; a wider page takes as many tiles of 150 as fit.
pub(super) fn columns(width: f32, edge: f32, inset: f32) -> usize {
    if width < 600. {
        3
    } else {
        (((width - edge * 2.) / (150. + inset * 2.)) as usize).max(1)
    }
}

/// The grid ending on a full row: a short last one reads as cut off. What is over goes from the artists, of which
/// there are hundreds, from the end and never one that is picked. Left as it is without enough of those.
pub(super) fn ending_on_full_row<'a>(
    seeds: &'a [Seed],
    columns: usize,
    picked: &[String],
) -> Vec<&'a Seed> {
    let extra = seeds.len() % columns;
    let spare = |seed: &&Seed| seed.kind == SeedKind::Artist && !picked.contains(&seed.token);
    let dropped: HashSet<_> = seeds
        .iter()
        .rev()
        .filter(spare)
        .take(extra)
        .map(|seed| &seed.token)
        .collect();
    let all = seeds.iter();
    if dropped.len() < extra {
        return all.collect();
    }
    all.filter(|seed| !dropped.contains(&seed.token)).collect()
}

#[cfg(test)]
mod tests {
    use super::{Picks, columns, ending_on_full_row, mixed};
    use crate::models::{
        radio_builder::{RadioBuilder, Seed, SeedKind},
        track::Track,
    };
    use serde_json::json;

    fn seed(token: &str, kind: SeedKind) -> Seed {
        Seed {
            title: token.into(),
            thumbnail: None,
            token: token.into(),
            kind,
            subtitle: None,
        }
    }
    fn artists(tokens: &str) -> Vec<Seed> {
        let token = |token| seed(token, SeedKind::Artist);
        tokens.split_whitespace().map(token).collect()
    }
    fn tokens<'a>(seeds: impl IntoIterator<Item = &'a Seed>) -> String {
        let tokens: Vec<_> = seeds.into_iter().map(|seed| seed.token.as_str()).collect();
        tokens.join(" ")
    }

    #[test]
    fn picking_an_artist_brings_its_own_kind_in_after_it() {
        let mut picks = Picks::new(RadioBuilder {
            seeds: artists("a b c"),
            related: [("a".into(), artists("c d e d"))].into(),
            ..RadioBuilder::default()
        });
        picks.toggle("a");
        // Those already there do not come twice.
        assert_eq!(tokens(&picks.page.seeds), "a d e b c");
        picks.toggle("e");
        assert_eq!(picks.seeds, ["a", "e"]);
        picks.toggle("a");
        assert_eq!(tokens(&picks.page.seeds), "a d e b c");
        assert_eq!(picks.seeds, ["e"]);
        picks.toggle("a");
        assert_eq!(tokens(&picks.page.seeds), "a d e b c");
        assert_eq!(picks.seeds, ["e", "a"]);
    }

    #[test]
    fn a_required_group_keeps_a_choice_and_another_lets_go_of_it() {
        let group = |required: bool, first: Option<&str>| {
            json!({"required": required, "initialChipId": first, "chips": [
                {"label": "A", "id": "A", "icon": null}, {"label": "B", "id": "B", "icon": null}
            ]})
        };
        let page: RadioBuilder = serde_json::from_value(json!({
            "title": "", "tuneLabel": null, "tuningTitle": null, "doneLabel": null, "seeds": [], "related": {},
            "sections": [
                {"title": "", "style": "SEGMENTED", "groups": [group(true, Some("A"))]},
                {"title": "", "style": "CHIPS", "groups": [group(false, None), group(false, None)]},
            ],
        }))
        .unwrap();
        let mut picks = Picks::new(page);
        let picked = |picks: &Picks| {
            let picked: Vec<_> = picks
                .choices
                .iter()
                .map(|(at, id)| format!("{at}{id}"))
                .collect();
            picked.join(" ")
        };
        assert_eq!(picked(&picks), "0A");
        picks.choose(0, "A", true);
        picks.choose(2, "B", false);
        picks.choose(1, "A", false);
        // In the order of the page, whatever order they were pressed in: the radio's name needs that.
        assert_eq!(picked(&picks), "0A 1A 2B");
        picks.choose(1, "B", false);
        picks.choose(0, "B", true);
        picks.choose(2, "B", false);
        assert_eq!(picked(&picks), "0B 1B");
    }

    #[test]
    fn the_grid_ends_on_a_full_row() {
        let mut seeds = artists("a b c d");
        seeds.push(seed("song", SeedKind::Song));
        let shown = |columns, picked: &[&str]| {
            let picked: Vec<_> = picked.iter().map(|token| (*token).to_owned()).collect();
            tokens(ending_on_full_row(&seeds, columns, &picked))
        };
        assert_eq!(shown(5, &[]), "a b c d song");
        assert_eq!(shown(3, &[]), "a b song");
        // One that is picked stays, and another goes for it.
        assert_eq!(shown(3, &["d"]), "a d song");
        assert_eq!(shown(3, &["a", "b", "d"]), "a b c d song");
    }

    #[test]
    fn a_wide_page_fits_as_many_tiles_as_it_can() {
        let across = [360., 599., 600., 696., 1196.].map(|width| columns(width, 9., 7.));
        assert_eq!(across, [3, 3, 3, 4, 7]);
    }

    #[test]
    fn songs_and_genres_join_the_artists_once_each() {
        let song = |id: usize| -> Track {
            serde_json::from_value(json!({
                "album": null, "artists": [{"id": null, "name": "A"}, {"id": null, "name": "B"}],
                "duration": null, "durationSeconds": 200, "isAvailable": true, "isExplicit": false,
                "likeStatus": null, "thumbnails": [{"url": "small", "width": 60, "height": 60},
                {"url": "large", "width": 544, "height": 544}], "title": "Song", "videoId": id.to_string(),
                "videoType": null, "category": null, "feedbackTokens": null, "resultType": null, "year": null,
                "views": null,
            }))
            .unwrap()
        };
        let songs: Vec<_> = (0..30).map(song).collect();
        let genres = vec![seed("RDATGpopE", SeedKind::Genre); 2];
        let seeds = mixed(artists("a b"), &songs, genres);
        let count = |kind| seeds.iter().filter(|seed| seed.kind == kind).count();
        assert_eq!(
            [SeedKind::Artist, SeedKind::Song, SeedKind::Genre].map(count),
            [2, 24, 1]
        );
        let first = seeds.iter().find(|seed| seed.token == "RDATv0").unwrap();
        assert_eq!(first.subtitle.as_deref(), Some("A, B"));
        assert_eq!(first.thumbnail.as_deref(), Some("large"));
    }
}

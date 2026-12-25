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

//! The cards of the Wrapped reel (ui/screen/home/wrapped/cards): each one a picture that can leave the app.

mod face;
mod favourites;
mod figures;
mod habits;
mod poster;
mod reel;

pub use reel::{
    ReelFooter, ReelHeader, ReelScrim, ReelSegments, TooEarly, WrappedPoster, floor, stage,
};

use super::share::SharedPicture;
use crate::{
    artwork::Artwork,
    models::wrapped::{WrappedCard, WrappedYear},
    t,
    theme::Theme,
};
use face::Face;
use gpui_kit::*;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

/// How long a cover takes to come up once it is there.
const FADE: f32 = 0.55;

/// When the covers of a card came, so that one that arrives late fades in and one that was there does not.
#[derive(Default)]
pub struct Covers {
    asked: HashSet<String>,
    came: HashMap<String, Instant>,
    moving: bool,
}

impl Covers {
    /// How much of a cover shows by now; None asks for it to be waited for.
    fn shown(&mut self, url: &str, there: bool, now: Instant, still: bool) -> f32 {
        let first = self.asked.insert(url.to_owned());
        if !there {
            return 0.;
        }
        if first || still {
            return 1.;
        }
        let since = *self.came.entry(url.to_owned()).or_insert(now);
        let shown = (now.saturating_duration_since(since).as_secs_f32() / FADE).min(1.);
        self.moving |= shown < 1.;
        shown
    }
    /// Whether the card just drawn has to be drawn again for a cover on its way in.
    pub fn moving(&self) -> bool {
        self.moving
    }
}

/// Draws a card at a size. The last one is its poster alone: the buttons under it are no part of the picture.
pub fn picture(
    card: WrappedCard,
    year: &WrappedYear,
    art: &Entity<Artwork>,
    covers: &mut Covers,
    (width, height): (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> SharedPicture {
    covers.moving = false;
    let theme = Theme::current(cx);
    let mut face = Face::new(theme, art.clone(), covers, (width, height), window, cx);
    face.ground();
    match card {
        WrappedCard::Opening => figures::opening(&mut face, year),
        WrappedCard::Minutes => figures::minutes(&mut face, year),
        WrappedCard::TopTracks => favourites::tracks(&mut face, year),
        WrappedCard::TopArtists => favourites::artists(&mut face, year),
        WrappedCard::TopAlbums => favourites::albums(&mut face, year),
        WrappedCard::Clock => habits::clock(&mut face, year),
        WrappedCard::BiggestDay => figures::biggest_day(&mut face, year),
        WrappedCard::Type => habits::archetype(&mut face, year),
        WrappedCard::Decades => habits::decades(&mut face, year),
        WrappedCard::Share => poster::draw(&mut face, year),
    }
    face.finish()
}

/// `HIEUTHUHAI · 34 plays`
fn credited(artists: &str, plays: i64) -> String {
    let plays = t!(wrapped_plays, crate::i18n::figures::count(plays));
    if artists.trim().is_empty() {
        plays
    } else {
        format!("{artists} · {plays}")
    }
}

/// The year's covers, best first, each once: one sleeve comes in several sizes and under several addresses.
fn sleeves(year: &WrappedYear) -> Vec<String> {
    let tracks = year.tracks.iter().filter_map(|top| top.artwork());
    let albums = year
        .albums
        .iter()
        .filter_map(|top| top.thumbnail.as_deref());
    let artists = year
        .artists
        .iter()
        .filter_map(|top| top.thumbnail.as_deref());
    let mut seen = HashSet::new();
    tracks
        .chain(albums)
        .chain(artists)
        .filter(|url| !url.trim().is_empty() && seen.insert(sleeve_key(url)))
        .map(str::to_owned)
        .collect()
}

fn sleeve_key(url: &str) -> String {
    if let Some((_, rest)) = url.split_once("/vi/")
        && let Some((id, _)) = rest.split_once('/')
        && !id.is_empty()
    {
        return id.to_owned();
    }
    // The size is asked for in the address: `…=w544-h544-l90-rj`.
    let sized = |spec: &str| {
        let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
        let width = digits(spec);
        width > 0
            && spec[width..]
                .strip_prefix("-h")
                .is_some_and(|height| digits(height) > 0)
            && !spec.contains('/')
    };
    match url.rsplit_once("=w") {
        Some((base, spec)) if sized(spec) => base.to_owned(),
        _ => url.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Covers, sleeve_key};
    use std::time::{Duration, Instant};

    #[test]
    fn one_sleeve_is_one_picture_whatever_its_size() {
        let base = "https://lh3.googleusercontent.com/abc-_1";
        assert_eq!(
            sleeve_key(&format!("{base}=w544-h544-l90-rj")),
            sleeve_key(&format!("{base}=w120-h120"))
        );
        assert_eq!(
            sleeve_key("https://i.ytimg.com/vi/4NRXx6U8ABQ/maxresdefault.jpg"),
            sleeve_key("https://i.ytimg.com/vi/4NRXx6U8ABQ/hqdefault.jpg?sqp=1")
        );
        assert_ne!(sleeve_key(&format!("{base}=s120")), base);
        assert_ne!(sleeve_key("https://a/=wide/b"), "https://a/");
    }

    #[test]
    fn a_cover_that_came_late_fades_in() {
        let now = Instant::now();
        let mut covers = Covers::default();
        assert_eq!(covers.shown("here", true, now, false), 1.);
        assert_eq!(covers.shown("late", false, now, false), 0.);
        assert_eq!(covers.shown("late", true, now, false), 0.);
        assert!(covers.moving());
        let half = covers.shown("late", true, now + Duration::from_millis(275), false);
        assert!((half - 0.5).abs() < 0.01);
        assert_eq!(
            covers.shown("late", true, now + Duration::from_millis(600), false),
            1.
        );
    }
}

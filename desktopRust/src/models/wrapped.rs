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

//! One year of listening, worked out once for every card that shows it (WrappedViewModel.kt).

use super::analytics::{Decade, PeriodStats, TopAlbum, TopArtist, TopTrack, artwork};
use super::track::Track;
use jiff::civil::Date;

/// Days of listening before Wrapped says anything at all, and before AI is asked about a taste.
pub const REQUIRED_DAYS: i64 = 30;
/// Below this the decades would speak for a minority of the plays, and their card is left out.
const DATED_AT_LEAST: f32 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct WrappedYear {
    pub year: i16,
    pub stats: PeriodStats,
    /// None when there was no listening a year ago.
    pub previous: Option<PeriodStats>,
    /// Up to five of each, best first.
    pub tracks: Vec<TopTrack>,
    pub artists: Vec<TopArtist>,
    pub albums: Vec<TopAlbum>,
    /// The first artist was the first one last year as well.
    pub two_years_running: bool,
    pub biggest_day: Option<BiggestDay>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BiggestDay {
    pub date: Date,
    pub plays: i64,
    /// The song played most that day, and how often.
    pub song: Option<(Track, i64)>,
}

/// The reel in its running order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WrappedCard {
    Opening,
    Minutes,
    TopTracks,
    TopArtists,
    TopAlbums,
    Clock,
    BiggestDay,
    Type,
    Decades,
    Share,
}

impl WrappedCard {
    /// What it is counted as.
    pub fn name(self) -> &'static str {
        match self {
            Self::Opening => "opening",
            Self::Minutes => "minutes",
            Self::TopTracks => "top_tracks",
            Self::TopArtists => "top_artists",
            Self::TopAlbums => "top_albums",
            Self::Clock => "clock",
            Self::BiggestDay => "biggest_day",
            Self::Type => "type",
            Self::Decades => "decades",
            Self::Share => "share",
        }
    }
}

/// Six hours of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Band {
    Night,
    Morning,
    Afternoon,
    Evening,
}
impl Band {
    pub fn start(self) -> usize {
        self as usize * 6
    }
}

/// One for each axis of the fingerprint, in the axes' own order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Archetype {
    Regular,
    Explorer,
    Omnivore,
    Devotee,
    DeepDiver,
}

/// The first of the largest, so that a tie always falls the same way.
fn first_largest<T: PartialOrd + Copy>(values: impl IntoIterator<Item = T>) -> usize {
    let mut best: Option<(usize, T)> = None;
    for (index, value) in values.into_iter().enumerate() {
        if best.is_none_or(|(_, most)| value > most) {
            best = Some((index, value));
        }
    }
    best.map_or(0, |(index, _)| index)
}

impl WrappedYear {
    pub fn cards(&self) -> Vec<WrappedCard> {
        use WrappedCard::*;
        [
            (Opening, true),
            (Minutes, true),
            (TopTracks, !self.tracks.is_empty()),
            (TopArtists, !self.artists.is_empty()),
            (TopAlbums, !self.albums.is_empty()),
            (Clock, true),
            (BiggestDay, self.biggest_day.is_some()),
            (Type, true),
            (Decades, self.dated_share() >= DATED_AT_LEAST),
            (Share, true),
        ]
        .into_iter()
        .filter_map(|(card, shown)| shown.then_some(card))
        .collect()
    }
    pub fn days_in_year(&self) -> i16 {
        Date::constant(self.year, 1, 1).days_in_year()
    }
    pub fn minutes(&self) -> i64 {
        self.stats.listened_seconds / 60
    }
    pub fn whole_days(&self) -> i64 {
        self.stats.listened_seconds / 86_400
    }
    /// Of all plays, those whose album carries a year.
    pub fn dated_share(&self) -> f32 {
        if self.stats.plays > 0 {
            self.stats.dated_plays as f32 / self.stats.plays as f32
        } else {
            0.
        }
    }
    /// The largest first, each with its share of the dated plays.
    pub fn decades(&self) -> Vec<(Decade, f32)> {
        let all = self.stats.dated_plays.max(1) as f32;
        let mut decades: Vec<_> = self
            .stats
            .decades
            .iter()
            .map(|decade| (*decade, decade.plays as f32 / all))
            .collect();
        decades.sort_by(|a, b| b.1.total_cmp(&a.1));
        decades
    }
    pub fn peak_hour(&self) -> usize {
        first_largest(self.stats.plays_by_hour.iter().copied())
    }
    /// The busiest six hours and their share. Not the six around the peak: one loud hour can stand in a quiet stretch.
    pub fn band(&self) -> (Band, f32) {
        let hours = &self.stats.plays_by_hour;
        let bands = [Band::Night, Band::Morning, Band::Afternoon, Band::Evening];
        let plays = bands.map(|band| hours.iter().skip(band.start()).take(6).sum::<i64>());
        let busiest = first_largest(plays);
        let all: i64 = hours.iter().sum();
        let share = if all > 0 {
            plays[busiest] as f32 / all as f32
        } else {
            0.
        };
        (bands[busiest], share)
    }
    pub fn archetype(&self) -> Archetype {
        [
            Archetype::Regular,
            Archetype::Explorer,
            Archetype::Omnivore,
            Archetype::Devotee,
            Archetype::DeepDiver,
        ][first_largest(self.stats.fingerprint)]
    }
    /// The song the year was spent with, which the reel takes its colours from.
    pub fn top_artwork(&self) -> Option<&str> {
        self.tracks.first().and_then(TopTrack::artwork)
    }
    /// One picture for the way in: a year can be short of any one of them.
    pub fn cover(&self) -> Option<&str> {
        let track = self.tracks.first().map(|top| {
            top.track
                .thumbnails
                .as_ref()
                .and_then(|images| images.last())
                .map(|image| image.url.as_str())
        });
        track
            .flatten()
            .or_else(|| self.albums.first()?.thumbnail.as_deref())
            .or_else(|| self.artists.first()?.thumbnail.as_deref())
            .filter(|url| !url.trim().is_empty())
    }
}

impl BiggestDay {
    pub fn artwork(&self) -> Option<&str> {
        artwork(&self.song.as_ref()?.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Archetype, Band, PeriodStats, WrappedCard, WrappedYear, first_largest};
    use crate::models::analytics::Decade;

    fn year(stats: PeriodStats) -> WrappedYear {
        WrappedYear {
            year: 2028,
            stats,
            previous: None,
            tracks: Vec::new(),
            artists: Vec::new(),
            albums: Vec::new(),
            two_years_running: false,
            biggest_day: None,
        }
    }
    fn hours(plays: &[(usize, i64)]) -> Vec<i64> {
        let mut hours = vec![0; 24];
        for (hour, count) in plays {
            hours[*hour] = *count;
        }
        hours
    }

    #[test]
    fn a_card_the_year_cannot_fill_is_left_out() {
        use WrappedCard::*;
        let mut sparse = year(PeriodStats {
            plays: 10,
            dated_plays: 4,
            ..PeriodStats::default()
        });
        assert_eq!(sparse.cards(), [Opening, Minutes, Clock, Type, Share]);
        sparse.stats.dated_plays = 5;
        assert_eq!(
            sparse.cards(),
            [Opening, Minutes, Clock, Type, Decades, Share]
        );
        assert_eq!(sparse.days_in_year(), 366);
    }

    #[test]
    fn the_band_is_the_busiest_six_hours_and_not_the_peak_s() {
        let clock = year(PeriodStats {
            plays_by_hour: hours(&[(3, 50), (18, 20), (19, 20), (20, 20), (21, 20)]),
            ..PeriodStats::default()
        });
        assert_eq!(clock.peak_hour(), 3);
        let (band, share) = clock.band();
        assert_eq!(band, Band::Evening);
        assert!((share - 80. / 130.).abs() < 1e-6);
        assert_eq!(year(PeriodStats::default()).band(), (Band::Night, 0.));
    }

    #[test]
    fn a_tie_falls_to_the_earlier_archetype() {
        let named = |fingerprint| {
            year(PeriodStats {
                fingerprint,
                ..PeriodStats::default()
            })
            .archetype()
        };
        assert_eq!(named([0.2, 0.9, 0.3, 0.9, 0.1]), Archetype::Explorer);
        assert_eq!(named([0., 0.1, 0.2, 0.3, 0.9]), Archetype::DeepDiver);
        assert_eq!(first_largest([1, 3, 3]), 1);
    }

    #[test]
    fn decades_share_the_dated_plays() {
        let decades = year(PeriodStats {
            plays: 100,
            dated_plays: 40,
            decades: vec![
                Decade {
                    decade: 1990,
                    plays: 10,
                },
                Decade {
                    decade: 2020,
                    plays: 30,
                },
            ],
            ..PeriodStats::default()
        })
        .decades();
        assert_eq!(decades[0].0.decade, 2020);
        assert_eq!([decades[0].1, decades[1].1], [0.75, 0.25]);
    }
}

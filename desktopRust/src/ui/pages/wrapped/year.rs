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

//! What the reel is made of, asked for once (WrappedViewModel.kt).

use crate::{
    api::{self, Client},
    models::wrapped::{BiggestDay, REQUIRED_DAYS, WrappedYear},
};
use anyhow::Result;
use std::future::Future;

pub enum Reel {
    /// The year does not hold enough to say anything true.
    NotEnough {
        active_days: i64,
    },
    Ready(Box<WrappedYear>),
}

const FIVE: Option<&str> = Some("5");
const ONE: Option<&str> = Some("1");

/// Also what Library's Wrapped tab asks to know whether it has a reel to offer.
pub fn year(client: Client, year: i16) -> impl Future<Output = Result<Reel>> {
    let whole = |year: i16| {
        [
            format!("{year}-01-01T00:00:00"),
            format!("{year}-12-31T23:59:59"),
        ]
    };
    async move {
        let this_year = whole(year);
        let stats = api::analytics::period(&client, &this_year).await?;
        if stats.active_days < REQUIRED_DAYS {
            return Ok(Reel::NotEnough {
                active_days: stats.active_days,
            });
        }
        let last_year = whole(year - 1);
        // Asked for together and awaited one by one.
        let previous = api::analytics::period(&client, &last_year);
        let tracks = api::analytics::top_tracks(&client, &this_year, FIVE);
        let artists = api::analytics::top_artists_by_time(&client, &this_year, FIVE);
        let albums = api::analytics::top_albums(&client, &this_year, FIVE);
        let first_then = api::analytics::top_artists_by_time(&client, &last_year, ONE);
        let day = stats.busiest_day.map(|date| {
            let hours = [format!("{date}T00:00:00"), format!("{date}T23:59:59")];
            let song = api::analytics::top_tracks(&client, &hours, ONE);
            (date, song)
        });
        let previous = previous.await?;
        let artists = artists.await?;
        // The first in both years and nothing looser. A row that names nobody leaves a gap before the next.
        let first_then = first_then.await?.into_iter().find(|row| row.position == 0);
        let two_years_running = artists
            .first()
            .zip(first_then)
            .is_some_and(|(now, then)| now.channel_id == then.channel_id);
        let biggest_day = match day {
            Some((date, song)) => {
                let song = song.await?.into_iter().find(|row| row.position == 0);
                Some(BiggestDay {
                    date,
                    plays: stats.busiest_day_plays,
                    song: song.map(|row| (row.track, row.plays)),
                })
            }
            None => None,
        };
        Ok(Reel::Ready(Box::new(WrappedYear {
            year,
            previous: Some(previous).filter(|previous| !previous.is_empty()),
            tracks: tracks.await?,
            albums: albums.await?,
            stats,
            artists,
            two_years_running,
            biggest_day,
        })))
    }
}

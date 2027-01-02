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

//! What stands under an artist's header (ArtistScreen.kt ArtistSections).

use super::Artist;
use crate::{
    components::{
        artist::{ArtistDescription, ArtistSection, LikedSongs, ListenersOwn, YouAndArtist},
        kept::{Keep, kept},
        media_card::{CardKind, MediaCard},
        podcast::listening_time,
        strip::{Strip, StripScroll},
    },
    i18n,
    models::{
        artist::{ArtistPage, Card},
        track::Track,
    },
    t, tn,
    ui::{
        menus::{self, SongMenu},
        nav::{self, Route},
        pages::collection::{end_of_page, picture},
        play, session,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// Cards are drawn this much in from the ends of their row.
const END: f32 = 10.;

/// "5 Jan 2026" (AnalyticsFormat.kt formatChartDay).
fn day(text: &str) -> Option<String> {
    let day: jiff::civil::Date = text.parse().ok()?;
    let month = i18n::month(day.month(), true);
    Some(format!("{} {month} {}", day.day(), day.year()))
}

fn cover(track: &Track) -> Option<&str> {
    Some(track.thumbnails.as_ref()?.last()?.url.as_str())
}

/// To all of something, when YouTube says where that is.
fn more(route: Option<Route>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| match &route {
        Some(route) => nav::open(route.clone(), cx),
        None => session::toast(t!(error), cx),
    }
}

fn strip(id: &'static str, scroll: &StripScroll, cards: Vec<MediaCard>) -> Strip {
    let row = div().px(px(END)).items_center().children(cards);
    Strip::new(id, row, scroll.clone())
}

fn cards(
    shelf: &str,
    kind: CardKind,
    cards: &[Card],
    open: fn(String) -> Route,
    cx: &App,
) -> Vec<MediaCard> {
    cards
        .iter()
        .map(|card| {
            let route = open(card.id.clone());
            let id = SharedString::from(format!("{shelf}-{}", card.id));
            let face = MediaCard::new(id, kind.clone(), card.title.clone())
                .subtitle(card.detail.clone())
                .artwork(picture(card.thumbnail.as_deref(), cx))
                .on_open(move |_, _, cx| nav::open(route.clone(), cx));
            // An artist's picture keeps the size it has everywhere.
            if matches!(kind, CardKind::Artist) {
                face
            } else {
                face.cover(180.)
            }
        })
        .collect()
}

/// A section that keeps what it drew while the page scrolls.
fn section(
    id: &'static str,
    page: &Rc<ArtistPage>,
    moving: bool,
    window: &mut Window,
    cx: &mut App,
    build: impl Fn(&ArtistPage, &mut App) -> Div + 'static,
) -> AnyElement {
    let artwork = session::artwork(cx);
    let keep = Keep {
        artwork: &artwork,
        width: None,
        moving,
    };
    let (made_from, page) = (Rc::as_ptr(page), page.clone());
    let build = move |_: &mut Window, cx: &mut App| build(&page, cx).into_any_element();
    kept(id, keep, made_from, window, cx, build)
}

fn all_of(page: &ArtistPage, singles: bool) -> Option<Route> {
    let id = page.channel_id.as_ref()?;
    Some(Route::MoreAlbums {
        id: format!("MPAD{id}"),
        singles,
    })
}

fn playlist(id: &Option<String>) -> Option<Route> {
    Some(Route::Playlist {
        id: id.clone()?,
        yours: false,
    })
}

impl Artist {
    pub(super) fn sections(&self, tint: Hsla, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(page) = &self.page else {
            return div();
        };
        let moving = self.frame.moving();
        let [singles, albums, videos, featured, related] = self.strips.clone();
        div()
            .w_full()
            .child(self.own(page, cx))
            .when(!page.songs.is_empty(), |d| {
                let route = playlist(&page.songs_id);
                d.child(ArtistSection::with_more(
                    t!(popular),
                    "more-songs",
                    more(route),
                ))
                .children(self.popular(page, window, cx))
            })
            .when(!page.singles.is_empty(), |d| {
                let build = move |page: &ArtistPage, cx: &mut App| {
                    let (kind, route) = (CardKind::Collection, more(all_of(page, true)));
                    let found = cards("single", kind, &page.singles, Route::Album, cx);
                    div()
                        .child(ArtistSection::with_more(t!(singles), "more-singles", route))
                        .child(strip("artist-singles", &singles, found))
                };
                d.child(section("kept-singles", page, moving, window, cx, build))
            })
            .when(!page.albums.is_empty(), |d| {
                let build = move |page: &ArtistPage, cx: &mut App| {
                    let (kind, route) = (CardKind::Collection, more(all_of(page, false)));
                    let found = cards("album", kind, &page.albums, Route::Album, cx);
                    div()
                        .child(ArtistSection::with_more(t!(albums), "more-albums", route))
                        .child(strip("artist-albums", &albums, found))
                };
                d.child(section("kept-albums", page, moving, window, cx, build))
            })
            .when(!page.videos.is_empty(), |d| {
                let build = move |page: &ArtistPage, cx: &mut App| {
                    let route = more(playlist(&page.videos_id));
                    div()
                        .child(ArtistSection::with_more(t!(videos), "more-videos", route))
                        .child(strip("artist-videos", &videos, video_cards(page, cx)))
                };
                d.child(section("kept-videos", page, moving, window, cx, build))
            })
            .when(!page.featured.is_empty(), |d| {
                let build = move |page: &ArtistPage, cx: &mut App| {
                    let open = |id| Route::Playlist { id, yours: false };
                    let kind = CardKind::Collection;
                    let found = cards("featured", kind, &page.featured, open, cx);
                    div()
                        .child(ArtistSection::new(t!(featured_inArtist), 10.))
                        .child(strip("artist-featured", &featured, found))
                };
                d.child(section("kept-featured", page, moving, window, cx, build))
            })
            .when(!page.related.is_empty(), |d| {
                let build = move |page: &ArtistPage, cx: &mut App| {
                    let kind = CardKind::Artist;
                    let found = cards("related", kind, &page.related, Route::Artist, cx);
                    div()
                        .child(ArtistSection::new(t!(related_artists), 10.))
                        .child(strip("artist-related", &related, found))
                };
                d.child(section("kept-related", page, moving, window, cx, build))
            })
            .child(div().h(px(10.)))
            .child(ArtistDescription {
                text: page.description.clone().map(Into::into),
                tint,
                width: self.frame.width(window),
            })
            .child(end_of_page())
    }

    fn own(&self, page: &ArtistPage, cx: &App) -> ListenersOwn {
        let artist = SharedString::from(page.name.clone());
        let liked = (self.yours.liked_songs > 0).then(|| {
            let route = Route::Collection(format!("artist_liked_{}", self.id));
            LikedSongs {
                count: self.yours.liked_songs,
                artist: artist.clone(),
                picture: picture(page.thumbnail.as_deref(), cx),
                open: Box::new(move |_, _, cx| nav::open(route.clone(), cx)),
            }
        });
        let yours = self.yours.listening.as_ref().map(|yours| {
            let first = yours.first_played.as_deref().and_then(day);
            let plays = yours.plays.to_string();
            let time = listening_time(yours.seconds);
            let you = YouAndArtist::new(artist, plays, time, first.map(Into::into));
            let Some(song) = yours.top_song.clone() else {
                return you;
            };
            let plays = yours.top_song_plays;
            let said = tn!(artist_you_top_song_plays, plays, song.title, plays);
            // Its queue goes by the song's own name.
            you.top_song(picture(cover(&song), cx), said, move |_, _, cx| {
                play::radio_from(song.clone(), song.title.clone(), cx);
            })
        });
        ListenersOwn { liked, yours }
    }

    fn popular(
        &self,
        page: &ArtistPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let queue = format!("\"{}\" {}", page.name, t!(popular));
        let playing = session::playing(cx);
        let playing = playing.read(cx).player.as_ref();
        let now = playing.and_then(|player| player.video_id.clone());
        let artwork = session::artwork(cx);
        let rows = page.songs.iter().enumerate();
        rows.map(|(index, track)| {
            let (played, queue) = (track.clone(), queue.clone());
            let options = RowOptions {
                selection: Some(self.frame.selection.clone()),
                play: Some(Rc::new(move |_, cx| {
                    play::radio_from(played.clone(), queue.clone(), cx);
                })),
                ..RowOptions::default()
            };
            let id = SharedString::from(format!("song-{}-{index}", track.video_id));
            let keep = Keep {
                artwork: &artwork,
                width: None,
                moving: self.frame.moving(),
            };
            // The song that is on is marked while it is paused too.
            let on = now.as_ref() == Some(&track.video_id);
            let key = (ElementId::Name(id.clone()), "kept");
            let (made_from, track) = ((track.clone(), on), track.clone());
            kept(key, keep, made_from, window, cx, move |window, cx| {
                song_row(id.clone(), &track, options.clone(), window, cx)
                    .playing(on)
                    .into_any_element()
            })
        })
        .collect()
    }
}

fn video_cards(page: &ArtistPage, cx: &App) -> Vec<MediaCard> {
    let queue = format!("{}{}", page.name, t!(videos));
    page.videos
        .iter()
        .map(|video| {
            let id = SharedString::from(format!("video-{}", video.video_id));
            let (played, queue, asked) = (video.clone(), queue.clone(), video.clone());
            let views = video.views.as_deref().unwrap_or_default();
            MediaCard::new(id, CardKind::Video, video.title.clone())
                .metadata(&video.artist_names(), views)
                .artwork(picture(cover(video), cx))
                .on_open(move |_, _, cx| {
                    play::radio_from(played.clone(), queue.clone(), cx);
                })
                .on_menu(move |_, window, cx| {
                    menus::song(&asked, SongMenu::default(), window, cx);
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::day;

    #[test]
    fn the_first_day_is_written_as_the_charts_write_theirs() {
        assert_eq!(day("2026-01-05").as_deref(), Some("5 Jan 2026"));
        assert_eq!(day("yesterday"), None);
    }
}

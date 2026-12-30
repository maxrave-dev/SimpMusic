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

//! Register a page here; opt in to tab reselection with `on_reselect(cx, handler)` in its entity constructor.

pub mod album;
pub mod analytics;
mod app_log;
pub mod artist;
pub mod browse;
pub mod collection;
pub mod dynamic;
pub mod library;
pub mod local_playlist;
mod login;
pub mod mix_for_you;
pub mod mood;
pub mod more_albums;
mod notifications;
mod oauth;
pub mod playlist;
pub mod podcast;
mod radio_builder;
pub(crate) mod room;
pub mod search;
pub mod settings;
pub mod wrapped;

use super::{
    home::Home,
    nav::Route,
    session::{self, Session},
    video::FullscreenVideo,
};
use crate::{
    artwork::Picture,
    components::{
        scrollbar::Scrollbar,
        states::{EndOfPage, LoadingIndicator, ServerStopped},
    },
    i18n,
    theme::metrics::MINI_PLAYER_CLEARANCE,
};
use album::Album;
use gpui_kit::*;
use playlist::Playlist;
use podcast::Podcast;
use std::{collections::HashMap, rc::Rc};

pub(crate) fn lastfm_callback(link: &str, cx: &mut App) {
    oauth::callback(oauth::Service::Lastfm, link, cx);
}

pub(crate) fn discord_callback(link: &str, cx: &mut App) {
    oauth::callback(oauth::Service::Discord, link, cx);
}

pub(crate) fn librefm_callback(link: &str, cx: &mut App) {
    settings::librefm_callback(link, cx);
}

pub(crate) fn notifications_changed(cx: &mut App) {
    notifications::changed(cx);
}

/// What stands where a page has nothing yet: the spinner, or why there will be nothing.
fn waiting(id: &'static str, cx: &App) -> AnyElement {
    if let Some(reason) = cx.global::<Session>().stopped {
        return ServerStopped(reason).into_any_element();
    }
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(LoadingIndicator::new(id))
        .into_any_element()
}

/// A TopAppBar's height, and so of the empty row a page starts with under one that floats.
const BAR: f32 = 64.;

/// How far a page has gone up under its bar, or out of reach once its first row has: the glow leaves then.
fn scrolled(list: &ListState) -> Pixels {
    let top = list.logical_scroll_top();
    match top.item_ix {
        0 => top.offset_in_item,
        1 => px(BAR) + top.offset_in_item,
        _ => Pixels::MAX,
    }
}

/// Tells a list whose rows start at `lead` what they are now. The row at the top stays there, wherever it is among
/// the new ones, and the next one takes the place of one that is gone.
fn relist<T>(
    list: &ListState,
    lead: usize,
    before: &[T],
    after: &[T],
    same: impl Fn(&T, &T) -> bool,
) {
    let rows = before.iter().zip(after);
    let kept = rows.take_while(|(a, b)| same(a, b)).count();
    let top = list.logical_scroll_top();
    list.splice(lead + kept..lead + before.len(), after.len() - kept);
    let row = top.item_ix.checked_sub(lead).filter(|row| *row >= kept);
    if let Some(row) = row
        && let Some(first) = before.get(row)
    {
        let now = after.iter().position(|it| same(it, first));
        list.scroll_to(ListOffset {
            item_ix: lead + now.unwrap_or(row).min(after.len()),
            ..top
        });
    }
}

/// The credit every page ends with.
fn end_of_page() -> EndOfPage {
    EndOfPage::with_credit(i18n::year(), env!("SIMPMUSIC_VERSION"))
}

/// A page's scrollbar, clear of its bar and of the player over it.
fn scrollbar(id: &'static str, top: f32, list: &ListState) -> Div {
    div()
        .absolute()
        .top(px(top))
        .bottom(px(MINI_PLAYER_CLEARANCE))
        .right_0()
        .w(px(4.))
        .child(Scrollbar::vertical(id, list.clone()))
}

pub(super) fn picture(url: Option<&str>, cx: &App) -> Picture {
    url.filter(|url| !url.is_empty())
        .map_or(Picture::None, |url| {
            Picture::Remote(session::artwork(cx), url.to_owned().into())
        })
}

type Reload = Rc<dyn Fn(&mut App)>;
#[derive(Default)]
struct Reloads(HashMap<EntityId, Reload>);
impl Global for Reloads {}

pub fn on_reselect<T: 'static>(cx: &mut Context<T>, handler: fn(&mut T, &mut Context<T>)) {
    let id = cx.entity_id();
    let page = cx.weak_entity();
    cx.default_global::<Reloads>().0.insert(
        id,
        Rc::new(move |cx| {
            let _ = page.update(cx, handler);
        }),
    );
    cx.on_release(move |_, cx| {
        cx.global_mut::<Reloads>().0.remove(&id);
    })
    .detach();
}

pub(crate) fn reload(view: &AnyView, cx: &mut App) {
    if let Some(handler) = cx
        .try_global::<Reloads>()
        .and_then(|hooks| hooks.0.get(&view.entity_id()))
        .cloned()
    {
        handler(cx);
    }
}

#[cfg(feature = "capture")]
type CaptureFactory = dyn Fn(&Route, &mut Window, &mut App) -> Option<AnyView>;
#[cfg(feature = "capture")]
#[derive(Clone)]
struct CapturePages(Rc<CaptureFactory>);
#[cfg(feature = "capture")]
impl Global for CapturePages {}

#[cfg(feature = "capture")]
pub fn register_capture(
    cx: &mut App,
    build: impl Fn(&Route, &mut Window, &mut App) -> Option<AnyView> + 'static,
) {
    cx.set_global(CapturePages(Rc::new(build)));
}

pub fn build(route: &Route, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    // A check's own page stands in for the real one.
    #[cfg(feature = "capture")]
    if let Some(page) = cx
        .try_global::<CapturePages>()
        .cloned()
        .and_then(|factory| (factory.0)(route, window, cx))
    {
        return Some(page);
    }
    match route {
        Route::Home => {
            let session = cx.global::<Session>();
            let (preferences, offline, stopped) = (
                session.preferences_received,
                session.offline,
                session.stopped,
            );
            let artwork = session::artwork(cx);
            let client = session::client(cx);
            Some(
                cx.new(|cx| {
                    let mut home = Home::new(artwork, window, cx);
                    on_reselect(cx, Home::reselected);
                    if let Some(reason) = stopped {
                        home.stop(reason, cx);
                    } else {
                        home.offline_changed(offline, false, cx);
                        if preferences {
                            home.client = client;
                            home.select(None, cx);
                        }
                    }
                    home
                })
                .into(),
            )
        }
        Route::Album(id) => Some(cx.new(|cx| Album::new(id, cx)).into()),
        Route::Playlist { id, yours } => Some(cx.new(|cx| Playlist::new(id, *yours, cx)).into()),
        Route::LocalPlaylist(id) => Some(
            cx.new(|cx| local_playlist::LocalPlaylist::new(*id, cx))
                .into(),
        ),
        Route::Collection(name) => {
            let kind = dynamic::Kind::parse(name)?;
            Some(cx.new(|cx| dynamic::Collection::new(kind, cx)).into())
        }
        Route::Artist(id) => Some(cx.new(|cx| artist::Artist::new(id, cx)).into()),
        Route::Podcast(id) => Some(cx.new(|cx| Podcast::new(id, cx)).into()),
        Route::Search => Some(cx.new(|cx| search::SearchPage::new(window, cx)).into()),
        Route::Library => Some(cx.new(library::LibraryPage::new).into()),
        Route::MixForYou => Some(cx.new(mix_for_you::MixForYou::new).into()),
        Route::Mood(params) => Some(cx.new(|cx| mood::MoodPage::new(params.clone(), cx)).into()),
        Route::Browse { id, params, title } => Some(
            cx.new(|cx| browse::Browse::new(id.clone(), params.clone(), title.clone(), cx))
                .into(),
        ),
        Route::MoreAlbums { id, singles } => Some(
            cx.new(|cx| more_albums::MoreAlbums::new(id.clone(), *singles, cx))
                .into(),
        ),
        Route::Analytics => Some(cx.new(analytics::Analytics::new).into()),
        Route::Wrapped => Some(cx.new(wrapped::Wrapped::new).into()),
        Route::Settings => Some(cx.new(settings::SettingsPage::new).into()),
        Route::Notifications => Some(cx.new(notifications::Notifications::new).into()),
        Route::ListenTogether => Some(cx.new(room::ListenTogether::new).into()),
        Route::ListenTogetherSettings => Some(cx.new(room::Settings::new).into()),
        Route::AgentMemory => Some(cx.new(settings::Memory::new).into()),
        Route::RadioBuilder => Some(cx.new(radio_builder::RadioBuilder::new).into()),
        Route::AppLog => Some(cx.new(app_log::AppLog::new).into()),
        Route::Login => Some(
            cx.new(|cx| login::Login::new(login::Service::YouTube, window, cx))
                .into(),
        ),
        Route::SpotifyLogin => Some(
            cx.new(|cx| login::Login::new(login::Service::Spotify, window, cx))
                .into(),
        ),
        Route::LastfmLogin => Some(
            cx.new(|cx| oauth::SignIn::new(oauth::Service::Lastfm, cx))
                .into(),
        ),
        Route::DiscordLogin => Some(
            cx.new(|cx| oauth::SignIn::new(oauth::Service::Discord, cx))
                .into(),
        ),
        Route::MediaQuality => Some(cx.new(settings::MediaQuality::new).into()),
        Route::Scrobbling => Some(cx.new(settings::Scrobbling::new).into()),
        Route::Credits => Some(cx.new(|_| settings::Credits::default()).into()),
        Route::Fullscreen => Some(cx.new(FullscreenVideo::new).into()),
    }
}

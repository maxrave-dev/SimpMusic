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

//! Every action sheet of the app, in one host the shell draws over everything. The newest sheet is on top.

mod block;
mod cover;
mod downloads;
mod pin;
mod playlist;
mod playlists;
mod selected;
mod simple;
mod sleep;
mod song;
mod wire;

use super::{
    nav::{self, Route},
    selection::Selection,
    session,
};
use crate::{
    api::{
        self, Client, Request,
        menu::{Facts, SleepChoice},
    },
    artwork::{Artwork, Picture},
    components::{
        dialog::{AlertDialog, Dialog, DialogAction},
        sheet::{Sheet, SheetRow},
        toast::COPIED,
    },
    icons::Icon,
    models::{
        player::Sleep,
        speed_dial::{Pin, PinKind},
        track::{Artist, Track},
    },
    t,
    theme::{self, Theme, typography::Role},
};
use gpui_kit::*;
use std::rc::Rc;

pub(crate) mod lyrics;

pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;
pub type Text = Rc<dyn Fn(String, &mut Window, &mut App)>;

#[derive(Clone, Default)]
pub struct SongMenu {
    pub now_playing: bool,
    pub remove: Option<Act>,
    pub library_delete: Option<Act>,
    pub remove_from_cache: Option<Act>,
    pub find_lyrics: Option<Act>,
    pub add_lyrics: Option<Act>,
    pub delete_lyrics: Option<Act>,
    pub queue_row: Option<(i64, WeakEntity<super::player::NowPlaying>)>,
    pub disliked: Option<bool>,
    pub on_leave: Option<Act>,
}
pub fn song(track: &Track, menu: SongMenu, _: &mut Window, cx: &mut App) {
    song::open(track, menu, cx);
}

#[derive(Clone)]
pub struct Extra {
    pub icon: Icon,
    pub label: SharedString,
    pub tint: Option<Hsla>,
    pub act: Act,
}
pub fn selected(selection: &Entity<Selection>, extra: Vec<Extra>, _: &mut Window, cx: &mut App) {
    selected::open(selection.clone(), extra, cx);
}

/// One song shows the lists that hold it already and the YouTube ones too; several go into a local one together.
pub fn add_to_playlist(tracks: Vec<Track>, _: &mut Window, cx: &mut App) {
    playlists::open_for(tracks, cx);
}

/// The songs whose download failed, to ask for again or to let go.
pub fn failed_downloads(_: &mut Window, cx: &mut App) {
    downloads::open(cx);
}

#[derive(Clone, Copy, PartialEq)]
pub enum ShareKind {
    Song,
    Album,
    Playlist,
    Artist,
    Podcast,
}
impl ShareKind {
    fn link(self, id: &str) -> String {
        let id = id.strip_prefix("VL").unwrap_or(id);
        let id = id.strip_prefix("MPSP").unwrap_or(id);
        let path = match self {
            Self::Song => "watch?v=",
            Self::Album | Self::Playlist | Self::Podcast => "playlist?list=",
            Self::Artist => "channel/",
        };
        format!("https://music.youtube.com/{path}{id}")
    }
}
#[derive(Clone)]
pub struct PlaylistMenu {
    pub id: String,
    pub title: SharedString,
    pub author: SharedString,
    pub artwork: Option<SharedString>,
    pub kind: ShareKind,
    pub yours: bool,
    pub save_as: bool,
    pub add_to_queue: Option<Act>,
    pub save_to_local: Option<Act>,
    pub edit_title: Option<Text>,
    /// An album's own id: the one it is shared and played by is that of its songs.
    pub album: Option<String>,
}
impl PlaylistMenu {
    fn pin(&self) -> Pin {
        let (kind, id) = match &self.album {
            Some(album) => (PinKind::Album, album),
            None => (PinKind::Playlist, &self.id),
        };
        let mut pin = Pin::new(kind, id, self.title.to_string())
            .by(&self.author)
            .thumbnail(self.artwork.as_ref().map(|url| url.to_string()));
        // An album without one is shared by its own id.
        pin.playlist_id = (self.album.as_ref())
            .filter(|album| **album != self.id)
            .map(|_| self.id.clone());
        pin
    }
}
pub fn playlist(menu: PlaylistMenu, _: &mut Window, cx: &mut App) {
    playlist::open(menu, cx);
}

#[derive(Clone)]
pub struct LocalPlaylistMenu {
    pub id: i64,
    pub title: SharedString,
    pub artwork: Option<SharedString>,
    pub youtube_id: Option<String>,
    pub edit_title: Text,
    pub edit_artwork: Text,
    pub add_to_queue: Act,
    pub sync: Act,
    pub update: Act,
    pub delete: Act,
}
pub fn local_playlist(menu: LocalPlaylistMenu, _: &mut Window, cx: &mut App) {
    playlist::open_local(menu, cx);
}

/// What a row that pins says.
pub(crate) use pin::label as pin_label;

/// What an album, an artist, a podcast or a playlist of this app has where nothing else of it is at hand.
pub fn item(pin: Pin, _: &mut Window, cx: &mut App) {
    pin::open(pin, cx);
}

/// Lets the user cut a square out of the picture at `path`, and hands over where the cover was saved.
pub fn cover(path: std::path::PathBuf, saved: Text, _: &mut Window, cx: &mut App) {
    cover::open(path, saved, cx);
}

pub fn artists(artists: Vec<Artist>, on_leave: Option<Act>, window: &mut Window, cx: &mut App) {
    if let [artist] = &artists[..] {
        simple::open_artist(artist, on_leave, window, cx);
    } else {
        simple::artists(artists, on_leave, cx);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    CustomOrder,
    NewerFirst,
    OlderFirst,
    Title,
}
pub type Sorted = Rc<dyn Fn(Sort, &mut Window, &mut App)>;
pub fn sort(selected: Sort, changed: Sorted, _: &mut Window, cx: &mut App) {
    simple::sort(selected, changed, cx);
}

pub type Created = Rc<dyn Fn(i64, &mut Window, &mut App)>;
/// Asks for its name, `title` being what stands there first.
pub fn create_playlist(
    title: impl Into<SharedString>,
    created: Option<Created>,
    _: &mut Window,
    cx: &mut App,
) {
    playlist::create(title.into(), created, cx);
}
pub fn create(_: &mut Window, cx: &mut App) {
    simple::create(cx);
}
pub fn help(_: &mut Window, cx: &mut App) {
    simple::help(cx);
}
pub fn sleep_timer(_: &mut Window, cx: &mut App) {
    sleep::open(cx);
}

/// Takes away whatever menu is open, or is about to be.
pub(super) fn clear(cx: &mut App) {
    host(cx).update(cx, Host::clear);
}

pub(in crate::ui) fn sleep_state(cx: &App) -> (Entity<Host>, bool) {
    let host = host(cx);
    let running = host.read(cx).sleep.running();
    (host, running)
}
/// Asks before the sleep timer that is running is stopped.
pub(in crate::ui) fn stop_sleep_question(open: bool, dismiss: Rc<dyn Fn(&mut App)>) -> AlertDialog {
    let (cancel, stop) = (dismiss.clone(), dismiss.clone());
    AlertDialog::new("stop-sleep-question", t!(warning))
        .open(open)
        .role(Role::LabelSmall)
        .text(t!(sleep_timer_warning))
        .on_dismiss(move |_, cx| dismiss(cx))
        .action(DialogAction::new(t!(cancel), move |_, cx| cancel(cx)))
        .action(DialogAction::new(t!(yes), move |_, cx| {
            stop(cx);
            sleep::set(SleepChoice::Off, cx);
        }))
}
/// The timer has run out, and the user has seen that it has.
pub(super) fn end_sleep(cx: &mut App) {
    post(
        |client| api::menu::sleep(client, SleepChoice::Off),
        cx,
        |_| {},
    );
}
pub fn share(url: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(url));
    session::toast(COPIED, cx);
}

struct Menus(Entity<Host>);
impl Global for Menus {}

fn host(cx: &App) -> Entity<Host> {
    cx.global::<Menus>().0.clone()
}

pub(crate) fn install(cx: &mut App) -> Entity<Host> {
    let host = cx.new(|cx| {
        cx.observe(&session::playing(cx), |host: &mut Host, _, cx| {
            if host.layers.iter().any(|layer| layer.open) {
                host.ask(cx);
            }
        })
        .detach();
        Host {
            layers: Vec::new(),
            next: 0,
            facts: Facts::default(),
            sleep: Sleep::default(),
            opening: Task::ready(()),
            asking: Task::ready(()),
        }
    });
    cx.set_global(Menus(host.clone()));
    host
}

/// What stands in a sheet, and what its sheet is like where that is not the usual one.
trait Menu: Render + Sized {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet
    }
}

type Dress = Rc<dyn Fn(Sheet, &App) -> Sheet>;
enum Face {
    Sheet(Dress),
    Dialog,
}

struct Layer {
    id: Me,
    view: AnyView,
    face: Face,
    /// Opened from a page that is dark in every theme.
    over_dark: bool,
    open: bool,
    /// What to do once it has gone.
    then: Option<Act>,
}

/// The sheet a menu stands in.
#[derive(Clone, Copy, PartialEq)]
struct Me(usize);

impl Me {
    fn close(self, cx: &mut App) {
        host(cx).update(cx, |host, cx| host.close(self, None, cx));
    }
    fn close_then(self, then: Act, cx: &mut App) {
        host(cx).update(cx, |host, cx| host.close(self, Some(then), cx));
    }
}

pub(crate) struct Host {
    layers: Vec<Layer>,
    next: usize,
    facts: Facts,
    sleep: Sleep,
    opening: Task<()>,
    asking: Task<()>,
}

impl Host {
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.opening = Task::ready(());
        for layer in &mut self.layers {
            layer.open = false;
        }
        cx.notify();
    }

    pub(crate) fn sleep(&mut self, sleep: Sleep, cx: &mut Context<Self>) {
        self.sleep = sleep;
        cx.notify();
    }

    fn push(&mut self, face: Face, view: AnyView, id: Me, over_dark: bool, cx: &mut Context<Self>) {
        self.layers.push(Layer {
            id,
            view,
            face,
            over_dark,
            open: true,
            then: None,
        });
        cx.notify();
    }

    fn show<V: Menu>(
        &mut self,
        over_dark: bool,
        cx: &mut Context<Self>,
        build: impl FnOnce(Me, &mut Context<V>) -> V,
    ) {
        let id = self.id();
        let view = cx.new(|cx| build(id, cx));
        let dress = {
            let view = view.clone();
            Rc::new(move |sheet, cx: &App| view.read(cx).dress(sheet, cx))
        };
        self.push(Face::Sheet(dress), view.into(), id, over_dark, cx);
    }

    fn id(&mut self) -> Me {
        self.next += 1;
        Me(self.next)
    }

    fn close(&mut self, id: Me, then: Option<Act>, cx: &mut Context<Self>) {
        if let Some(layer) = self.layers.iter_mut().find(|layer| layer.id == id) {
            layer.open = false;
            if then.is_some() {
                layer.then = then;
            }
            cx.notify();
        }
    }

    /// Asks again what playback is like, after something here changed it.
    fn ask(&mut self, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let facts = api::menu::facts(&client);
            self.asking = cx.spawn(async move |host, cx| {
                if let Ok(facts) = facts.await {
                    let _ = host.update(cx, |host, cx| {
                        host.facts = facts;
                        cx.notify();
                    });
                }
            });
        }
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().children(self.layers.iter().map(|layer| {
            let (id, view) = (layer.id, layer.view.clone());
            let theme = Theme::current(cx);
            let theme = if layer.over_dark {
                theme.force_dark().sheet()
            } else {
                theme
            };
            let closed = cx.listener(move |host: &mut Self, (): &(), window, cx| {
                let Some(at) = host.layers.iter().position(|layer| layer.id == id) else {
                    return;
                };
                let layer = host.layers.remove(at);
                cx.notify();
                if let Some(then) = layer.then {
                    window.defer(cx, move |window, cx| then(window, cx));
                }
            });
            let closed = move |window: &mut Window, cx: &mut App| closed(&(), window, cx);
            let key = ("menu", id.0);
            theme::scoped(
                theme,
                match &layer.face {
                    Face::Sheet(dress) => dress(
                        Sheet::new(key)
                            .open(layer.open)
                            .on_dismiss(move |_, cx| id.close(cx))
                            .on_closed(closed)
                            .child(move || view.clone()),
                        cx,
                    )
                    .into_any_element(),
                    Face::Dialog => Dialog::new(key)
                        .open(layer.open)
                        .on_dismiss(move |_, cx| id.close(cx))
                        .on_closed(closed)
                        .child(move || view.clone())
                        .into_any_element(),
                },
            )
        }))
    }
}

/// Puts a sheet on top, in the colours the page under it calls for.
fn show<V: Menu>(cx: &mut App, build: impl FnOnce(Me, &mut Context<V>) -> V) {
    let over_dark = theme::pressed_over_dark(cx);
    host(cx).update(cx, |host, cx| host.show(over_dark, cx, build));
}

fn show_dialog<V: Render>(cx: &mut App, build: impl FnOnce(Me, &mut Context<V>) -> V) {
    let over_dark = theme::pressed_over_dark(cx);
    host(cx).update(cx, |host, cx| {
        let id = host.id();
        let view = cx.new(|cx| build(id, cx));
        host.push(Face::Dialog, view.into(), id, over_dark, cx);
    });
}

fn ask(cx: &mut App) {
    host(cx).update(cx, Host::ask);
}

fn facts(cx: &App) -> Facts {
    host(cx).read(cx).facts.clone()
}

/// Every menu goes, and once they have, the page opens.
fn leave(route: Route, on_leave: Option<Act>, window: &mut Window, cx: &mut App) {
    let go: Act = Rc::new(move |window, cx| {
        if let Some(leave) = &on_leave {
            leave(window, cx);
        }
        nav::open(route.clone(), cx);
    });
    let waiting = host(cx).update(cx, |host, cx| {
        let open = host.layers.iter_mut().filter(|layer| layer.open);
        let mut waiting = false;
        for layer in open {
            layer.open = false;
            layer.then = (!waiting).then(|| go.clone());
            waiting = true;
        }
        cx.notify();
        waiting
    });
    if !waiting {
        go(window, cx);
    }
}

fn client(cx: &mut App) -> Option<Client> {
    let client = session::client(cx);
    if client.is_none() {
        session::toast(t!(unavailable), cx);
    }
    client
}

/// A change goes on whatever becomes of the menu that asked for it.
fn answer<T: 'static>(request: Request<T>, cx: &mut App, done: impl FnOnce(T, &mut App) + 'static) {
    cx.spawn(async move |cx| {
        let answer = request.await;
        cx.update(|cx| match answer {
            Ok(answer) => done(answer, cx),
            Err(error) => session::fail(error, cx),
        });
    })
    .detach();
}

fn post(
    request: impl FnOnce(&Client) -> Request<()>,
    cx: &mut App,
    done: impl FnOnce(&mut App) + 'static,
) {
    post_for(request, cx, |(), cx| done(cx));
}

fn post_for<T: 'static>(
    request: impl FnOnce(&Client) -> Request<T>,
    cx: &mut App,
    done: impl FnOnce(T, &mut App) + 'static,
) {
    if let Some(client) = client(cx) {
        answer(request(&client), cx, done);
    }
}

fn picture(url: Option<&str>, cx: &App) -> Picture {
    url.filter(|url| !url.is_empty())
        .map_or(Picture::None, |url| {
            Picture::Remote(session::artwork(cx), url.to_owned().into())
        })
}

/// A menu that shows pictures says so each time it draws, so that the ones it no longer shows are let go.
fn begin_pictures<V: 'static>(window: &Window, cx: &mut Context<V>) {
    let artwork = session::artwork(cx);
    Artwork::begin(&artwork, window, cx);
}

/// The Add to queue row of every menu that has one.
fn queue_row(cx: &App, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> SheetRow {
    let facts = &host(cx).read(cx).facts;
    SheetRow::new(
        "menu-add-to-queue",
        Icon::QueueMusic,
        facts.add_to_queue_label(),
    )
    .on_click(click)
}

/// "Share as image": the picture's own sheet comes up as the menu goes.
fn share_image(
    me: Me,
    kind: ShareKind,
    title: SharedString,
    by: impl Into<SharedString>,
    artwork: Option<SharedString>,
) -> SheetRow {
    let by = by.into();
    SheetRow::new("menu-share-image", Icon::Photo, t!(share_as_image)).on_click(move |_, _, cx| {
        super::share::item(kind, title.clone(), by.clone(), artwork.clone(), cx);
        me.close(cx);
    })
}

/// EndOfModalBottomSheet, without a navigation bar to clear.
fn end() -> Div {
    div().w_full().h(px(8.)).flex_shrink_0()
}

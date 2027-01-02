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

use super::{
    agent, ai_view, dialogs,
    home::{Home, links},
    menus::{self, Host},
    nav::{self, Navigator, Route},
    notify,
    pet::{PetView, Room},
    player::{self, NowPlaying},
    player_bar::PlayerBar,
    session::{self, Session},
    share,
    sidebar::{Sidebar, WidthChanged},
    songs::{self, LocalChanged, RowsChanged},
    tips::{self, Tips},
    title_bar, usage,
    whats_new::{self, WhatsNew},
    window_bar::WindowBar,
};
use crate::{
    api::{self, Client, Inbox, Message, ServerExit},
    artwork::Artwork,
    components::{capsule, mini_window::edges, open_layers, toast::ToastHost, window_bar},
    effects, i18n,
    icons::Assets,
    last_start,
    models::player::{AiView, Event, Player},
    platform,
    prefs::Preferences,
    server::Server,
    theme::{self, Mode, Theme, metrics::PANEL_RADIUS, motion::Motion},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::{future::ready, sync::Arc};

pub fn run() {
    // Before anything asks for memory.
    #[cfg(target_os = "linux")]
    platform::give_memory_back();
    // Before the check for another one: this start only shows a report.
    if dialogs::crash::shown_here() {
        return;
    }
    // There the terminal says it, and the next change brings the window back.
    if cfg!(not(feature = "hot")) {
        dialogs::crash::install();
    }
    let inbox = Inbox::default();
    let link = platform::link(
        std::env::args_os()
            .skip(1)
            .filter_map(|arg| arg.into_string().ok()),
    );
    // hot.rs is the one that runs, whatever window it has.
    #[cfg(not(feature = "hot"))]
    let Some(_running) = platform::begin(&inbox, link.as_deref()) else {
        return;
    };
    let server = Arc::new(Server::default());
    // It takes longer than the window does.
    server.start(inbox.clone());
    last_start::install();
    let (app, text_system) = theme::application();
    let open = inbox.clone();
    app.on_open_urls(move |urls| open.send(Message::OpenUrls(urls)));
    app.on_reopen(platform::restore);
    inbox.send(Message::OpenUrls(link.into_iter().collect()));
    app.with_assets(Assets).run(move |cx| {
        theme::install(cx, text_system);
        platform::menu::install(cx);
        notify::install(cx);
        let on_quit = server.clone();
        cx.on_app_quit(move |cx| {
            // Saving the queue can take the server a moment; the window need not stay up for it.
            cx.hide();
            platform::leave();
            on_quit.stop();
            ready(())
        })
        .detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1500.), px(892.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some(crate::t!(app_name).into()),
                // The bar over the cards stands where the system's would.
                appears_transparent: true,
                traffic_light_position: Some(point(
                    px(window_bar::LIGHTS.0),
                    px(window_bar::LIGHTS.1),
                )),
            }),
            app_owns_titlebar_drag: true,
            // Below it the bar has no room for its buttons.
            window_min_size: Some(size(px(750.), px(480.))),
            window_decorations: Some(WindowDecorations::Client),
            // With its title bar the window would lose its corners and its shadow there.
            frame_radius: cfg!(not(target_os = "macos")).then(|| px(12.)),
            app_id: Some(platform::APP_ID.into()),
            // The other systems take it from the app's own files.
            icon: cfg!(target_os = "linux").then(|| Arc::new(platform::app_icon(128))),
            ..Default::default()
        };
        #[cfg(feature = "hot")]
        let options = crate::hot::place(options);
        let opening = gpui_kit::open_window(options, cx, {
            let inbox = inbox.clone();
            move |window, cx| {
                #[cfg(feature = "hot")]
                crate::hot::attach(inbox.clone(), window, cx);
                let shell = cx.new(|cx| Shell::new(inbox, window, cx));
                platform::attach(window, cx);
                shell.update(cx, Shell::as_last_time);
                shell
            }
        });
        cx.spawn(async move |cx| match opening.await {
            Ok(_) => cx.update(platform::integrate),
            Err(error) => {
                eprintln!("Couldn't open the SimpMusic window: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

pub struct Shell {
    pub home: Entity<Home>,
    pub sidebar: Entity<Sidebar>,
    pub player: Entity<PlayerBar>,
    bar: Entity<WindowBar>,
    now: Entity<NowPlaying>,
    pet: Entity<PetView>,
    panel_open: bool,
    toast: Entity<ToastHost>,
    menus: Entity<Host>,
    dialogs: Entity<dialogs::Host>,
    whats_new: Entity<WhatsNew>,
    tips: Entity<Tips>,
    client: Option<Client>,
    artwork: Entity<Artwork>,
    language: Option<String>,
    stopped: bool,
    library_generation: u64,
    library_pending: bool,
    library_dirty: bool,
    previous: Option<Player>,
    incoming_urls: Vec<String>,
    /// The last page an AI asked for, until it can be opened.
    incoming_view: Option<AiView>,
    link_preferences: Option<(bool, bool)>,
    _messages: Task<()>,
    _width: Subscription,
    navigator: Entity<Navigator>,
    _navigation: Subscription,
    _page_changed: Subscription,
    _library_changed: [Subscription; 2],
    _now: Subscription,
    _agent: Subscription,
    _appearance: Subscription,
    _title_bar: [Subscription; 3],
    _activation: Subscription,
}

impl Shell {
    pub fn new(inbox: Inbox<Message>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        session::install(cx);
        super::pages::room::install(cx);
        let artwork = session::artwork(cx);
        // Before anything a tip could point at.
        let tips = tips::install(cx);
        let (navigator, home) = nav::install(window, cx);
        let menus = menus::install(cx);
        let agent = agent::install(cx);
        let dialogs = dialogs::install(cx);
        let sidebar = cx.new(|_| Sidebar::new(artwork.clone()));
        let player = cx.new(|_| PlayerBar::new(artwork.clone()));
        let now = player::install(cx);
        let pet = cx.new(|cx| PetView::new(window, cx));
        let whats_new = whats_new::install(window, cx);
        let bar = cx.new(|cx| {
            WindowBar::new(
                home.clone(),
                sidebar.clone(),
                &navigator,
                artwork.clone(),
                window,
                cx,
            )
        });
        let now_changed = cx.observe(&now, |this, now, cx| {
            if this.panel_open != now.read(cx).is_open() {
                this.panel_open = !this.panel_open;
                cx.notify();
            }
        });
        // Its mark stands on the player as well.
        let agent_changed = cx.observe(&agent, |this, _, cx| {
            this.now.update(cx, |_, cx| cx.notify());
            this.pet.update(cx, |_, cx| cx.notify());
        });
        let toast = cx.global::<Session>().toast.clone();
        let appearance = Theme::observe_window(window);
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.check_session(cx);
                // Back from the system's settings is when notifications may have been allowed.
                notify::check(false, cx);
            }
        });
        let width = cx.subscribe(&sidebar, |_, _, _: &WidthChanged, cx| cx.notify());
        let navigation = cx.observe(&navigator, |this, _, cx| {
            this.sidebar.update(cx, |_, cx| cx.notify());
            this.player.update(cx, |_, cx| cx.notify());
            // The video has the whole window, and nothing of the panel is left when it is closed.
            if nav::current(cx) == Route::Fullscreen {
                player::close_panel(cx);
            }
            cx.notify();
        });
        let page_changed = cx.subscribe(&navigator, |this, _, _: &nav::Changed, cx| {
            // Somebody who has gone on since is not to be taken back.
            if cx.global::<Session>().waiting.is_some() {
                cx.global_mut::<Session>().waiting = None;
            }
            this.refresh_library();
            tips::navigated(cx);
            usage::screen(cx);
        });
        // The library lists playlists by how many songs they hold, and counts the songs too.
        let stored = songs::store(cx);
        let library_changed = [
            cx.subscribe(&stored, |this, _, _: &RowsChanged, _| {
                this.refresh_library();
            }),
            cx.subscribe(&stored, |this, _, _: &LocalChanged, _| {
                this.refresh_library();
            }),
        ];
        let messages = cx.spawn(async move |weak, cx| {
            loop {
                let message = inbox.next().await;
                if weak
                    .update(cx, |this, cx| this.receive(message, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            home,
            sidebar,
            player,
            bar,
            now,
            pet,
            panel_open: false,
            toast,
            menus,
            dialogs,
            whats_new,
            tips,
            client: None,
            artwork,
            language: None,
            stopped: false,
            library_generation: 0,
            library_pending: false,
            library_dirty: false,
            previous: None,
            incoming_urls: Vec::new(),
            incoming_view: None,
            link_preferences: None,
            _messages: messages,
            _width: width,
            navigator,
            _navigation: navigation,
            _page_changed: page_changed,
            _library_changed: library_changed,
            _now: now_changed,
            _agent: agent_changed,
            _appearance: appearance,
            _title_bar: title_bar::follow(window, cx),
            _activation: activation,
        }
    }

    /// The look and the library of the last start, until the server has read those of this one.
    fn as_last_time(&mut self, cx: &mut Context<Self>) {
        if let Some(prefs) = last_start::read::<Preferences>(last_start::PREFERENCES) {
            let look = prefs.appearance();
            // Linux says light until its desktop has been asked.
            if !cfg!(target_os = "linux") || look.mode != Mode::System {
                title_bar::set_appearance(look.mode, cx);
                Theme::apply(look, cx.window_appearance(), cx);
            }
            i18n::set_language(&prefs.language, cx);
            platform::language_changed(cx);
        }
        if let Some(library) = last_start::read(last_start::LIBRARY) {
            self.sidebar
                .update(cx, |sidebar, cx| sidebar.replace(library, cx));
        }
    }

    /// Whether YouTube still takes the saved sign-in, asked as the window comes to the front. The server goes on
    /// asking YouTube only until it has had an answer once.
    fn check_session(&self, cx: &mut Context<Self>) {
        if let Some(client) = &self.client {
            let asked = api::accounts::check_session(client);
            cx.spawn(async move |_, _| {
                let _ = asked.await;
            })
            .detach();
        }
    }

    fn refresh_library(&mut self) {
        if self.library_pending {
            self.library_dirty = true;
        } else if let Some(client) = &self.client {
            self.library_generation += 1;
            self.library_pending = true;
            client.library(self.library_generation);
        }
    }

    pub fn receive(&mut self, message: Message, cx: &mut Context<Self>) {
        // Only what the server ended on is still worth hearing.
        if self.stopped
            && !matches!(
                message,
                Message::Crashed(_) | Message::Restore | Message::OpenUrls(_)
            )
        {
            return;
        }
        match message {
            Message::Restore => platform::restore(cx),
            Message::OpenUrls(urls) => {
                self.incoming_urls
                    .extend(urls.into_iter().filter(|url| url.len() <= 8192).take(16));
                if self.incoming_urls.len() > 16 {
                    self.incoming_urls.drain(..self.incoming_urls.len() - 16);
                }
                self.open_urls(cx);
            }
            Message::Ready(client) => {
                let reconnected = self.client.is_some();
                #[cfg(feature = "hot")]
                let reconnected = reconnected || crate::hot::in_place();
                cx.global_mut::<Session>().client = Some(client.clone());
                self.client = Some(client.clone());
                dialogs::crash::connected(client.clone());
                if !reconnected {
                    self.tips.update(cx, Tips::connected);
                    usage::screen(cx);
                    dialogs::look_for_release(cx);
                    notify::check(true, cx);
                }
                if reconnected {
                    self.library_pending = false;
                    self.library_dirty = false;
                    self.now.update(cx, NowPlaying::stopped);
                    // A restored backup brings settings of its own, and a new server tells of none that changed.
                    player::lyrics_settings_changed(cx);
                }
                self.sidebar
                    .update(cx, |this, _| this.client = Some(client.clone()));
                self.player
                    .update(cx, |this, _| this.client = Some(client.clone()));
                self.now.update(cx, NowPlaying::connected);
                self.open_urls(cx);
                platform::server_ready(cx);
                if let Some(work) = cx.global_mut::<Session>().waiting.take() {
                    cx.defer(work);
                }
                self.refresh_library();
                self.check_session(cx);
                songs::changed(cx);
                if self.language.is_some() {
                    for page in nav::homes(cx) {
                        page.update(cx, |home, cx| {
                            home.client = Some(client.clone());
                            home.select(home.mood, cx);
                        });
                    }
                }
            }
            Message::Stopped(reason) => {
                self.stopped = true;
                cx.global_mut::<Session>().stopped = Some(reason);
                self.open_urls(cx);
                self.client = None;
                let session = cx.global_mut::<Session>();
                session.client = None;
                session::playing(cx).update(cx, |playing, cx| {
                    if playing.player.take().is_some() {
                        cx.notify();
                    }
                });
                for page in nav::homes(cx) {
                    page.update(cx, |home, cx| home.stop(reason, cx));
                }
                self.sidebar.update(cx, |this, cx| {
                    this.client = None;
                    this.set_queue(None, cx);
                });
                self.player.update(cx, PlayerBar::stop);
                self.now.update(cx, NowPlaying::stopped);
            }
            Message::Crashed(report) => dialogs::crash::open(report, cx),
            Message::Library(generation, result) => {
                if generation == self.library_generation {
                    self.library_pending = false;
                    if let Ok(library) = result {
                        self.sidebar
                            .update(cx, |this, cx| this.replace(library, cx));
                    }
                    if std::mem::take(&mut self.library_dirty) {
                        self.refresh_library();
                    }
                }
            }
            Message::Event(Event::Preferences(prefs)) => {
                let link_preferences = Some((prefs.local_tracking, prefs.signed_in));
                if self.link_preferences.is_some() && self.link_preferences != link_preferences {
                    // It says which tabs there are.
                    self.refresh_library();
                }
                self.link_preferences = link_preferences;
                let language = i18n::normalize(&prefs.language);
                let language_changed = self.language.as_ref() != Some(&language);
                let pages = nav::homes(cx);
                let mut offline = prefs.downloaded_only;
                for page in &pages {
                    offline |= page.update(cx, |home, cx| {
                        home.offline_changed(prefs.downloaded_only, !language_changed, cx);
                        home.downloaded_only()
                    });
                }
                let session = cx.global_mut::<Session>();
                session.preferences_received = true;
                session.offline = offline;
                player::lyrics_offset_changed(prefs.lyrics_offset_ms, cx);
                player::lyrics_background_changed(
                    prefs.animated_lyrics_background,
                    prefs.lyrics_background_pulse,
                    cx,
                );
                super::mini_window::restore_bounds(&prefs.mini_window_bounds, cx);
                self.pet
                    .update(cx, |pet, cx| pet.chosen(prefs.pet, &prefs.pet_place, cx));
                let relay = self.client.clone().filter(|_| prefs.relay_covers);
                self.artwork.update(cx, |artwork, cx| {
                    artwork.set_relay(relay, cx);
                    artwork.set_network_allowed(!offline, cx);
                });
                title_bar::set_appearance(prefs.appearance().mode, cx);
                Theme::apply(prefs.appearance(), cx.window_appearance(), cx);
                if language_changed {
                    i18n::set_language(&language, cx);
                    platform::language_changed(cx);
                    self.language = Some(language);
                    self.sidebar.update(cx, Sidebar::language_changed);
                    self.player.update(cx, |_, cx| cx.notify());
                    if let Some(client) = self.client.clone() {
                        for page in pages {
                            page.update(cx, |home, cx| {
                                home.client = Some(client.clone());
                                home.language_changed(cx);
                            });
                        }
                    }
                }
                self.open_urls(cx);
                #[cfg(feature = "hot")]
                crate::hot::come_back(cx);
            }
            Message::Event(Event::Restore { link }) => {
                platform::restore(cx);
                self.receive(Message::OpenUrls(link.into_iter().collect()), cx);
            }
            Message::Event(Event::ListenTogether(state)) => super::pages::room::changed(state, cx),
            Message::Event(Event::Notifications) => super::pages::notifications_changed(cx),
            Message::Event(Event::Timeline(timeline)) => {
                self.player
                    .update(cx, |this, cx| this.timeline(timeline, cx));
                self.now
                    .update(cx, |now, cx| now.timeline_changed(timeline, cx));
            }
            Message::Event(Event::Queue(queue)) => {
                self.now.update(cx, |now, cx| now.queue_changed(queue, cx));
            }
            Message::Event(Event::NowPlaying(session)) => {
                self.now
                    .update(cx, |now, cx| now.session_changed(session, cx));
            }
            Message::Event(Event::Outputs(outputs)) => {
                self.now
                    .update(cx, |now, cx| now.outputs_changed(outputs, cx));
            }
            Message::Event(Event::Download(download)) => {
                self.now
                    .update(cx, |now, cx| now.download_changed(download, cx));
            }
            Message::Event(Event::Player(player)) => {
                let prior = self.previous.as_ref();
                if prior.is_some_and(|old| {
                    old.video_id != player.video_id || old.is_liked != player.is_liked
                }) {
                    self.refresh_library();
                }
                if self.previous.as_ref().and_then(|p| p.queue_id.as_ref())
                    != player.queue_id.as_ref()
                {
                    self.sidebar
                        .update(cx, |this, cx| this.set_queue(player.queue_id.clone(), cx));
                }
                self.player
                    .update(cx, |bar, cx| bar.player(player.clone(), cx));
                self.now
                    .update(cx, |now, cx| now.player_changed(player.clone(), cx));
                if self.previous.as_ref() != Some(&player) {
                    self.previous = Some(player.clone());
                    session::playing(cx).update(cx, |playing, cx| {
                        playing.player = Some(player);
                        cx.notify();
                    });
                }
            }
            Message::Event(Event::Songs) => songs::changed(cx),
            Message::Event(Event::Positions) => songs::positions_changed(cx),
            Message::Event(Event::Lyrics) => player::lyrics_settings_changed(cx),
            Message::Event(Event::Local) => songs::local_changed(cx),
            Message::Event(Event::Downloads(status)) => songs::set_downloads(status, cx),
            Message::Event(Event::Sleep(sleep)) => {
                self.menus.update(cx, |host, cx| host.sleep(sleep, cx));
                self.dialogs.update(cx, |host, cx| host.sleep(sleep, cx));
            }
            Message::Event(Event::Account) => {
                self.refresh_library();
                session::account_changed(cx);
            }
            Message::Event(Event::ContentCountry) => {
                for page in nav::homes(cx) {
                    page.update(cx, |home, cx| home.select(home.mood, cx));
                }
            }
            Message::Event(Event::Blocked(blocked)) => {
                for page in nav::homes(cx) {
                    page.update(cx, |home, cx| home.blocked(&blocked, cx));
                }
            }
            Message::Event(Event::SpeedDial) => {
                for page in nav::homes(cx) {
                    page.update(cx, |home, cx| home.speed_dial_changed(cx));
                }
            }
            Message::Event(Event::SessionExpired { expired }) => {
                self.dialogs
                    .update(cx, |host, cx| host.session_expired(expired, cx));
            }
            Message::Event(Event::LoginSync(state)) => {
                self.dialogs
                    .update(cx, |host, cx| host.login_sync(state, cx));
            }
            Message::Event(Event::LibrarySync(state)) => {
                self.dialogs
                    .update(cx, |host, cx| host.library_sync(state, cx));
            }
            Message::Event(Event::PendingLogins(pending)) => {
                self.dialogs.update(cx, |host, cx| host.logins(pending, cx));
            }
            Message::Event(Event::SystemNotification { id, title, message }) => {
                notify::post(id, title, message, cx);
            }
            Message::Event(Event::Toast { kind, detail }) => {
                session::toast(kind.message(detail), cx)
            }
            Message::Event(Event::AiChange {
                caller,
                change,
                count,
                name,
            }) => {
                if let Some(message) = change.message(&caller, count, name.as_deref()) {
                    session::toast(message, cx);
                }
            }
            Message::Event(Event::AiView(view)) => {
                self.incoming_view = Some(view);
                self.open_urls(cx);
            }
            Message::Event(Event::Agent(chat)) => {
                agent::state(cx).update(cx, |agent, cx| agent.changed(*chat, cx));
            }
            Message::Event(Event::AiPreview { preview }) => {
                if preview.as_ref().is_some_and(|it| !it.is_agent) {
                    // Somebody has to see it: the AI app may have the whole screen.
                    platform::restore(cx);
                }
                agent::state(cx).update(cx, |agent, cx| {
                    agent.preview_changed(preview.map(|it| *it), cx);
                });
            }
            Message::Event(Event::LocalOrder { id }) => songs::order_changed(id, cx),
            Message::Event(Event::Artwork) => {
                self.artwork
                    .update(cx, |artwork, cx| artwork.store_changed(cx));
            }
            Message::Collapsed(revision, collapsed, result) => {
                self.sidebar.update(cx, |this, cx| {
                    this.collapse_result(revision, collapsed, result.is_ok(), cx)
                });
                match result {
                    // The next start opens the way it was left.
                    Ok(()) => self.refresh_library(),
                    Err(error) => session::fail(error, cx),
                }
            }
            Message::DownloadedOnly(enabled) => {
                self.artwork
                    .update(cx, |artwork, cx| artwork.set_network_allowed(!enabled, cx));
                cx.global_mut::<Session>().offline = enabled;
                for page in nav::homes(cx) {
                    page.update(cx, |home, cx| home.offline_acknowledged(enabled, cx));
                }
            }
            Message::CommandError(path, detail) => {
                self.player.update(cx, |this, cx| this.failed(path, cx));
                if self.now.update(cx, |now, cx| now.failed(path, cx)) {
                    return;
                }
                if path == "downloaded-only" {
                    for page in nav::homes(cx) {
                        page.update(cx, Home::offline_failed);
                    }
                }
                session::fail(detail, cx);
            }
        }
    }

    fn open_urls(&mut self, cx: &mut Context<Self>) {
        if let Some(ServerExit::Duplicate) = cx.global::<Session>().stopped {
            self.incoming_urls
                .drain(..)
                .for_each(crate::server::hand_over);
        }
        let Some((tracking, signed_in)) = self.link_preferences.filter(|_| self.client.is_some())
        else {
            return;
        };
        if !self.incoming_urls.is_empty() {
            platform::restore(cx);
            session::start(cx);
            for url in self.incoming_urls.drain(..) {
                links::external(&url, tracking, signed_in, cx);
            }
        }
        if let Some(view) = self.incoming_view.take() {
            ai_view::open(view, tracking, cx);
        }
    }
}

/// Notes the first press or turn of the wheel anywhere but in a menu, a sheet or a dialog.
fn watch_start() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, (), window, _| {
            fn begun(phase: DispatchPhase, window: &Window, cx: &mut App) {
                if phase.capture() && open_layers(window, cx) == 0 {
                    session::start(cx);
                }
            }
            window.on_mouse_event(|event: &MouseDownEvent, phase, window, cx| {
                begun(phase, window, cx);
                if phase.capture() {
                    theme::press_window(cx);
                    let (at, page) = (event.position, usage::screen_name(&nav::current(cx)));
                    let layers = open_layers(window, cx);
                    let (active, size) = (window.is_window_active(), window.viewport_size());
                    api::did(format!(
                        "press {:?} at {}x{} of {}x{} on {page}, {layers} layers, window active {active}",
                        event.button,
                        f32::from(at.x).round(),
                        f32::from(at.y).round(),
                        f32::from(size.width),
                        f32::from(size.height),
                    ));
                }
            });
            window.on_key_event(|event: &KeyDownEvent, phase, _, cx| {
                if phase.capture() {
                    let (key, page) = (&event.keystroke.key, usage::screen_name(&nav::current(cx)));
                    // Not what somebody writes.
                    let key = if key.len() > 1 && key.is_ascii() {
                        key
                    } else {
                        "letter"
                    };
                    api::did(format!("key {key} on {page}"));
                }
            });
            window.on_mouse_event(|_: &ScrollEvent, phase, window, cx| begun(phase, window, cx));
        },
    )
    .absolute()
}

/// The room over the panels, for the bar. In full screen a page that has the whole window needs none.
pub(super) fn panel_top(window: &Window, cx: &App) -> f32 {
    if window.is_fullscreen() && nav::is_fullscreen(cx) {
        8.
    } else {
        window_bar::HEIGHT
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = spring(
            "sidebar-width",
            self.sidebar.read(cx).width(),
            Motion::Default.spring(),
            window,
            cx,
        );
        let whole = f32::from(window.viewport_size().width);
        let alone = nav::is_fullscreen(cx);
        let shown = spring(
            "now-playing-panel",
            if self.panel_open && !alone { 1_f32 } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let now_playing = player::panel_width(whole);
        // All that is left of Now Playing, the capsule in its middle.
        let left = whole - (now_playing * shown).round();
        // The page keeps its place and its corners; what stands beside it goes (App.kt:563).
        let taken = if alone { 16. } else { width + 24. };
        let panel_width = (left - taken).max(0.);
        let page = self
            .navigator
            .update(cx, |nav, cx| nav.panel(panel_width, window, cx));
        let player = div()
            .absolute()
            .size_full()
            .top_0()
            .left_0()
            .style()
            .clone();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let gap = panel_top(window, cx);
        let around = Theme::current(cx).window_bg();
        let corners = || effects::round_over(PANEL_RADIUS, around);
        let whole_view = div().size_full().style().clone();
        let app = div()
            .relative()
            .w(px(left))
            .h_full()
            .flex_shrink_0()
            .child(
                div()
                    .size_full()
                    .p(px(8.))
                    .pt(px(gap))
                    .flex()
                    .gap(px(8.))
                    .when(rtl, |row| row.flex_row_reverse())
                    .children((!alone).then(|| {
                        div()
                            .w(px(width))
                            .h_full()
                            .flex_shrink_0()
                            .relative()
                            .child(self.sidebar.clone().cached(whole_view.clone()))
                            .child(corners())
                    }))
                    .child(page),
            )
            .child(self.player.clone().cached(player.clone()))
            .child(self.player.read(cx).line.over({
                let toast = self.toast.clone();
                let pet = self.pet.clone();
                move |window, cx| {
                    open_layers(window, cx) > 0
                        || toast.read(cx).stands()
                        || player::fullscreen_lyrics(cx).read(cx).stands()
                        || cx.has_active_drag()
                        || pet.read(cx).is_held()
                }
            }));
        // Now Playing is on the other side where reading goes from right to left.
        let from = if rtl { whole - left } else { 0. };
        let capsule = capsule::WIDTH.min(left);
        let beside = from + (left - capsule) / 2.;
        let room = Room {
            width: whole,
            height: window.viewport_size().height.into(),
            top: gap,
            page: from + left,
            capsule: (self.player.read(cx).is_there()).then_some((beside, beside + capsule)),
        };
        let covered = player::fullscreen_lyrics(cx).read(cx).covers();
        self.pet.update(cx, |pet, cx| {
            pet.stands_in(room, !covered && !alone, window, cx);
        });
        // It comes out from under the window's edge, itself standing still.
        let panel = (shown > 0.).then(|| {
            div()
                .id("now-playing-panel")
                .test_support()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .when(rtl, |el| el.left_0().pl(px(8.)))
                        .when(!rtl, |el| el.right_0().pr(px(8.)))
                        .w(px(now_playing))
                        .h_full()
                        .pt(px(gap))
                        .pb(px(8.))
                        .layer_opacity(shown)
                        .child(
                            div()
                                .size_full()
                                .relative()
                                .child(
                                    div()
                                        .size_full()
                                        .overflow_hidden()
                                        .bg(Theme::current(cx).panel_bg())
                                        .child(player::panel(cx)),
                                )
                                .child(corners()),
                        ),
                )
        });
        self.artwork
            .update(cx, |artwork, _| artwork.covered = covered);
        let Size { width, height } = window.viewport_size();
        div()
            .size_full()
            .relative()
            .bg(Theme::current(cx).window_bg())
            .child(watch_start())
            .child(
                // Nothing of it is painted while the lyrics cover it. It is laid out as ever, or all that stands ready in
                // it would be made again with every word that is sung.
                div()
                    .map(|page| match covered {
                        true => page.size_0().overflow_hidden(),
                        false => page.size_full(),
                    })
                    .child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .w(width)
                            .h(height)
                            .child(
                                div()
                                    .size_full()
                                    .flex()
                                    .when(rtl, |row| row.flex_row_reverse())
                                    .child(app)
                                    .children(panel),
                            )
                            .child(self.pet.clone())
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .right_0()
                                    .h(px(gap))
                                    .child(self.bar.clone().cached(whole_view)),
                            ),
                    ),
            )
            .child(player::fullscreen_lyrics(cx))
            .children(player::sheets(cx))
            .child(agent::sheet(cx))
            .child(self.menus.clone().cached(player.clone()))
            .child(share::host(cx).cached(player.clone()))
            .child(self.dialogs.clone().cached(player.clone()))
            .child(self.whats_new.clone().cached(player.clone()))
            .child(self.tips.clone().cached(player.clone()))
            .child(self.toast.clone().cached(player))
            .children({
                // The lyrics are on black whatever the app's theme is.
                let over_lyrics = player::fullscreen_lyrics(cx).read(cx).stands();
                let theme = Theme::current(cx);
                let theme = if over_lyrics {
                    theme.force_dark()
                } else {
                    theme
                };
                theme::within(theme, || {
                    window_bar::buttons(std::rc::Rc::new(platform::close), window, cx)
                })
            })
            // X11 and Wayland leave these to a window that draws its own title bar.
            .when(
                cfg!(target_os = "linux")
                    && matches!(window.window_decorations(), Decorations::Client { .. })
                    && !window.is_fullscreen()
                    && !window.is_maximized(),
                |shell| shell.children(edges("window-edge", true)),
            )
            .children({
                #[cfg(feature = "hot")]
                let edge = Some(crate::hot::edge(cx));
                #[cfg(not(feature = "hot"))]
                let edge = None::<Empty>;
                edge
            })
    }
}

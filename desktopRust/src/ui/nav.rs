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

use super::{home::Home, pages, session};
use crate::{
    effects,
    theme::{Theme, metrics::PANEL_RADIUS, motion::navigation_remaining},
};
use gpui_kit::*;
use std::time::Instant;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "hot", derive(serde::Serialize, serde::Deserialize))]
pub enum Route {
    Home,
    MixForYou,
    Analytics,
    Search,
    Library,
    Playlist {
        id: String,
        yours: bool,
    },
    LocalPlaylist(i64),
    Album(String),
    Artist(String),
    Podcast(String),
    Collection(String),
    MoreAlbums {
        id: String,
        singles: bool,
    },
    Browse {
        id: String,
        params: Option<String>,
        title: Option<String>,
    },
    Mood(String),
    Wrapped,
    RadioBuilder,
    AgentMemory,
    ListenTogether,
    ListenTogetherSettings,
    Notifications,
    Settings,
    MediaQuality,
    Scrobbling,
    Credits,
    AppLog,
    Login,
    SpotifyLogin,
    DiscordLogin,
    LastfmLogin,
    Fullscreen,
}

impl Route {
    pub(crate) fn is_tab(&self) -> bool {
        matches!(
            self,
            Self::Home | Self::MixForYou | Self::Analytics | Self::Search | Self::Library
        )
    }
}

type Entry<T> = (Route, T);
struct Saved<T> {
    tabs: Vec<Route>,
    entries: Vec<Entry<T>>,
}

struct Stack<T> {
    active: Vec<Entry<T>>,
    saved: Vec<Saved<T>>,
    selected: Route,
    /// What Back has left, the nearest last. Only the routes: the pages are let go of and built again.
    ahead: Vec<Route>,
}

#[derive(PartialEq)]
enum Selected {
    Ignored,
    Reload,
    Changed,
}

impl<T> Stack<T> {
    fn new(home: T) -> Self {
        Self {
            active: vec![(Route::Home, home)],
            saved: Vec::new(),
            selected: Route::Home,
            ahead: Vec::new(),
        }
    }

    fn current(&self) -> &Entry<T> {
        self.active.last().unwrap()
    }

    fn push(&mut self, route: Route, page: T) {
        self.ahead.clear();
        self.active.push((route, page));
    }

    /// Goes on to what Back has left, if it can still be built.
    fn forward(&mut self, build: impl FnOnce(&Route) -> Option<T>) -> bool {
        let Some(route) = self.ahead.pop() else {
            return false;
        };
        let page = build(&route);
        let built = page.is_some();
        self.active.extend(page.map(|page| (route, page)));
        built
    }

    fn can_go_back(&self) -> bool {
        self.active.len() > 1
    }

    /// `route` in the place of the page in front, which Back no longer leads to.
    fn replace(&mut self, route: Route, page: T) {
        self.back();
        self.push(route, page);
    }

    fn back(&mut self) -> bool {
        if !self.can_go_back() {
            return false;
        }
        let left = self.active.pop();
        self.ahead.extend(left.map(|(route, _)| route));
        true
    }

    fn saved_for(&self, route: &Route) -> Option<usize> {
        self.saved
            .iter()
            .position(|saved| saved.tabs.contains(route))
    }

    fn select(&mut self, route: Route, build: impl FnOnce() -> Option<T>) -> Selected {
        if !route.is_tab() {
            return Selected::Ignored;
        }
        if self.selected == route {
            return if self.current().0 == route {
                Selected::Reload
            } else if let Some(page) = build() {
                self.push(route, page);
                Selected::Changed
            } else {
                Selected::Ignored
            };
        }

        let cut = self
            .active
            .iter()
            .rposition(|(route, _)| *route == Route::Home)
            .unwrap()
            + 1;
        let first_tab = self
            .active
            .get(cut)
            .map(|(route, _)| route)
            .filter(|route| route.is_tab());
        let page = if route != Route::Home
            && self.saved_for(&route).is_none()
            && first_tab != Some(&route)
        {
            let Some(page) = build() else {
                return Selected::Ignored;
            };
            Some(page)
        } else {
            None
        };
        // Navigation maps the saved suffix to popUpTo(Home) and the first popped destination.
        let mut tabs = Vec::new();
        if self.saved_for(&Route::Home).is_none() {
            tabs.push(Route::Home);
        }
        if let Some(first) = first_tab
            && self.saved_for(first).is_none()
        {
            tabs.push(first.clone());
        }
        let entries = self.active.split_off(cut);
        if !tabs.is_empty() {
            self.saved.push(Saved { tabs, entries });
        }
        self.selected = route.clone();
        self.ahead.clear();
        if let Some(saved) = self.saved_for(&route) {
            self.active.extend(self.saved.remove(saved).entries);
        } else if let Some(page) = page {
            self.push(route, page);
        }
        Selected::Changed
    }
}

struct Navigation {
    window: AnyWindowHandle,
    view: Entity<Navigator>,
}
impl Global for Navigation {}

pub(crate) struct Changed;

pub(crate) struct Navigator {
    stack: Stack<AnyView>,
    outgoing: Option<(AnyView, Instant)>,
    _escape: Subscription,
}
impl EventEmitter<Changed> for Navigator {}

pub(crate) fn install(window: &mut Window, cx: &mut App) -> (Entity<Navigator>, Entity<Home>) {
    let root = pages::build(&Route::Home, window, cx).expect("Home is the start destination");
    let home = root.clone().downcast::<Home>().expect("Home view");
    let handle = window.window_handle();
    let escape = cx.observe_keystrokes(move |event, window, cx| {
        if window.window_handle().window_id() == handle.window_id()
            && event.action.is_none()
            && event.keystroke.key == "escape"
            && !super::player::close_fullscreen_lyrics(cx)
            && can_go_back(cx)
        {
            back(cx);
        }
    });
    let view = cx.new(|_| Navigator {
        stack: Stack::new(root),
        outgoing: None,
        _escape: escape,
    });
    cx.set_global(Navigation {
        window: handle,
        view: view.clone(),
    });
    // It was made before there was a navigator to hear.
    home.update(cx, |_, cx| on_shown(cx, Home::come_back));
    (view, home)
}

pub(crate) fn is_current(view: EntityId, cx: &App) -> bool {
    cx.try_global::<Navigation>()
        .is_some_and(|nav| nav.view.read(cx).stack.current().1.entity_id() == view)
}

pub fn current(cx: &App) -> Route {
    cx.try_global::<Navigation>().map_or(Route::Home, |nav| {
        nav.view.read(cx).stack.current().0.clone()
    })
}

pub fn can_go_back(cx: &App) -> bool {
    cx.try_global::<Navigation>()
        .is_some_and(|nav| nav.view.read(cx).stack.can_go_back())
}

pub(crate) fn selected_tab(cx: &App) -> Route {
    cx.try_global::<Navigation>()
        .map_or(Route::Home, |nav| nav.view.read(cx).stack.selected.clone())
}

pub(crate) fn tab_visibility(show_mix: bool, show_analytics: bool, cx: &mut App) {
    let Some(nav) = cx.try_global::<Navigation>().map(|nav| nav.view.clone()) else {
        return;
    };
    let gone = |route: &Route| {
        !show_mix && *route == Route::MixForYou || !show_analytics && *route == Route::Analytics
    };
    if gone(&nav.read(cx).stack.current().0) {
        // Nobody may be left on a page no tab points at any more (App.kt:568).
        return select_tab(Route::Home, cx);
    }
    nav.update(cx, |nav, _| {
        if gone(&nav.stack.selected) {
            nav.stack.selected = Route::Home;
        }
    });
}

pub(crate) fn homes(cx: &App) -> Vec<Entity<Home>> {
    let nav = cx.global::<Navigation>().view.read(cx);
    nav.stack
        .active
        .iter()
        .chain(nav.stack.saved.iter().flat_map(|saved| &saved.entries))
        .filter_map(|(route, view)| {
            (*route == Route::Home)
                .then(|| view.clone().downcast::<Home>().ok())
                .flatten()
        })
        .collect()
}

/// Calls `shown` each time this page comes back to the front.
pub(crate) fn on_shown<T: 'static>(cx: &mut Context<T>, shown: fn(&mut T, &mut Context<T>)) {
    let Some(nav) = cx.try_global::<Navigation>().map(|nav| nav.view.clone()) else {
        return;
    };
    let me = cx.entity_id();
    cx.subscribe(&nav, move |page, nav, _: &Changed, cx| {
        if nav.read(cx).stack.current().1.entity_id() == me {
            shown(page, cx);
        }
    })
    .detach();
}

fn with_window(
    cx: &mut App,
    f: impl FnOnce(&mut Navigator, &mut Window, &mut Context<Navigator>) + 'static,
) {
    let Some(nav) = cx.try_global::<Navigation>() else {
        return;
    };
    let (window, view) = (nav.window, nav.view.clone());
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, cx| {
            view.update(cx, |nav, cx| f(nav, window, cx))
        });
    });
}

/// Calls back whenever another page comes to the front.
pub(crate) fn on_change<T: 'static>(
    cx: &mut Context<T>,
    changed: fn(&mut T, &mut Context<T>),
) -> Option<Subscription> {
    let view = cx.try_global::<Navigation>()?.view.clone();
    Some(cx.subscribe(&view, move |this, _, _: &Changed, cx| changed(this, cx)))
}

/// The reel and the video player take the whole window: nothing of the shell stands beside or over them.
pub(crate) fn is_fullscreen(cx: &App) -> bool {
    matches!(current(cx), Route::Wrapped | Route::Fullscreen)
}

pub fn open(route: Route, cx: &mut App) {
    with_window(cx, move |nav, window, cx| {
        if let Some(page) = pages::build(&route, window, cx) {
            let old = nav.stack.current().1.clone();
            nav.stack.push(route, page);
            nav.changed(old, window, cx);
        }
    });
}

pub(crate) fn replace(route: Route, cx: &mut App) {
    with_window(cx, move |nav, window, cx| {
        if let Some(page) = pages::build(&route, window, cx) {
            let old = nav.stack.current().1.clone();
            nav.stack.replace(route, page);
            nav.changed(old, window, cx);
        }
    });
}

pub fn back(cx: &mut App) {
    with_window(cx, |nav, window, cx| {
        let old = nav.stack.current().1.clone();
        if nav.stack.back() {
            nav.changed(old, window, cx);
        }
    });
}

/// The tab and the pages of the window, for the one that takes its place (hot.rs).
#[cfg(feature = "hot")]
pub(crate) fn kept(cx: &App) -> (Route, Vec<Route>) {
    let stack = &cx.global::<Navigation>().view.read(cx).stack;
    let pages = stack.active.iter().map(|(route, _)| route.clone());
    (stack.selected.clone(), pages.collect())
}

#[cfg(feature = "hot")]
pub(crate) fn come_back(tab: Route, routes: Vec<Route>, cx: &mut App) {
    with_window(cx, move |nav, window, cx| {
        // Home is there from the start.
        for route in routes.into_iter().skip(1) {
            if let Some(page) = pages::build(&route, window, cx) {
                nav.stack.push(route, page);
            }
        }
        nav.stack.selected = tab;
        cx.emit(Changed);
        cx.notify();
    });
}

pub fn can_go_forward(cx: &App) -> bool {
    cx.try_global::<Navigation>()
        .is_some_and(|nav| !nav.view.read(cx).stack.ahead.is_empty())
}

pub fn forward(cx: &mut App) {
    with_window(cx, |nav, window, cx| {
        let old = nav.stack.current().1.clone();
        if nav.stack.forward(|route| pages::build(route, window, cx)) {
            nav.changed(old, window, cx);
        }
    });
}

pub fn select_tab(route: Route, cx: &mut App) {
    with_window(cx, move |nav, window, cx| {
        let old = nav.stack.current().1.clone();
        match nav
            .stack
            .select(route.clone(), || pages::build(&route, window, cx))
        {
            Selected::Ignored => (),
            Selected::Reload => pages::reload(&old, cx),
            Selected::Changed => nav.changed(old, window, cx),
        }
    });
}

/// The page of the tab itself: the tab comes back as it was left, which may be with another page over it.
pub(crate) fn to_tab(route: Route, cx: &mut App) {
    with_window(cx, move |nav, window, cx| {
        let old = nav.stack.current().1.clone();
        // Picked again, a tab opens its page anew over whatever is there.
        for _ in 0..2 {
            if nav.stack.current().0 != route {
                nav.stack
                    .select(route.clone(), || pages::build(&route, window, cx));
            }
        }
        nav.changed(old, window, cx);
    });
}

impl Navigator {
    fn changed(&mut self, old: AnyView, window: &mut Window, cx: &mut Context<Self>) {
        if old != self.stack.current().1 {
            self.left(cx);
            self.outgoing = Some((old, cx.background_executor().now()));
            if cx.reduce_motion() {
                self.left(cx);
            }
            window.blur(cx);
            cx.emit(Changed);
        }
        cx.notify();
    }

    /// The page that slid out is out of sight.
    fn left(&mut self, cx: &mut App) {
        let Some((page, _)) = self.outgoing.take() else {
            return;
        };
        if page == self.stack.current().1 {
            return;
        }
        let mut views = vec![page.entity_id()];
        if let Ok(home) = page.downcast::<Home>() {
            views.extend(home.read(cx).parts());
        }
        session::artwork(cx).update(cx, |art, _| {
            for view in views {
                art.forget(view);
            }
        });
    }

    pub(crate) fn panel(&mut self, width: f32, window: &mut Window, cx: &mut App) -> Div {
        let page = self.stack.current().1.clone();
        let theme = Theme::current(cx);
        let mut panel = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(theme.panel_bg());
        let rounded = |panel: Div| {
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .relative()
                .child(panel)
                .child(effects::round_over(PANEL_RADIUS, theme.window_bg()))
        };
        let style = div().size_full().style().clone();
        if let Some((outgoing, start)) = &self.outgoing {
            let remaining =
                navigation_remaining(cx.background_executor().now().duration_since(*start));
            if remaining < 0.01 && remaining * width <= 1. {
                self.left(cx);
            } else {
                window.request_animation_frame();
                let slide = |child: AnyView, offset: f32, opacity| {
                    effects::group_opacity(child.cached(style.clone()), opacity)
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(offset))
                        .right(px(-offset))
                };
                panel = panel
                    .child(
                        slide(
                            outgoing.clone(),
                            (width * (1. - remaining)).round(),
                            remaining,
                        )
                        .capture_key_down(|event, _, cx| {
                            if event.keystroke.key == "escape" && can_go_back(cx) {
                                back(cx);
                            }
                            cx.stop_propagation();
                        }),
                    )
                    .child(div().absolute().inset_0().occlude());
                return rounded(panel.child(slide(
                    page,
                    (-width * remaining).round(),
                    1. - remaining,
                )));
            }
        }
        rounded(panel.child(page.cached(style)))
    }
}

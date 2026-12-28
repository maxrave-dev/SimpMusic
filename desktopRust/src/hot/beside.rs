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

//! The windows of run.sh --hot beside the app's own: the buttons, what each of them is for, the log and what went
//! wrong.

use super::{ASKED, Code, Edge, LOG, RELOADS, Reload, Spot, edge, folder, tell_edge, tell_server};
use crate::{
    components::{
        Act,
        dev_tools::{
            BigButton, DevBar, DevButton, DevLog, DevNotes, DevTip, Look, Picture, Says, Trouble,
        },
    },
    platform,
};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Context, DisplayId, Entity, Global, Pixels, Point, ScrollHandle,
    SharedString, Subscription, Task, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, size,
};
use std::{env, fs, rc::Rc, time::Duration};

/// Between the window and the bar.
const GAP: f32 = 12.;
/// Left empty round what floats: macOS cuts the corners of every window, rounder than these have them.
const ROOM: f32 = 12.;
const BUTTONS: usize = 5;
/// Which of them starts the server again.
const RESTART: usize = 3;
/// DtSizes.defaultWindowSize
const PAGE: f32 = 512.;
const MOST_LINES: usize = 4096;

#[derive(Default)]
struct Beside {
    main: Option<AnyWindowHandle>,
    bar: Option<AnyWindowHandle>,
    tip: Option<AnyWindowHandle>,
    /// The log and what went wrong, by `Page`. Some without a window while that opens.
    pages: [Option<Option<AnyWindowHandle>>; 2],
    /// The big button, in the same way.
    big: Option<Option<AnyWindowHandle>>,
    /// Another number whenever the pointer goes on or off a button.
    turn: u32,
}
impl Global for Beside {}

#[derive(Clone, Copy)]
enum Page {
    Log,
    Notes,
}

/// Whether it is one of these, which are none of the app's.
pub(crate) fn has(window: &AnyWindowHandle, cx: &App) -> bool {
    cx.try_global::<Beside>().is_some_and(|beside| {
        let pages = beside.pages.iter().copied().flatten().flatten();
        let floating = beside.bar.into_iter().chain(beside.tip);
        let mut all = floating.chain(beside.big.flatten()).chain(pages);
        all.any(|own| own == *window)
    })
}

/// Has the process that stays do something, and says so when that does not hear it.
pub(super) fn ask(what: &str, cx: &mut App) {
    let asked = folder().join(ASKED);
    let _ = fs::write(&asked, what);
    cx.spawn(async move |cx| {
        let timer = cx.background_executor().timer(Duration::from_secs(3));
        timer.await;
        if fs::remove_file(asked).is_ok() {
            let why = Trouble {
                title: "Reload failed",
                message: "run.sh --hot has to be started again".into(),
                details: "What runs behind this window is from before this button, and does not know it.\n\
                    Close the application and run desktopRust/run.sh --hot once more."
                    .into(),
            };
            cx.update(|cx| tell_edge(Reload::Failed(why), cx));
        }
    })
    .detach();
}

/// Where the log and what went wrong stand, for the next window to open them there.
pub(super) fn kept(cx: &mut App) -> [Option<Spot>; 2] {
    let pages = cx.default_global::<Beside>().pages;
    pages.map(|page| {
        page??
            .update(cx, |_, window, cx| {
                let mut spot = Spot::of(window, cx);
                // A new window gets its title bar on top of the height it is given.
                spot.place[3] = window.viewport_size().height.into();
                spot
            })
            .ok()
    })
}

pub(super) fn install(
    main: AnyWindowHandle,
    pages: [Option<Spot>; 2],
    minimized: bool,
    cx: &mut App,
) {
    open_bar(main, minimized, cx);
    for (page, spot) in [Page::Log, Page::Notes].into_iter().zip(pages) {
        if spot.is_some() {
            open(page, spot, cx);
        }
    }
}

// ---- The buttons

struct Bar {
    edge: Entity<Edge>,
    reloads: u32,
    _changes: Subscription,
}

impl Render for Bar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edge = self.edge.read(cx);
        let button = |picture, label, act: fn(&mut App)| DevButton {
            picture,
            label,
            act: Rc::new(move |_, cx| {
                // What it is for was read by whoever presses it.
                hover(None, cx);
                act(cx);
            }),
            look: Look::Plain,
        };
        let errors: Act = Rc::new(|_, cx| {
            hover(None, cx);
            open(Page::Notes, None, cx);
        });
        let mut buttons: [DevButton; BUTTONS] = [
            button(Picture::Sync, "Reload UI", |cx| ask("reload", cx)),
            button(Picture::Delete, "Reset UI", |cx| ask("reset", cx)),
            button(Picture::Log, "Show logs", |cx| open(Page::Log, None, cx)),
            button(Picture::Restart, "Restart the application", |cx| {
                ask("restart", cx);
            }),
            // The end of a window by itself is the end of all of it.
            button(Picture::Close, "Close the application", platform::quit),
        ];
        if stands(&edge.server) {
            buttons[RESTART].look = Look::Under;
        } else if edge.server != Code::Current {
            let restart = button(Picture::Restart, "Restart server", restart_server);
            buttons[RESTART] = DevButton {
                look: Look::Lit,
                ..restart
            };
        }
        let bar = DevBar {
            state: edge.state(cx),
            errors: (!edge.troubles().is_empty()).then_some(errors),
            buttons: buttons.into(),
            reloads: self.reloads,
            hovered: Rc::new(hover),
        };
        div().p(px(ROOM)).child(bar)
    }
}

fn floating(place: Bounds<Pixels>, screen: Option<DisplayId>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(place)),
        display_id: screen,
        kind: WindowKind::PopUp,
        titlebar: None,
        window_decorations: Some(WindowDecorations::Client),
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        focus: false,
        ..Default::default()
    }
}

/// Has `window` stand `at` from the upper left corner of `other` as soon as this update is over.
fn stand(window: AnyWindowHandle, other: &Window, at: Point<Pixels>, joined: bool, cx: &mut App) {
    let moves = window.update(cx, |_, window, _| {
        platform::stand_by(window, other, at, joined)
    });
    if let Ok(Some(moves)) = moves {
        cx.spawn(async move |_| moves()).detach();
    }
}

/// `minimized`: so was the window before.
fn open_bar(main: AnyWindowHandle, minimized: bool, cx: &mut App) {
    let Ok(app) = main.update(cx, |_, window, cx| Spot::of(window, cx)) else {
        return;
    };
    let shape = size(
        px(DevBar::WIDTH + 2. * ROOM),
        px(DevBar::most(BUTTONS) + 2. * ROOM),
    );
    let at = -point(px(DevBar::WIDTH + GAP + ROOM), px(ROOM));
    let place = Bounds::new(app.bounds().origin + at, shape);
    let shared = edge(cx);
    let reloads = env::var(RELOADS).ok().and_then(|count| count.parse().ok());
    let opening = gpui_kit::open_window(floating(place, app.screen()), cx, move |_, cx| {
        cx.new(|cx| Bar {
            _changes: cx.observe(&shared, |_, _, cx| cx.notify()),
            edge: shared,
            reloads: reloads.unwrap_or_default(),
        })
    });
    cx.spawn(async move |cx| {
        let bar = opening.await;
        // A window that belongs to a minimized one does not show on Linux. On macOS that has to come last.
        const FIRST: bool = cfg!(target_os = "linux");
        let minimize = |window: &mut Window| {
            window.minimize_window();
            super::veil(window, false);
        };
        if minimized && (FIRST || bar.is_err()) {
            let _ = main.update(cx, |_, window, _| minimize(window));
        }
        let Ok((bar, _)) = bar else { return };
        let _ = main.update(cx, |_, window, cx| {
            let beside = cx.default_global::<Beside>();
            beside.main = Some(main);
            beside.bar = Some(bar);
            stand(bar, window, at, true, cx);
            edge(cx).update(cx, |_, cx| {
                cx.observe_window_bounds(window, move |_, main, cx| {
                    stand(bar, main, at, true, cx);
                    if let Some(big) = cx.default_global::<Beside>().big.flatten() {
                        stand(big, main, big_at(), true, cx);
                    }
                })
                .detach();
                // Minimized, or back.
                cx.observe_window_visibility(window, |_, _, _, cx| cx.defer(follow_server))
                    .detach();
            });
        });
        cx.update(|cx| {
            let edge = edge(cx);
            cx.observe(&edge, |_, cx| follow_server(cx)).detach();
            follow(cx);
        });
        if minimized && !FIRST {
            let beside = cx.background_executor().timer(Duration::from_millis(50));
            beside.await;
            let _ = main.update(cx, |_, window, _| minimize(window));
        }
    })
    .detach();
}

/// The app's window was closed or is back, or the windows beside it have only just come. macOS sees to all but the last.
pub(crate) fn follow(cx: &mut App) {
    cx.defer(|cx| {
        #[cfg(target_os = "linux")]
        if let Some(bar) = cx.default_global::<Beside>().bar {
            // Its own window is shown on the way, and has to be there before it.
            let _ = bar.update(cx, |_, bar, cx| platform::show_beside(bar, cx));
        }
        follow_server(cx);
    });
}

// ---- The server is not of the code there is

/// Whether that is to be seen at once.
fn stands(server: &Code) -> bool {
    match server {
        Code::Current => false,
        Code::Building => true,
        Code::Changed { away, .. } | Code::Failed { away, .. } => !away,
    }
}

fn restart_server(cx: &mut App) {
    tell_server(Code::Building, cx);
    ask("server", cx);
}

struct Big {
    edge: Entity<Edge>,
    _changes: Subscription,
}
impl Render for Big {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let says = match &self.edge.read(cx).server {
            Code::Current => None,
            Code::Changed { files, .. } => Some(Says::Changed(*files)),
            Code::Building => Some(Says::Building),
            Code::Failed { why, .. } => Some(Says::Failed(why.reason.clone().into())),
        };
        let act: fn(&mut App) = match says {
            Some(Says::Failed(_)) => |cx| open(Page::Notes, None, cx),
            _ => restart_server,
        };
        div().p(px(ROOM)).children(says.map(|says| BigButton {
            says,
            act: Rc::new(move |_, cx| act(cx)),
            put_away: Rc::new(|_, cx| {
                edge(cx).update(cx, |edge, cx| {
                    if let Code::Changed { away, .. } | Code::Failed { away, .. } = &mut edge.server
                    {
                        *away = true;
                    }
                    cx.notify();
                });
                ask("later", cx);
            }),
        }))
    }
}

/// From the upper left corner of the app's window: over the bar, where it leaves room, and the edge of the window.
fn big_at() -> Point<Pixels> {
    let left = -(DevBar::WIDTH + GAP + BigButton::OVER + ROOM);
    point(px(left), px(DevBar::top(RESTART) - ROOM))
}

/// The big button is a window of its own, there for as long as it has something to say.
fn follow_server(cx: &mut App) {
    let wanted = stands(&edge(cx).read(cx).server) && platform::is_shown(cx);
    let &mut Beside { main, big, .. } = cx.default_global::<Beside>();
    let Some(main) = main else { return };
    if let (Some(Some(big)), false) = (big, wanted) {
        cx.default_global::<Beside>().big = None;
        let _ = big.update(cx, |_, window, _| window.remove_window());
    }
    if big.is_some() || !wanted {
        return;
    }
    // Beside a minimized one macOS would show it alone.
    let app = main.update(cx, |_, window, cx| {
        (!platform::is_minimized(window)).then(|| Spot::of(window, cx))
    });
    let Ok(Some(app)) = app else { return };
    cx.default_global::<Beside>().big = Some(None);
    let shape = size(
        px(BigButton::WIDTH + 2. * ROOM),
        px(BigButton::HEIGHT + 2. * ROOM),
    );
    let place = Bounds::new(app.bounds().origin + big_at(), shape);
    let shared = edge(cx);
    let opening = gpui_kit::open_window(floating(place, app.screen()), cx, move |_, cx| {
        cx.new(|cx| Big {
            _changes: cx.observe(&shared, |_, _, cx| cx.notify()),
            edge: shared,
        })
    });
    cx.spawn(async move |cx| {
        let big = opening.await.ok().map(|(big, _)| big);
        if let Some(big) = big {
            let _ = main.update(cx, |_, window, cx| stand(big, window, big_at(), true, cx));
        }
        cx.update(|cx| {
            cx.default_global::<Beside>().big = big.map(Some);
            // It may have been put away while it opened.
            if big.is_some() {
                follow_server(cx);
            }
        });
    })
    .detach();
}

// ---- What a button is for: DtTooltip.kt

struct Tip(&'static str);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p(px(ROOM)).child(DevTip(self.0))
    }
}

/// `over`: the button's name and its lower right corner in the bar. Both windows have the same room round them.
fn hover(over: Option<(&'static str, Point<Pixels>)>, cx: &mut App) {
    fn close(cx: &mut App) {
        if let Some(tip) = cx.default_global::<Beside>().tip.take() {
            let _ = tip.update(cx, |_, window, _| window.remove_window());
        }
    }
    let beside = cx.default_global::<Beside>();
    beside.turn = beside.turn.wrapping_add(1);
    let turn = beside.turn;
    let still = move |cx: &mut App| cx.default_global::<Beside>().turn == turn;
    cx.spawn(async move |cx| {
        let timer = |ms| Duration::from_millis(ms);
        cx.background_executor().timer(timer(100)).await;
        if !cx.update(|cx| {
            let still = still(cx);
            if still {
                close(cx);
            }
            still
        }) {
            return;
        }
        let Some((label, corner)) = over else { return };
        cx.background_executor().timer(timer(400)).await;
        let opening = cx.update(|cx| {
            let bar = cx.default_global::<Beside>().bar.filter(|_| still(cx))?;
            let spot = bar.update(cx, |_, bar, cx| Spot::of(bar, cx)).ok()?;
            let at = corner + point(px(1.), px(1.));
            let place = Bounds::new(spot.bounds().origin + at, size(px(340.), px(72.)));
            let options = floating(place, spot.screen());
            let opening = gpui_kit::open_window(options, cx, move |_, cx| cx.new(|_| Tip(label)));
            Some((bar, at, opening))
        });
        let Some((bar, at, opening)) = opening else {
            return;
        };
        let Ok((tip, _)) = opening.await else { return };
        cx.update(|cx| {
            cx.default_global::<Beside>().tip = Some(tip);
            if !still(cx) {
                return close(cx);
            }
            let _ = bar.update(cx, |_, bar, cx| stand(tip, bar, at, false, cx));
        });
    })
    .detach();
}

// ---- The log and what went wrong

/// The editor may have the focus: a press on the bar does not take it.
fn to_front(window: AnyWindowHandle, cx: &mut App) {
    cx.activate(true);
    let _ = window.update(cx, |_, window, _| window.activate_window());
}

/// Brings it to the front when it is open. With a `spot` it only comes back there after a change, and whatever has the
/// focus keeps it.
fn open(page: Page, spot: Option<Spot>, cx: &mut App) {
    let main = cx.default_global::<Beside>().main;
    let slot = &mut cx.default_global::<Beside>().pages[page as usize];
    if let Some(open) = *slot {
        if let Some(window) = open {
            to_front(window, cx);
        }
        return;
    }
    *slot = Some(None);
    let title = match page {
        Page::Log => "SimpMusic Hot Reload Logs",
        Page::Notes => "SimpMusic Hot Reload Notifications",
    };
    // On the screen the app is on.
    let main = main.and_then(|main| main.update(cx, |_, main, cx| Spot::of(main, cx)).ok());
    let screen = spot.or(main).and_then(Spot::screen);
    let place = match spot {
        Some(spot) => spot.bounds(),
        None => Bounds::centered(screen, size(px(PAGE), px(PAGE)), cx),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(place)),
        display_id: screen,
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            ..Default::default()
        }),
        window_decorations: Some(WindowDecorations::Server),
        app_id: Some(platform::APP_ID.into()),
        focus: spot.is_none(),
        ..Default::default()
    };
    let gone = move |window: &mut Window, cx: &mut App| {
        window.on_window_should_close(cx, move |_, cx| {
            cx.default_global::<Beside>().pages[page as usize] = None;
            true
        });
    };
    let opening = match page {
        Page::Log => {
            let opening = gpui_kit::open_window(options, cx, move |window, cx| {
                gone(window, cx);
                cx.new(LogPage::new)
            });
            cx.spawn(async move |_| opening.await.map(|(window, _)| window))
        }
        Page::Notes => {
            let opening = gpui_kit::open_window(options, cx, move |window, cx| {
                gone(window, cx);
                cx.new(|cx| NotesPage::new(window, cx))
            });
            cx.spawn(async move |_| opening.await.map(|(window, _)| window))
        }
    };
    cx.spawn(async move |cx| {
        let window = opening.await.ok();
        cx.update(|cx| {
            cx.default_global::<Beside>().pages[page as usize] = window.map(Some);
            if let Some(window) = window.filter(|_| spot.is_none()) {
                to_front(window, cx);
            }
        });
    })
    .detach();
}

struct LogPage {
    text: SharedString,
    scroll: ScrollHandle,
    _follows: Task<()>,
}
impl LogPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let follows = cx.spawn(async move |page, cx| {
            let mut seen = None;
            loop {
                let path = folder().join(LOG);
                let length = fs::metadata(&path).ok().map(|about| about.len());
                if length != seen {
                    seen = length;
                    let text = fs::read(path).unwrap_or_default();
                    let text = String::from_utf8_lossy(&text);
                    let from = text.rmatch_indices('\n').nth(MOST_LINES);
                    let from = from.map_or(0, |(at, _)| at + 1);
                    let text = SharedString::from(text[from..].trim_end().to_owned());
                    let shown = page.update(cx, |page: &mut Self, cx| {
                        page.text = text;
                        page.scroll.scroll_to_bottom();
                        cx.notify();
                    });
                    if shown.is_err() {
                        break;
                    }
                }
                let timer = Duration::from_millis(250);
                cx.background_executor().timer(timer).await;
            }
        });
        Self {
            text: SharedString::default(),
            scroll: ScrollHandle::new(),
            _follows: follows,
        }
    }
}
impl Render for LogPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DevLog {
            text: self.text.clone(),
            scroll: self.scroll.clone(),
        }
    }
}

struct NotesPage {
    edge: Entity<Edge>,
    /// How far the details of each are scrolled, once they are shown.
    shown: [Option<ScrollHandle>; 3],
    _changes: Subscription,
}
impl NotesPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let edge = edge(cx);
        let changes = cx.observe_in(&edge, window, |_, edge, window, cx| {
            // Nothing is wrong any more.
            if edge.read(cx).troubles().is_empty() {
                cx.default_global::<Beside>().pages[Page::Notes as usize] = None;
                window.remove_window();
            }
            cx.notify();
        });
        Self {
            edge,
            shown: [None, None, None],
            _changes: changes,
        }
    }
}
impl Render for NotesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notes = self.edge.read(cx).troubles().into_iter();
        let page = cx.entity();
        DevNotes {
            notes: notes.zip(self.shown.iter().cloned()).collect(),
            expand: Rc::new(move |index, cx| {
                page.update(cx, |page, cx| {
                    let shown = &mut page.shown[index];
                    *shown = match shown {
                        Some(_) => None,
                        None => Some(ScrollHandle::new()),
                    };
                    cx.notify();
                });
            }),
        }
    }
}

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

//! The bar over the cards: back and forward, the tabs around the search field, and the account. It is there on every
//! page but those that have the whole window, over which it only holds the window.

use super::{
    agent,
    home::Home,
    menus,
    nav::{self, Navigator, Route},
    pages::{room, search},
    session,
    sidebar::Sidebar,
};
use crate::{
    artwork::Artwork,
    components::{
        badge::LiveRoomDot,
        tip::Tipped,
        window_bar::{self, BarButton, BarTab, PILL_INSET, ROUND},
    },
    icons::Icon,
    t,
    theme::Theme,
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

const GAP: f32 = 8.;
/// The field is this wide where there is room, and gives way to this.
const FIELD: (f32, f32) = (440., 160.);
/// Back and forward; and what stands at the other end.
const ARROWS: f32 = 2. * (40. + PILL_INSET);
const ACCOUNT: f32 = 3. * BUTTON + 2. * PILL_INSET + GAP + ROUND;
const BUTTON: f32 = 40.;

pub(crate) struct WindowBar {
    home: Entity<Home>,
    sidebar: Entity<Sidebar>,
    artwork: Entity<Artwork>,
    field: Entity<search::Field>,
    _changes: [Subscription; 7],
}

impl WindowBar {
    pub(super) fn new(
        home: Entity<Home>,
        sidebar: Entity<Sidebar>,
        navigator: &Entity<Navigator>,
        artwork: Entity<Artwork>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = search::field(window, cx);
        Self {
            _changes: [
                cx.observe(&home, |_, _, cx| cx.notify()),
                cx.observe(&sidebar, |_, _, cx| cx.notify()),
                cx.observe(navigator, |_, _, cx| cx.notify()),
                cx.observe(&field, |_, _, cx| cx.notify()),
                cx.observe_global::<room::Live>(|_, cx| cx.notify()),
                cx.observe(&agent::state(cx), |_, _, cx| cx.notify()),
                // The agent's mark tells whether music plays.
                cx.observe(&session::playing(cx), |_, _, cx| cx.notify()),
            ],
            home,
            sidebar,
            artwork,
            field,
        }
    }
}

/// Where the tabs and the field begin and how wide the field is, in a bar `whole` wide of which `ends` are taken:
/// in the middle of the window, unless there is only room beside it.
fn middle(whole: f32, ends: [f32; 2], tabs: f32) -> (f32, f32) {
    let side = ends[0].max(ends[1]) + GAP;
    let field = whole - 2. * side - tabs;
    if field >= FIELD.1 {
        let field = field.min(FIELD.0);
        return ((whole - tabs - field) / 2., field);
    }
    let field = whole - ends[0] - ends[1] - 2. * GAP - tabs;
    (ends[0] + GAP, field.clamp(0., FIELD.1))
}

impl Render for WindowBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        let root =
            div()
                .size_full()
                .relative()
                .child(window_bar::drag_area("window-bar", window, cx));
        if nav::is_fullscreen(cx) {
            return root;
        }
        let rtl = LayoutDirection::global(cx).is_rtl();
        let active = nav::selected_tab(cx);
        let library = self.sidebar.read(cx).library();
        let (mix, analytics) = (library.show_mix_for_you, library.show_analytics);
        let tab = |id, label, symbol, route: Route| BarTab {
            id,
            label,
            symbol,
            selected: active == route,
            click: Box::new(move |_, _, cx| nav::select_tab(route.clone(), cx)),
        };
        let [left, right] = window_bar::taken(window, cx);
        let (arrows, account) = (left + GAP, right + GAP);
        let (arrows, account) = if rtl {
            (right + GAP, left + GAP)
        } else {
            (arrows, account)
        };
        let mark = agent::mark(cx);
        let taken = ACCOUNT + f32::from(mark.is_some()) * BUTTON;
        let ends = if rtl {
            [account + taken, arrows + ARROWS]
        } else {
            [arrows + ARROWS, account + taken]
        };
        let tabs = (1. + f32::from(mix) + f32::from(analytics)) * (ROUND + GAP);
        let (start, field) = middle(window.viewport_size().width.into(), ends, tabs);
        let group = || {
            div()
                .absolute()
                .top(px((window_bar::HEIGHT - ROUND) / 2.))
                .h(px(ROUND))
                // A press on a button is not one on the bar, which would move the window.
                .occlude()
                .flex()
                .items_center()
                .when(rtl, |row| row.flex_row_reverse())
        };
        let button = |id, label: &'static str, symbol, icon_size, click| BarButton {
            id,
            label: label.into(),
            symbol,
            icon_size,
            glyph: None,
            enabled: true,
            click,
        };
        let shell = &self.field;
        let arrow_pill = window_bar::pill(
            [
                BarButton {
                    enabled: nav::can_go_back(cx),
                    ..button(
                        "window-back",
                        window_bar::BACK,
                        Icon::ArrowBackIosNew,
                        18.,
                        Box::new(|_, _, cx| nav::back(cx)),
                    )
                },
                BarButton {
                    enabled: nav::can_go_forward(cx),
                    ..button(
                        "window-forward",
                        window_bar::FORWARD,
                        Icon::ArrowForwardIos,
                        18.,
                        Box::new(|_, _, cx| nav::forward(cx)),
                    )
                },
            ]
            .map(IntoElement::into_any_element),
            cx,
        );
        let create = button(
            "home-create",
            t!(create),
            Icon::Add,
            26.,
            Box::new(|_, window, cx| menus::create(window, cx)),
        );
        let ink = Theme::current(cx).scheme.on_surface_variant;
        let agent = mark.map(|mark| {
            let button = BarButton {
                glyph: Some(mark.ink(ink).into_any_element()),
                ..button(
                    "home-agent",
                    t!(agent),
                    Icon::Send,
                    24.,
                    Box::new(|_, _, cx| agent::show(false, cx)),
                )
            };
            Tipped::new("home_agent", button).into_any_element()
        });
        let account_pill = window_bar::pill(
            agent.into_iter().chain([
                // The tip points at this button alone.
                Tipped::new(
                    "home_create",
                    div()
                        .relative()
                        .child(create)
                        .when(cx.global::<room::Live>().0, |plus| plus.child(LiveRoomDot)),
                )
                .into_any_element(),
                button(
                    "home-notifications",
                    t!(notification),
                    Icon::Notifications,
                    22.,
                    Box::new(|_, _, cx| nav::open(Route::Notifications, cx)),
                )
                .into_any_element(),
                // Where the agent is switched on, for whom it is off.
                Tipped::new(
                    "home_ai",
                    button(
                        "home-settings",
                        t!(settings),
                        Icon::Settings,
                        22.,
                        Box::new(|_, _, cx| nav::open(Route::Settings, cx)),
                    ),
                )
                .enabled(agent::is_off(cx))
                .into_any_element(),
            ]),
            cx,
        );
        root.child(
            group()
                .when(rtl, |row| row.right(px(arrows)))
                .when(!rtl, |row| row.left(px(arrows)))
                .child(arrow_pill),
        )
        .child(
            group()
                .left(px(start))
                .gap(px(GAP))
                .child(tab("nav-home", t!(home), Icon::Home, Route::Home))
                .child(
                    div()
                        .w(px(field))
                        .flex_shrink_0()
                        .child(shell.update(cx, |field, cx| field.bar(window, cx))),
                )
                .children(
                    mix.then(|| tab("nav-mix", t!(mix_for_you), Icon::Sensors, Route::MixForYou)),
                )
                .children(analytics.then(|| {
                    tab(
                        "nav-analytics",
                        t!(analytics),
                        Icon::AutoGraph,
                        Route::Analytics,
                    )
                })),
        )
        .child(
            group()
                .when(rtl, |row| row.left(px(account)))
                .when(!rtl, |row| row.right(px(account)))
                .gap(px(GAP))
                .child(account_pill)
                .child(self.home.update(cx, |home, cx| home.account(cx))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::middle;

    #[test]
    fn the_field_stands_in_the_middle_and_gives_way_as_the_window_narrows() {
        let ends = [168., 176.];
        // (window, where the tabs begin, the field)
        for (whole, start, field) in [
            (1500., 446., 440.),
            (900., 184., 364.),
            // The middle would leave it less than it can do with.
            (690., 176., 160.),
            (600., 176., 72.),
            (400., 176., 0.),
        ] {
            assert_eq!(middle(whole, ends, 168.), (start, field), "{whole}");
        }
    }
}

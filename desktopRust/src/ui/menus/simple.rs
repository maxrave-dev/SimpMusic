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

//! The sheets of a few rows: which artist, which order, what to create, and playback speed and pitch.

use super::{Act, Me, Menu, Sort, Sorted, ask, end, facts, leave, playlist, post, show};
use crate::{
    api,
    components::{
        menu_parts::{PickRow, SheetGrip, SortRow},
        sheet::{Sheet, SheetHandle, SheetRow},
        sleep_options::SpeedPitch,
        text::Text,
    },
    icons::Icon,
    models::track::Artist,
    t,
    theme::{Theme, typography::Role},
    ui::nav::Route,
};
use gpui_kit::{base::LayoutDirection, *};
use std::rc::Rc;

struct Artists {
    artists: Vec<Artist>,
    on_leave: Option<Act>,
}

pub(super) fn artists(artists: Vec<Artist>, on_leave: Option<Act>, cx: &mut App) {
    show(cx, |_, _| Artists { artists, on_leave });
}

/// Someone credited by name alone has no page.
pub(super) fn open_artist(
    artist: &Artist,
    on_leave: Option<Act>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(id) = artist.id.as_ref().filter(|id| !id.trim().is_empty()) {
        leave(Route::Artist(id.clone()), on_leave, window, cx);
    }
}

impl Menu for Artists {}

impl Render for Artists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("choose-artist")
            .child(SheetGrip::new(60., 5., 5.))
            .children(self.artists.iter().enumerate().map(|(index, artist)| {
                PickRow::artist(
                    ("artist", index),
                    artist.name.clone(),
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        let on_leave = this.on_leave.clone();
                        open_artist(&this.artists[index], on_leave, window, cx);
                    }),
                )
            }))
            .child(end())
    }
}

struct Sorting {
    me: Me,
    selected: Sort,
    changed: Sorted,
}

pub(super) fn sort(selected: Sort, changed: Sorted, cx: &mut App) {
    show(cx, |me, _| Sorting {
        me,
        selected,
        changed,
    });
}

impl Menu for Sorting {}

impl Render for Sorting {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("sort-menu")
            .child(SheetGrip::new(60., 5., 0.))
            .child(
                crate::components::pad_inline(div(), 16., 0., LayoutDirection::global(cx).is_rtl())
                    .pt(px(16.))
                    .pb(px(24.))
                    .child(
                        Text::new(t!(sort_by))
                            .role(Role::LabelSmall)
                            .color(Theme::current(cx).scheme.on_surface_variant),
                    ),
            )
            .child(
                div().px(px(16.)).children(
                    [
                        ("sort-custom", Sort::CustomOrder, t!(custom_order)),
                        ("sort-newer", Sort::NewerFirst, t!(newer_first)),
                        ("sort-older", Sort::OlderFirst, t!(older_first)),
                        ("sort-title", Sort::Title, t!(title)),
                    ]
                    .map(|(id, sort, label)| {
                        SortRow::new(
                            id,
                            label,
                            sort == self.selected,
                            cx.listener(move |this, _, window, cx| {
                                (this.changed)(sort, window, cx);
                                this.me.close(cx);
                            }),
                        )
                    }),
                ),
            )
            .child(end())
    }
}

struct Create {
    me: Me,
}

pub(super) fn create(cx: &mut App) {
    show(cx, |me, _| Create { me });
    ask(cx);
}

impl Menu for Create {
    fn dress(&self, sheet: Sheet, cx: &App) -> Sheet {
        sheet.color(Theme::current(cx).scheme.surface_container_high)
    }
}

impl Render for Create {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |id: &'static str, symbol, title: &'static str, about: &'static str| {
            SheetRow::new(id, symbol, title).subtitle(about)
        };
        let me = self.me;
        div()
            .id("create-menu")
            .child(SheetHandle)
            .child(
                div()
                    .px(px(16.))
                    .py(px(8.))
                    .child(Text::new(t!(create)).role(Role::TitleMedium)),
            )
            .child(
                row(
                    "create-playlist",
                    Icon::PlaylistAdd,
                    t!(local_playlist),
                    t!(create_playlist_description),
                )
                .on_click(move |_, _, cx| {
                    me.close_then(
                        Rc::new(|_, cx| playlist::create(SharedString::default(), None, cx)),
                        cx,
                    )
                }),
            )
            .child(
                row(
                    "create-radio",
                    Icon::Sensors,
                    t!(radio),
                    t!(create_radio_description),
                )
                .on_click(|_, window, cx| leave(Route::RadioBuilder, None, window, cx)),
            )
            .child(
                row(
                    "create-room",
                    Icon::Groups,
                    t!(listen_together),
                    if facts(cx).in_room {
                        t!(create_room_live)
                    } else {
                        t!(create_room_description)
                    },
                )
                .on_click(|_, window, cx| leave(Route::ListenTogether, None, window, cx)),
            )
            .child(end())
            .child(end())
    }
}

struct Help {
    me: Me,
}

pub(super) fn help(cx: &mut App) {
    show(cx, |me, _| Help { me });
}

impl Menu for Help {
    fn dress(&self, sheet: Sheet, cx: &App) -> Sheet {
        sheet.color(Theme::current(cx).scheme.surface_container_high)
    }
}

impl Render for Help {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let me = self.me;
        div()
            .id("help-menu")
            .child(SheetHandle)
            .child(
                div()
                    .px(px(16.))
                    .py(px(8.))
                    .child(Text::new(t!(help_and_feedback)).role(Role::TitleMedium)),
            )
            .children(
                [
                    (
                        "help-discord",
                        Icon::Forum,
                        t!(help_discord),
                        t!(help_discord_description),
                        "https://discord.gg/Rq5tWVM9Hg",
                    ),
                    (
                        "help-report-bug",
                        Icon::BugReport,
                        t!(help_report_bug),
                        t!(help_report_bug_description),
                        "https://github.com/maxrave-dev/SimpMusic/issues",
                    ),
                    (
                        "help-reddit",
                        Icon::Groups,
                        t!(help_reddit),
                        t!(help_reddit_description),
                        "https://www.reddit.com/r/simpmusic_app/",
                    ),
                ]
                .map(|(id, symbol, title, about, address)| {
                    SheetRow::new(id, symbol, title)
                        .subtitle(about)
                        .on_click(move |_, _, cx| {
                            me.close(cx);
                            cx.open_url(address);
                        })
                }),
            )
            .child(end())
            .child(end())
    }
}

struct Speed {
    speed: f32,
    pitch: i32,
}

pub(super) fn speed(cx: &mut App) {
    let facts = facts(cx);
    show(cx, |_, _| Speed {
        speed: facts.speed,
        pitch: facts.pitch,
    });
}

impl Menu for Speed {}

impl Render for Speed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        div()
            .id("speed-menu")
            .px(px(16.))
            .py(px(12.))
            .child(SheetGrip::new(40., 0., 16.))
            .child(SpeedPitch {
                speed: self.speed,
                pitch: self.pitch,
                set: Rc::new(move |speed, pitch, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        (this.speed, this.pitch) = (speed, pitch);
                        cx.notify();
                    });
                    post(|client| api::menu::set_speed(client, speed, pitch), cx, ask);
                }),
            })
            .child(end())
    }
}

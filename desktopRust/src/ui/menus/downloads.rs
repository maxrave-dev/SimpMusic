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

//! The songs whose download failed, each with Retry and Cancel, and both for all of them: FailedDownloadsSheet.

use super::{Me, Menu, begin_pictures, end, picture, post, post_for, show};
use crate::{
    api::{self, Client, Request},
    components::{
        button::{Button, ButtonKind},
        icon_button::IconButton,
        menu_parts::SheetGrip,
        sheet::Sheet,
        text::Text,
    },
    icons::Icon,
    models::{library::Downloading, track::Track},
    t,
    theme::{Theme, metrics::ARTWORK_RADIUS, typography::Role},
    tn,
    ui::{session, songs},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};

/// What is asked for some of the songs.
type Change = fn(&Client, &[String]) -> Request<()>;

struct Failed {
    me: Me,
    tracks: Vec<Track>,
    /// What the card said when the list was read last.
    status: Downloading,
    scroll: ScrollHandle,
    reading: Task<()>,
    _changes: Subscription,
}

/// The sheet comes up once there is something to show in it.
pub(super) fn open(cx: &mut App) {
    post_for(api::collection::failed_downloads, cx, |failed, cx| {
        if failed.songs.is_empty() {
            return;
        }
        show(cx, |me, cx| Failed {
            me,
            tracks: failed.songs,
            status: songs::downloads(cx),
            scroll: ScrollHandle::new(),
            reading: Task::ready(()),
            _changes: cx.observe(&songs::store(cx), |this: &mut Failed, _, cx| {
                let status = songs::downloads(cx);
                if this.status != status {
                    this.status = status;
                    this.read(cx);
                }
            }),
        });
    });
}

impl Failed {
    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let failed = api::collection::failed_downloads(&client);
        self.reading = cx.spawn(async move |this, cx| {
            let Ok(failed) = failed.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if failed.songs.is_empty() {
                    // The last ones stay in the sheet while it slides away.
                    this.me.close(cx);
                } else {
                    this.tracks = failed.songs;
                    cx.notify();
                }
            });
        });
    }

    fn button(
        id: impl Into<ElementId>,
        symbol: Icon,
        label: &'static str,
        ids: Vec<String>,
        change: Change,
        cx: &Context<Self>,
    ) -> IconButton {
        IconButton::new(id, symbol, label)
            .icon_size(22.)
            .color(Theme::current(cx).sheet_colors().content)
            .on_click(Self::send(ids, change, cx))
    }

    fn send(
        ids: Vec<String>,
        change: Change,
        cx: &Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let this = cx.weak_entity();
        move |_, _, cx| {
            let this = this.clone();
            post(
                |client| change(client, &ids),
                cx,
                move |cx| {
                    let _ = this.update(cx, |this, cx| this.read(cx));
                },
            );
        }
    }

    fn row(track: &Track, cx: &Context<Self>) -> Div {
        let colors = Theme::current(cx).sheet_colors();
        let id = ElementId::from(SharedString::from(format!("failed-{}", track.video_id)));
        let covers = track.thumbnails.as_deref().unwrap_or_default();
        let cover = covers.last().map(|cover| cover.url.as_str());
        let artists = track.artist_names();
        let only = vec![track.video_id.clone()];
        div()
            .w_full()
            .h(px(60.))
            .flex_shrink_0()
            .pl(px(20.))
            .pr(px(8.))
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse().pl(px(8.)).pr(px(20.))
            })
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .rounded(px(ARTWORK_RADIUS))
                    .bg(colors.handle)
                    .child(picture(cover, cx).paint((id.clone(), "picture"), ARTWORK_RADIUS)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(14.))
                    .child(
                        Text::new(track.title.clone())
                            .role(Role::LabelSmall)
                            .color(colors.content)
                            .lines(1),
                    )
                    .when(!artists.is_empty(), |el| {
                        el.child(
                            Text::new(artists)
                                .role(Role::BodySmall)
                                .color(colors.subtitle)
                                .lines(1),
                        )
                    }),
            )
            .child(Self::button(
                (id.clone(), "retry"),
                Icon::Refresh,
                t!(retry),
                only.clone(),
                api::collection::retry_failed,
                cx,
            ))
            .child(Self::button(
                (id, "cancel"),
                Icon::Close,
                t!(cancel_download),
                only,
                api::collection::cancel_failed,
                cx,
            ))
    }
}

impl Menu for Failed {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet.scrolls(self.scroll.clone())
    }
}

impl Render for Failed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_pictures(window, cx);
        let count = self.tracks.len();
        let all: Vec<_> = self.tracks.iter().map(|t| t.video_id.clone()).collect();
        let every = |id, symbol, label: &'static str, kind, change| {
            div().flex_1().min_w_0().child(
                Button::new(id, label)
                    .kind(kind)
                    .leading_icon(symbol)
                    .icon_gap(6.)
                    .fill_width()
                    .on_click(Self::send(all.clone(), change, cx)),
            )
        };
        let buttons = div()
            .px(px(20.))
            .py(px(12.))
            .flex()
            .gap(px(10.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(every(
                "failed-retry-all",
                Icon::Refresh,
                t!(retry_all),
                ButtonKind::Tonal,
                api::collection::retry_failed as Change,
            ))
            .child(every(
                "failed-cancel-all",
                Icon::Close,
                t!(cancel_all),
                ButtonKind::Outlined,
                api::collection::cancel_failed as Change,
            ));
        div()
            .id("failed-downloads")
            .child(SheetGrip::new(60., 5., 5.))
            .child(
                div().px(px(20.)).pt(px(10.)).pb(px(6.)).child(
                    Text::new(tn!(downloads_failed, count, count))
                        .role(Role::LabelMedium)
                        .color(Theme::current(cx).sheet_colors().content),
                ),
            )
            // Only the songs scroll: the title and the two buttons stay in the window however many failed.
            .child(
                div()
                    .id("failed-list")
                    .max_h(window.viewport_size().height * 0.6)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(self.tracks.iter().map(|track| Self::row(track, cx))),
            )
            .child(buttons)
            .child(end())
    }
}

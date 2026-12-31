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

//! What to do with the songs picked on a page: SelectedSongsBottomSheet with SongSelectionViewModel's batches.

use super::{Act, Extra, Me, Menu, ask, end, playlists, post, post_for, queue_row, show};
use crate::{
    api::{self, Client, Request, menu::Count},
    components::{menu_parts::SheetGrip, sheet::SheetRow, text::Text},
    icons::Icon,
    t,
    theme::{Theme, typography::Role},
    ui::{selection::Selection, session},
};
use gpui_kit::*;
use std::rc::Rc;

struct Selected {
    me: Me,
    picked: Entity<Selection>,
    /// Counted once: the sheet is still drawn while the selection it acts on is let go.
    count: usize,
    extra: Vec<Extra>,
}

pub(super) fn open(picked: Entity<Selection>, extra: Vec<Extra>, cx: &mut App) {
    let count = picked.read(cx).tracks().len();
    show(cx, |me, _| Selected {
        me,
        picked,
        count,
        extra,
    });
    ask(cx);
}

/// Adds the songs to the queue in the order they were picked, and says so once for all of them.
fn queue(
    add: fn(&Client, &[String]) -> Request<Count>,
    ids: &[String],
    said: &'static str,
    cx: &mut App,
) {
    post_for(
        |client| add(client, ids),
        cx,
        move |queued, cx| {
            session::toast(
                if queued.count > 0 {
                    said
                } else {
                    t!(error_occurred)
                },
                cx,
            );
        },
    );
}

impl Selected {
    /// Closes the sheet, and once it has gone acts on the songs and lets them go.
    fn then(
        &self,
        act: impl Fn(&[String], &mut App) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let (me, picked, act) = (self.me, self.picked.clone(), Rc::new(act));
        let act: Act = Rc::new(move |_, cx| {
            let tracks = picked.read(cx).tracks().to_vec();
            let ids: Vec<_> = tracks.iter().map(|track| track.video_id.clone()).collect();
            let act = Rc::clone(&act);
            post(
                |client| api::menu::store(client, &tracks),
                cx,
                move |cx| act(&ids, cx),
            );
            picked.update(cx, |picked, cx| picked.exit(cx));
        });
        move |_, _, cx| me.close_then(act.clone(), cx)
    }
}

impl Menu for Selected {}

impl Render for Selected {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (me, picked) = (self.me, self.picked.clone());
        div()
            .id("selected-songs")
            .child(SheetGrip::new(60., 5., 5.))
            .child(
                div().px(px(20.)).py(px(12.)).child(
                    Text::new(t!(n_songs_selected, self.count))
                        .role(Role::BodySmall)
                        .color(Theme::current(cx).sheet_colors().subtitle),
                ),
            )
            .child(
                SheetRow::new("menu-play-next", Icon::SkipNext, t!(play_next)).on_click(
                    self.then(|ids, cx| queue(api::menu::play_next, ids, t!(play_next), cx)),
                ),
            )
            .child(queue_row(
                cx,
                self.then(|ids, cx| queue(api::menu::add_to_queue, ids, t!(added_to_queue), cx)),
            ))
            .child(
                SheetRow::new(
                    "menu-add-to-playlist",
                    Icon::PlaylistAdd,
                    t!(add_to_a_playlist),
                )
                .on_click(move |_, _, cx| {
                    let picked = picked.clone();
                    let open: Act =
                        Rc::new(move |_, cx| playlists::open_picked(picked.clone(), cx));
                    me.close_then(open, cx);
                }),
            )
            .child(
                SheetRow::new("menu-download", Icon::Download, t!(download)).on_click(self.then(
                    |ids, cx| {
                        post(|client| api::menu::download(client, ids), cx, |_| {});
                    },
                )),
            )
            .child(
                SheetRow::new("menu-favorite", Icon::Favorite, t!(favorite)).on_click(self.then(
                    |ids, cx| {
                        post(|client| api::menu::like(client, ids, true), cx, |_| {});
                    },
                )),
            )
            .children(self.extra.iter().enumerate().map(|(index, extra)| {
                let act = extra.act.clone();
                let row = SheetRow::new(("menu-extra", index), extra.icon, extra.label.clone())
                    .on_click(move |_, _, cx| me.close_then(act.clone(), cx));
                match extra.tint {
                    Some(tint) => row.color(tint),
                    None => row,
                }
            }))
            .child(end())
    }
}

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

//! "Pin to Speed dial" in the menus, and the menu of what has no other one away from its page.

use super::{
    Me, Menu, ShareKind, begin_pictures, end, picture, post_for, share, share_image, show,
};
use crate::{
    api,
    components::{
        menu_parts::SheetGrip,
        sheet::{SheetHeader, SheetRow},
    },
    icons::Icon,
    models::speed_dial::{Pin, PinKind, Pinned},
    t,
    ui::session,
};
use gpui_kit::*;

/// What a menu's row says about something that is `known` to be so.
pub(crate) fn label(known: Pinned) -> &'static str {
    if known.pinned {
        t!(unpin_from_speed_dial)
    } else if known.full {
        t!(speed_dial_full)
    } else {
        t!(pin_to_speed_dial)
    }
}

/// The row, which knows by itself whether its thing is pinned.
pub(super) struct PinRow {
    pin: Pin,
    known: Pinned,
    asking: Task<()>,
}

impl PinRow {
    pub fn new(pin: Pin, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let mut row = Self {
                pin,
                known: Pinned::default(),
                asking: Task::ready(()),
            };
            if let Some(client) = session::client(cx) {
                let known = api::speed_dial::pinned(&client, &row.pin);
                // Without an answer the row says what it does for something not pinned.
                row.asking = cx.spawn(async move |row: WeakEntity<Self>, cx| {
                    if let Ok(known) = known.await {
                        let _ = row.update(cx, |row, cx| row.show(known, cx));
                    }
                });
            }
            row
        })
    }

    fn show(&mut self, known: Pinned, cx: &mut Context<Self>) {
        self.known = known;
        cx.notify();
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        // What was asked before would only say how it was.
        self.asking = Task::ready(());
        let (row, pinned) = (cx.weak_entity(), !self.known.pinned);
        post_for(
            |client| api::speed_dial::set_pinned(client, &self.pin, pinned),
            cx,
            move |known, cx| {
                let _ = row.update(cx, |row, cx| row.show(known, cx));
            },
        );
    }
}

impl Render for PinRow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        SheetRow::new("menu-pin", Icon::PushPin, label(self.known))
            .tilted(30.)
            .disabled(self.known.full && !self.known.pinned)
            .on_click(cx.listener(|row, _, _, cx| row.toggle(cx)))
    }
}

struct ItemSheet {
    me: Me,
    pin: Pin,
    row: Entity<PinRow>,
}

pub(super) fn open(pin: Pin, cx: &mut App) {
    show(cx, |me, cx| ItemSheet {
        me,
        row: PinRow::new(pin.clone(), cx),
        pin,
    });
}

impl ItemSheet {
    fn kind(&self) -> &'static str {
        match self.pin.kind {
            PinKind::Song => t!(song),
            PinKind::Album => t!(album),
            PinKind::Playlist | PinKind::LocalPlaylist => t!(playlist),
            PinKind::Artist => t!(artist),
            PinKind::Podcast => t!(podcasts),
        }
    }

    fn share_kind(&self) -> ShareKind {
        match self.pin.kind {
            PinKind::Song => ShareKind::Song,
            PinKind::Album => ShareKind::Album,
            PinKind::Playlist | PinKind::LocalPlaylist => ShareKind::Playlist,
            PinKind::Artist => ShareKind::Artist,
            PinKind::Podcast => ShareKind::Podcast,
        }
    }

    /// None for a playlist of this app, which has no page on the web.
    fn link(&self) -> Option<String> {
        let id = &self.pin.id;
        match (self.pin.kind, &self.pin.playlist_id) {
            (PinKind::LocalPlaylist, _) => None,
            (PinKind::Album, Some(list)) => Some(ShareKind::Album.link(list)),
            (PinKind::Album, None) => Some(format!("https://music.youtube.com/browse/{id}")),
            _ => Some(self.share_kind().link(id)),
        }
    }
}

impl Menu for ItemSheet {}

impl Render for ItemSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_pictures(window, cx);
        let pin = &self.pin;
        let credits = pin.credits();
        let line = if credits.is_empty() {
            self.kind().to_owned()
        } else {
            format!("{} • {credits}", self.kind())
        };
        let artwork = picture(pin.thumbnail.as_deref(), cx).paint("menu-artwork", 4.);
        div()
            .id("item-menu")
            .child(SheetGrip::new(60., 5., 5.))
            .child(SheetHeader::new(pin.title.clone(), artwork).subtitle(line))
            .child(self.row.clone())
            .children(self.link().map(|link| {
                SheetRow::new("menu-share", Icon::Share, t!(share))
                    .on_click(move |_, _, cx| share(link.clone(), cx))
            }))
            .child(share_image(
                self.me,
                self.share_kind(),
                pin.title.clone().into(),
                credits,
                pin.thumbnail.clone().map(Into::into),
            ))
            .child(end())
    }
}

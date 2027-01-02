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

//! A song and the artists it credits, each with a switch to block it: BlockSongOrArtistSheet.

use super::{Me, Menu, begin_pictures, end, picture, post, show};
use crate::{
    api::{
        self, Client, Request,
        menu::{Blocked, BlockedArtist, Song},
    },
    components::{
        menu_parts::{BlockRow, SheetTitle},
        text::Text,
    },
    models::track::Artist,
    t,
    theme::{Theme, typography::Role},
    ui::session,
};
use gpui_kit::*;

struct BlockSheet {
    me: Me,
    song: Song,
    artists: Vec<Artist>,
    blocked: Blocked,
    reading: Task<()>,
}

pub(super) fn open(song: Song, cx: &mut App) {
    show(cx, |me, cx| {
        let named = |artist: &&Artist| !artist.name.trim().is_empty();
        let artists: Vec<Artist> = song.artists.iter().filter(named).cloned().collect();
        let mut sheet = BlockSheet {
            me,
            blocked: Blocked {
                song: false,
                artists: vec![BlockedArtist::default(); artists.len()],
            },
            song,
            artists,
            reading: Task::ready(()),
        };
        sheet.read(cx);
        sheet
    });
}

impl BlockSheet {
    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let blocked = api::menu::blocked(&client, &self.song.video_id, &self.artists);
        self.reading = cx.spawn(async move |this, cx| {
            if let Ok(blocked) = blocked.await {
                let _ = this.update(cx, |this, cx| {
                    if blocked.artists.len() == this.artists.len() {
                        this.blocked = blocked;
                        cx.notify();
                    }
                });
            }
        });
    }

    fn block_song(&mut self, blocked: bool, cx: &mut Context<Self>) {
        self.blocked.song = blocked;
        let song = &self.song;
        let change =
            |client: &Client| api::menu::block_song(client, song, &song.artist_names(), blocked);
        Self::change(change, cx);
    }

    fn block_artist(&mut self, index: usize, blocked: bool, cx: &mut Context<Self>) {
        let (artist, row) = (&self.artists[index], &mut self.blocked.artists[index]);
        row.blocked = blocked;
        let change = |client: &Client| {
            api::menu::block_artist(client, artist, row.thumbnail.as_deref(), blocked)
        };
        Self::change(change, cx);
    }

    fn change(change: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        cx.notify();
        let this = cx.weak_entity();
        post(change, cx, move |cx| {
            let _ = this.update(cx, |this, cx| this.read(cx));
        });
    }
}

impl Menu for BlockSheet {}

impl Render for BlockSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_pictures(window, cx);
        let me = self.me;
        let switch = |index: Option<usize>, cx: &Context<Self>| {
            let this = cx.weak_entity();
            move |blocked: bool, _: &mut Window, cx: &mut App| {
                let _ = this.update(cx, |this, cx| match index {
                    Some(index) => this.block_artist(index, blocked, cx),
                    None => this.block_song(blocked, cx),
                });
            }
        };
        div()
            .id("block-menu")
            .child(SheetTitle::new(
                t!(block_song_or_artist),
                move |_, _, cx| me.close(cx),
            ))
            .child(
                div().px(px(20.)).pb(px(8.)).child(
                    Text::new(t!(block_description))
                        .role(Role::BodySmall)
                        .color(Theme::current(cx).sheet_colors().subtitle),
                ),
            )
            .child(BlockRow::new(
                "block-song",
                false,
                self.song.title.clone(),
                picture(self.song.thumbnail.as_deref(), cx),
                self.blocked.song,
                switch(None, cx),
            ))
            .children(
                self.artists
                    .iter()
                    .zip(&self.blocked.artists)
                    .enumerate()
                    .map(|(index, (artist, state))| {
                        BlockRow::new(
                            ("block-artist", index),
                            true,
                            artist.name.clone(),
                            picture(state.thumbnail.as_deref(), cx),
                            state.blocked,
                            switch(Some(index), cx),
                        )
                    }),
            )
            .child(end())
    }
}

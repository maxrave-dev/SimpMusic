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

//! The menus of a playlist, on YouTube or here, and the sheet that names one.

use super::{
    Act, Created, LocalPlaylistMenu, Me, Menu, PlaylistMenu, ShareKind, Text, ask, begin_pictures,
    client, cover, end, picture, pin::PinRow, post, post_for, queue_row, share, share_image, show,
};
use crate::{
    api::{self, menu::Known},
    components::{
        button::{Button, ButtonKind},
        menu_parts::{LikeRow, SheetGrip},
        sheet::{Sheet, SheetHandle, SheetHeader, SheetRow},
        text_field::OutlinedTextField,
    },
    icons::Icon,
    models::speed_dial::{Pin, PinKind},
    t,
    theme::Theme,
    ui::session,
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

struct PlaylistSheet {
    me: Me,
    menu: PlaylistMenu,
    known: Option<Known>,
    pin: Entity<PinRow>,
    _reading: Task<()>,
}

pub(super) fn open(menu: PlaylistMenu, cx: &mut App) {
    let Some(client) = client(cx) else {
        return;
    };
    let known = api::menu::playlist(&client, &menu.id);
    show(cx, |me, cx| PlaylistSheet {
        me,
        pin: PinRow::new(menu.pin(), cx),
        menu,
        known: None,
        _reading: cx.spawn(async move |this: WeakEntity<PlaylistSheet>, cx| {
            if let Ok(known) = known.await {
                let _ = this.update(cx, |this, cx| {
                    this.known = Some(known);
                    cx.notify();
                });
            }
        }),
    });
    ask(cx);
}

impl PlaylistSheet {
    fn like(&mut self, cx: &mut Context<Self>) {
        let Some(known) = &mut self.known else {
            return;
        };
        known.liked = !known.liked;
        let (menu, liked) = (&self.menu, known.liked);
        let thumbnail = menu.artwork.as_ref().map_or("", |url| url.as_ref());
        cx.notify();
        post(
            |client| {
                api::menu::like_playlist(
                    client,
                    &menu.id,
                    &menu.title,
                    &menu.author,
                    thumbnail,
                    liked,
                )
            },
            cx,
            |_| {},
        );
    }

    fn yours(&self, cx: &mut Context<Self>) -> [SheetRow; 2] {
        let saved = self.known.is_some_and(|known| known.saved);
        [
            SheetRow::new("menu-edit-title", Icon::Edit, t!(edit_title)).on_click(cx.listener(
                |this, _, _, cx| {
                    if let Some(edit) = &this.menu.edit_title {
                        name(this.menu.title.clone(), edit.clone(), this.me, cx);
                    }
                },
            )),
            SheetRow::new(
                "menu-save-to-local",
                if saved {
                    Icon::SyncDisabled
                } else {
                    Icon::Sync
                },
                if saved {
                    t!(saved_to_local_playlist)
                } else {
                    t!(save_to_local_playlist)
                },
            )
            .disabled(saved)
            .on_click(cx.listener(|this, _, window, cx| {
                if let Some(save) = this.menu.save_to_local.clone() {
                    save(window, cx);
                }
                this.me.close(cx);
            })),
        ]
    }
}

impl Menu for PlaylistSheet {}

impl Render for PlaylistSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_pictures(window, cx);
        let menu = &self.menu;
        let liked = self.known.filter(|_| menu.save_as).map(|known| known.liked);
        div()
            .id("playlist-menu")
            .child(SheetGrip::new(60., 5., 5.))
            // Away from its page the sheet says what it acts on.
            .when(menu.save_as, |el| {
                let artwork = picture(menu.artwork.as_deref(), cx).paint("menu-artwork", 4.);
                el.child(
                    SheetHeader::new(menu.title.clone(), artwork).subtitle(menu.author.clone()),
                )
            })
            .children(liked.map(|liked| {
                let this = cx.weak_entity();
                LikeRow::new("menu-like", liked, move |_, cx| {
                    let _ = this.update(cx, |this, cx| this.like(cx));
                })
            }))
            .children(menu.add_to_queue.clone().map(|add| {
                let me = self.me;
                queue_row(cx, move |_, window, cx| {
                    add(window, cx);
                    me.close(cx);
                })
            }))
            .children(menu.yours.then(|| self.yours(cx)).into_iter().flatten())
            .child(self.pin.clone())
            .child(
                SheetRow::new("menu-share", Icon::Share, t!(share)).on_click(
                    cx.listener(|this, _, _, cx| share(this.menu.kind.link(&this.menu.id), cx)),
                ),
            )
            .child(share_image(
                self.me,
                self.menu.kind,
                self.menu.title.clone(),
                self.menu.author.clone(),
                self.menu.artwork.clone(),
            ))
            .child(end())
    }
}

struct LocalSheet {
    me: Me,
    menu: LocalPlaylistMenu,
    pin: Entity<PinRow>,
    _picking: Task<()>,
}

pub(super) fn open_local(menu: LocalPlaylistMenu, cx: &mut App) {
    let pin = Pin::new(
        PinKind::LocalPlaylist,
        menu.id.to_string(),
        menu.title.to_string(),
    )
    .thumbnail(menu.artwork.as_ref().map(|url| url.to_string()));
    show(cx, |me, cx| LocalSheet {
        me,
        menu,
        pin: PinRow::new(pin, cx),
        _picking: Task::ready(()),
    });
    ask(cx);
}

impl LocalSheet {
    fn pick_cover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let saved = self.menu.edit_artwork.clone();
        self._picking = cx.spawn_in(window, async move |_, cx| {
            if let Ok(Ok(Some(paths))) = paths.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = cx.update(|_, cx| cover::open(path, saved, cx));
            }
        });
    }
}

impl Menu for LocalSheet {}

impl Render for LocalSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = &self.menu;
        let synced = menu.youtube_id.is_some();
        let run = |act: &Act| {
            let act = act.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| act(window, cx)
        };
        div()
            .id("local-playlist-menu")
            .child(SheetGrip::new(60., 5., 5.))
            .child(
                SheetRow::new("menu-edit-title", Icon::Edit, t!(edit_title)).on_click(cx.listener(
                    |this, _, _, cx| {
                        let menu = &this.menu;
                        name(menu.title.clone(), menu.edit_title.clone(), this.me, cx);
                    },
                )),
            )
            .child(
                SheetRow::new(
                    "menu-edit-cover",
                    Icon::AddPhotoAlternate,
                    t!(edit_thumbnail),
                )
                .on_click(cx.listener(|this, _, window, cx| this.pick_cover(window, cx))),
            )
            .child(queue_row(cx, run(&menu.add_to_queue)))
            .child(self.pin.clone())
            .child(
                SheetRow::new(
                    "menu-sync",
                    if synced {
                        Icon::SyncDisabled
                    } else {
                        Icon::Sync
                    },
                    if synced { t!(synced) } else { t!(sync) },
                )
                .on_click(run(&menu.sync)),
            )
            .child(
                SheetRow::new("menu-update", Icon::Update, t!(update_playlist))
                    .disabled(!synced)
                    .on_click(run(&menu.update)),
            )
            .child(
                SheetRow::new("menu-delete", Icon::Delete, t!(delete_playlist)).on_click(
                    cx.listener(|this, _, window, cx| {
                        let delete = this.menu.delete.clone();
                        delete(window, cx);
                        this.me.close(cx);
                    }),
                ),
            )
            .child(
                SheetRow::new(
                    "menu-share",
                    Icon::Share,
                    if synced { t!(share) } else { t!(sync_first) },
                )
                .disabled(!synced)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(id) = &this.menu.youtube_id {
                        share(ShareKind::Playlist.link(id), cx);
                    }
                })),
            )
            .child(share_image(
                self.me,
                ShareKind::Playlist,
                self.menu.title.clone(),
                "",
                self.menu.artwork.clone(),
            ))
            .child(end())
    }
}

/// A name to type: a new playlist's, or the one a playlist gets instead of its own.
struct Naming {
    me: Me,
    title: SharedString,
    /// A new playlist's sheet looks like the "+" one it comes from.
    new: bool,
    named: Text,
}

/// Asks for another name. The menu it was asked from goes with it.
fn name(title: SharedString, edit: Text, menu: Me, cx: &mut App) {
    show(cx, |me, _| Naming {
        me,
        title,
        new: false,
        named: Rc::new(move |title, window, cx| {
            edit(title, window, cx);
            menu.close(cx);
        }),
    });
}

pub(super) fn create(title: SharedString, created: Option<Created>, cx: &mut App) {
    let named: Text = Rc::new(move |title, window, cx| {
        let (created, window) = (created.clone(), window.window_handle());
        post_for(
            |client| api::menu::create_playlist(client, &title),
            cx,
            move |made, cx| {
                session::toast(t!(added_local_playlist), cx);
                if let Some(created) = created {
                    let _ = window.update(cx, |_, window, cx| created(made.id, window, cx));
                }
            },
        );
    });
    show(cx, |me, _| Naming {
        me,
        title,
        new: true,
        named,
    });
}

impl Menu for Naming {
    fn dress(&self, sheet: Sheet, cx: &App) -> Sheet {
        if self.new {
            sheet.color(Theme::current(cx).scheme.surface_container_high)
        } else {
            sheet
        }
    }
}

impl Render for Naming {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let typed = cx.weak_entity();
        let (label, action) = if self.new {
            (t!(playlist_name), t!(create))
        } else {
            (t!(title), t!(save))
        };
        div()
            .id("name-playlist")
            .map(|el| {
                if self.new {
                    el.child(SheetHandle)
                } else {
                    el.child(SheetGrip::new(60., 5., 5.))
                }
            })
            .child(
                div().px(px(8.)).child(
                    OutlinedTextField::new("playlist-name", self.title.clone(), label)
                        .fill_width()
                        .on_change(move |title, _, cx| {
                            let _ = typed.update(cx, |this, cx| {
                                this.title = title;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                div().pt(px(5.)).child(
                    Button::new("playlist-name-save", action)
                        .kind(ButtonKind::Text)
                        .color(Theme::current(cx).content)
                        .fill_width()
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.title.trim().is_empty() {
                                return session::toast(t!(playlist_name_cannot_be_empty), cx);
                            }
                            let named = this.named.clone();
                            named(this.title.to_string(), window, cx);
                            this.me.close(cx);
                        })),
                ),
            )
            .child(end())
    }
}

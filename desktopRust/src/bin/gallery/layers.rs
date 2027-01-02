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

use super::{Gallery, Page};
use anyhow::Result;
use gpui_kit::{base::input::InputState, test::TestWindowExt as _, *};
use simpmusic_desktop::{
    components::{
        Anchor,
        button::{Button, ButtonKind},
        dialog::{AlertDialog, Dialog, DialogAction, LoadingDialog},
        icon_button::IconButton,
        menu::{Menu, MenuItem},
        popup::VolumePopup,
        sheet::{Sheet, SheetHandle, SheetHeader, SheetRow},
        text::Text,
        text_field::{OutlinedTextField, SearchBar, SearchField, SidebarSearchField},
        tip::FeatureTip,
        toast::{ToastDuration, ToastHost},
        top_bar::TopBar,
    },
    icons::Icon,
    theme::{self, Theme, typography::Role},
};
use std::{path::Path, time::Duration};

#[derive(Default)]
pub(super) struct Layers {
    sheet: u8,
    dialog: u8,
    menu: bool,
    tip: bool,
    search: SharedString,
    name: SharedString,
    description: Option<SharedString>,
    sidebar: bool,
    menu_anchor: Anchor,
    tip_anchor: Anchor,
    sort: Option<&'static str>,
    volume: Option<f32>,
    toasts: Option<Entity<ToastHost>>,
}

fn button(
    id: &'static str,
    title: &'static str,
    change: impl Fn(&mut Layers) + 'static,
    cx: &Context<Gallery>,
) -> Button {
    Button::new(id, title)
        .kind(ButtonKind::Tonal)
        .on_click(cx.listener(move |gallery, _, _, cx| {
            change(&mut gallery.layers);
            cx.notify();
        }))
}

fn row() -> Div {
    div().flex().flex_wrap().gap(px(12.)).items_center()
}

pub(super) fn page(gallery: &mut Gallery, theme: &Theme, cx: &mut Context<Gallery>) -> Div {
    let state = &gallery.layers;
    match gallery.page {
        Page::Sheets => {
            let view = cx.entity();
            let dialog = view.clone();
            let close = view.clone();
            let share = view.clone();
            let mode = state.sheet;
            let nested = SheetDialog {
                open: state.dialog == 1,
                gallery: view,
            };
            let sheet = Sheet::new("example-sheet")
                .open(mode != 0)
                .label("Playlist actions")
                .on_dismiss(move |_, cx| {
                    close.update(cx, |g, cx| {
                        g.layers.sheet = 0;
                        cx.notify();
                    })
                })
                .child(move || {
                    let dialog = dialog.clone();
                    div()
                        .child(SheetHandle)
                        .child(
                            SheetHeader::new("Road trip", div().size_full().bg(rgb(0xb9424d)))
                                .subtitle("24 tracks"),
                        )
                        .child(
                            SheetRow::new("nested-alert", Icon::PlaylistAdd, "Edit playlist")
                                .subtitle("Open a dialog from this sheet")
                                .on_click(move |_, _, cx| {
                                    dialog.update(cx, |g, cx| {
                                        g.layers.dialog = 1;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            SheetRow::new("sheet-share", Icon::Close, "Close").on_click({
                                let share = share.clone();
                                move |_, _, cx| {
                                    share.update(cx, |g, cx| {
                                        g.layers.sheet = 0;
                                        cx.notify();
                                    })
                                }
                            }),
                        )
                        .child(nested.clone())
                });
            let sheet = match mode {
                2 => sheet.half_open(),
                3 => sheet.height(f32::MAX),
                _ => sheet,
            };
            div().child(theme::scoped(
                theme.force_dark(),
                div()
                    .min_h(px(540.))
                    .p(px(24.))
                    .rounded(px(12.))
                    .bg(theme.force_dark().panel_bg())
                    .child(
                        row()
                            .child(button("sheet-float", "Floating sheet", |s| s.sheet = 1, cx))
                            .child(button(
                                "sheet-half",
                                "Half-height sheet",
                                |s| s.sheet = 2,
                                cx,
                            ))
                            .child(button(
                                "sheet-full",
                                "Full-height sheet",
                                |s| s.sheet = 3,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .mt(px(20.))
                            .child(Text::new("Forced-dark page").role(Role::TitleMedium)),
                    )
                    .child(sheet),
            ))
        }
        Page::Dialogs => {
            let close = cx.entity();
            let action = close.clone();
            let bare = close.clone();
            div()
                .child(
                    row()
                        .child(button("alert-open", "Alert dialog", |s| s.dialog = 1, cx))
                        .child(button("bare-open", "Bare dialog", |s| s.dialog = 2, cx))
                        .child(
                            Button::new("loading-open", "Loading dialog")
                                .kind(ButtonKind::Tonal)
                                .on_click(cx.listener(|gallery, _, _, cx| {
                                    gallery.layers.dialog = 3;
                                    let done =
                                        cx.background_executor().timer(Duration::from_secs(3));
                                    cx.spawn(async move |gallery, cx| {
                                        done.await;
                                        let _ = gallery.update(cx, |gallery, cx| {
                                            if gallery.layers.dialog == 3 {
                                                gallery.layers.dialog = 0;
                                                cx.notify();
                                            }
                                        });
                                    })
                                    .detach();
                                    cx.notify();
                                })),
                        ),
                )
                .child(alert("example-alert", state.dialog == 1, close))
                .child(
                    Dialog::new("example-bare")
                        .open(state.dialog == 2)
                        .label("Custom content")
                        .on_dismiss(move |_, cx| clear_dialog(&bare, cx))
                        .child(move || {
                            let action = action.clone();
                            BareBody(action)
                        }),
                )
                .child(LoadingDialog::new(
                    "example-loading",
                    state.dialog == 3,
                    "Updating your library…",
                ))
        }
        Page::Menus => {
            let close = cx.entity();
            let recent = close.clone();
            let alpha = close.clone();
            div()
                .relative()
                .h(px(470.))
                .child(Text::new(state.sort.unwrap_or("Sort the library")))
                .child(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .child(state.menu_anchor.measure())
                        .child(button("menu-open", "Sort", |s| s.menu = true, cx)),
                )
                .child(
                    Menu::new("example-menu", state.menu_anchor.clone())
                        .open(state.menu)
                        .width(280.)
                        .radius(16.)
                        .on_dismiss(move |_, cx| {
                            close.update(cx, |g, cx| {
                                g.layers.menu = false;
                                cx.notify();
                            })
                        })
                        .child(|| {
                            div()
                                .px(px(12.))
                                .py(px(8.))
                                .child(Text::new("Your library").role(Role::TitleSmall))
                        })
                        .item(MenuItem::new("Recents", move |_, cx| {
                            recent.update(cx, |g, cx| {
                                g.layers.sort = Some("Recents");
                                cx.notify();
                            })
                        }))
                        .item(MenuItem::new("Most played", |_, _| {}).disabled(true))
                        .item(MenuItem::new("Alphabetical", move |_, cx| {
                            alpha.update(cx, |g, cx| {
                                g.layers.sort = Some("Alphabetical");
                                cx.notify();
                            })
                        })),
                )
        }
        Page::Fields => {
            let search = cx.entity();
            let name = search.clone();
            let library = search.clone();
            let sidebar = search.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(
                    row()
                        .child(
                            SearchField::new("gallery-search", state.search.clone(), "Search")
                                .on_change(move |value, _, cx| {
                                    search.update(cx, |g, cx| {
                                        g.layers.search = value;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(SearchText),
                )
                .child(
                    row()
                        .child(
                            OutlinedTextField::new(
                                "gallery-outline",
                                state.name.clone(),
                                "Playlist name",
                            )
                            .on_change(move |value, _, cx| {
                                name.update(cx, |g, cx| {
                                    g.layers.name = value;
                                    cx.notify();
                                })
                            }),
                        )
                        .child(
                            OutlinedTextField::new("gallery-error", "Road trip", "Playlist name")
                                .error(true)
                                .supporting_text("A playlist with this name already exists."),
                        ),
                )
                .child(
                    OutlinedTextField::new(
                        "gallery-multiline",
                        state.description.clone().unwrap_or_else(|| {
                            "Write the first line here.\nAdd a second line below.".into()
                        }),
                        "Description",
                    )
                    .multiline(3)
                    .width(440.)
                    .on_change({
                        let view = cx.entity();
                        move |value, _, cx| {
                            view.update(cx, |g, cx| {
                                g.layers.description = Some(value);
                                cx.notify();
                            })
                        }
                    }),
                )
                .child(div().w(px(290.)).child(if state.sidebar {
                    SidebarSearchField::new("sidebar-search", state.search.clone())
                        .on_change(move |value, _, cx| {
                            library.update(cx, |g, cx| {
                                g.layers.search = value;
                                cx.notify();
                            })
                        })
                        .on_close(move |_, cx| {
                            sidebar.update(cx, |g, cx| {
                                g.layers.sidebar = false;
                                cx.notify();
                            })
                        })
                        .into_any_element()
                } else {
                    button(
                        "sidebar-search-open",
                        "Find in library",
                        |s| s.sidebar = true,
                        cx,
                    )
                    .into_any_element()
                }))
        }
        Page::Overlays => {
            let toasts = gallery
                .layers
                .toasts
                .get_or_insert_with(|| cx.new(|_| ToastHost::default()))
                .clone();
            let host = toasts.clone();
            let close = cx.entity();
            let volume = close.clone();
            div()
                .relative()
                .h(px(470.))
                .child(
                    row()
                        .child(
                            Button::new("toast-show", "Show toast")
                                .kind(ButtonKind::Tonal)
                                .on_click(move |_, _, cx| {
                                    host.update(cx, |host, cx| {
                                        host.show("Added to your library", ToastDuration::Short, cx)
                                    })
                                }),
                        )
                        .child(
                            div()
                                .relative()
                                .child(gallery.layers.tip_anchor.measure())
                                .child(button(
                                    "tip-open",
                                    "Show feature tip",
                                    |s| s.tip = true,
                                    cx,
                                )),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(24.))
                        .left(px(360.))
                        .child(VolumePopup::new(
                            "gallery-volume",
                            gallery.layers.volume.unwrap_or(0.65),
                            move |value, _, cx| {
                                volume.update(cx, |g, cx| {
                                    g.layers.volume = Some(value);
                                    cx.notify();
                                })
                            },
                        )),
                )
                .child(toasts)
                .child(
                    FeatureTip::new(
                        "example-tip",
                        gallery.layers.tip_anchor.clone(),
                        Theme::current(cx).dark,
                        "Save your favorites",
                        "Save songs and playlists to find them again in Your library.",
                    )
                    .open(gallery.layers.tip)
                    .on_dismiss(move |_, cx| {
                        close.update(cx, |g, cx| {
                            g.layers.tip = false;
                            cx.notify();
                        })
                    }),
                )
        }
        Page::TopBars => div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(
                TopBar::new("gallery-top-bar", "Settings")
                    .navigation(IconButton::new("top-back", Icon::ArrowBackIosNew, "Back"))
                    .action(IconButton::new("top-search", Icon::Search, "Search")),
            )
            .child(
                div().relative().bg(theme.scheme.secondary_container).child(
                    TopBar::new(
                        "centered-top-bar",
                        "Nắng ấm xa dần — những bản nhạc nghe trên đường về nhà",
                    )
                    .centered()
                    .scrolled(true)
                    .marquee()
                    .navigation(IconButton::new(
                        "center-back",
                        Icon::ArrowBackIosNew,
                        "Back",
                    ))
                    .action(IconButton::new(
                        "center-search",
                        Icon::Search,
                        "Search",
                    )),
                ),
            ),
        _ => unreachable!(),
    }
}

fn clear_dialog(view: &Entity<Gallery>, cx: &mut App) {
    view.update(cx, |g, cx| {
        g.layers.dialog = 0;
        cx.notify();
    });
}

fn alert(id: &'static str, open: bool, view: Entity<Gallery>) -> AlertDialog {
    let cancel = view.clone();
    let confirm = view.clone();
    AlertDialog::new(id, "Delete lyrics?")
        .open(open)
        .text("This removes the saved copy.")
        .on_dismiss(move |_, cx| clear_dialog(&view, cx))
        .action(DialogAction::new("Cancel", move |_, cx| {
            clear_dialog(&cancel, cx)
        }))
        .action(DialogAction::new("Delete", move |_, cx| {
            clear_dialog(&confirm, cx)
        }))
}

#[derive(Clone, IntoElement)]
struct SheetDialog {
    open: bool,
    gallery: Entity<Gallery>,
}
impl RenderOnce for SheetDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        alert("sheet-alert", self.open, self.gallery)
    }
}

#[derive(IntoElement)]
struct BareBody(Entity<Gallery>);
impl RenderOnce for BareBody {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .p(px(24.))
            .rounded(px(16.))
            .bg(Theme::current(cx).scheme.surface_container_low)
            .child(Text::new("Custom dialog content"))
            .child(
                Button::new("bare-close", "Close")
                    .on_click(move |_, _, cx| clear_dialog(&self.0, cx)),
            )
    }
}

#[derive(IntoElement)]
struct SearchText;
impl RenderOnce for SearchText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = window.use_keyed_state("gallery-search-text", cx, InputState::new);
        div().w(px(360.)).child(
            SearchBar::new(
                "gallery-search-bar",
                &text,
                vec!["Search for songs...".into(), "Search for artists...".into()],
            )
            .on_clear({
                let text = text.clone();
                move |w, cx| text.update(cx, |text, cx| text.set_value("", w, cx))
            }),
        )
    }
}

pub(super) fn captures(
    page: Page,
    mode: &str,
    app: &mut HeadlessAppContext,
    handle: AnyWindowHandle,
    output: &Path,
) -> Result<()> {
    let click = |app: &mut HeadlessAppContext, id: &'static str| -> Result<()> {
        app.update_window(handle, |_, w, cx| w.click(id, cx))?;
        Ok(())
    };
    let draw = |app: &mut HeadlessAppContext| -> Result<()> {
        app.run_until_parked();
        app.update_window(handle, |_, w, cx| {
            w.refresh();
            w.render_frame(cx);
        })?;
        Ok(())
    };
    let shot = |app: &mut HeadlessAppContext, name: &str, ms: u64| -> Result<()> {
        draw(app)?;
        app.advance_clock(Duration::from_millis(ms));
        draw(app)?;
        draw(app)?;
        app.capture_screenshot(handle)?
            .save(output.join(format!("{name}-{mode}.png")))?;
        Ok(())
    };
    let escape = |app: &mut HeadlessAppContext| -> Result<()> {
        app.update_window(handle, |_, w, cx| w.press("escape", cx))?;
        draw(app)?;
        app.advance_clock(Duration::from_millis(500));
        draw(app)
    };
    match page {
        Page::Sheets => {
            for id in ["sheet-float", "sheet-half", "sheet-full"] {
                click(app, id)?;
                shot(app, id, 500)?;
                if id == "sheet-float" && mode == "light" {
                    click(app, "nested-alert")?;
                    shot(app, "sheet-with-dialog", 500)?;
                    escape(app)?;
                }
                escape(app)?;
            }
            if mode == "light" {
                app.update_window(handle, |root, w, cx| {
                    let gallery = root
                        .downcast::<gpui_kit::base::Root>()
                        .unwrap()
                        .read(cx)
                        .view()
                        .clone()
                        .downcast::<Gallery>()
                        .unwrap();
                    gallery.update(cx, |g, cx| {
                        g.appearance.liquid_glass = false;
                        Theme::apply(g.appearance, w.appearance(), cx);
                        cx.notify();
                    });
                })?;
                draw(app)?;
                click(app, "sheet-float")?;
                shot(app, "sheet-flat", 500)?;
                escape(app)?;
            }
        }
        Page::Dialogs => {
            for (id, name) in [
                ("alert-open", "alert"),
                ("bare-open", "bare"),
                ("loading-open", "loading"),
            ] {
                click(app, id)?;
                shot(app, name, 500)?;
                escape(app)?;
            }
        }
        Page::Menus => {
            click(app, "menu-open")?;
            shot(app, "menu-bottom-right", 500)?;
        }
        Page::Fields => {
            click(app, "gallery-search")?;
            app.update_window(handle, |_, w, cx| w.input("Nắng ấm xa dần", cx))?;
            shot(app, "fields-typing", 350)?;
            app.update_window(handle, |_, w, _| {
                assert!(
                    w.within("gallery-search").try_find("field-clear").is_some(),
                    "typing did not update the field"
                );
            })?;
        }
        Page::Overlays => {
            click(app, "toast-show")?;
            shot(app, "toast-open", 450)?;
            app.advance_clock(Duration::from_millis(2500));
            draw(app)?;
            click(app, "tip-open")?;
            shot(app, "tip-open", 330)?;
            escape(app)?;
            app.update_window(handle, |_, w, cx| {
                let position = w
                    .try_find("gallery-volume")
                    .expect("volume anchor")
                    .bounds()
                    .center();
                super::cases::hover(w, cx, position);
            })?;
            shot(app, "volume-open", 100)?;
        }
        _ => {}
    }
    Ok(())
}

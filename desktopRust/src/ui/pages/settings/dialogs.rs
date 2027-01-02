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

//! The dialogs with more in them than a field or a list: the custom colour, the equalizer's own presets, the AI model,
//! Secure DNS, what the reverb's numbers mean, and how an import is getting on.

mod ai_apps;
mod dns;
mod models;

use self::{dns::Dns, models::Models};
use super::{effects::room_facts, page::SettingsPage, sheets::Sheet};
use crate::{
    api,
    components::{
        color_picker::{ColorPicker, clean_hex, stored_hex},
        dialog::{AlertDialog, DialogAction, dialog_width},
        effect_controls::caption,
        progress::Progress,
        text::Text,
        text_field::OutlinedTextField,
    },
    models::settings::{Import, Settings, keys},
    t,
    theme::{Theme, typography::Role},
    ui::session,
};
use gpui_kit::*;

/// The one thing that is open over the page.
pub enum Panel {
    Color(SharedString),
    ReverbHelp,
    SavePreset {
        bands: Vec<f32>,
        preamp: f32,
        name: SharedString,
    },
    DeletePreset(String),
    Models(Models),
    Dns(Dns),
    AiApps(ai_apps::ClientApp),
    Sheet(Sheet),
}

impl Panel {
    pub fn models(settings: &Settings) -> Self {
        Self::Models(Models::new(settings))
    }

    pub fn dns(settings: &Settings) -> Self {
        Self::Dns(Dns::new(settings))
    }

    pub fn color(settings: &Settings) -> Self {
        let stored = settings.text(keys::CUSTOM_THEME_COLOR);
        Self::Color(super::interface::short_hex(stored).to_owned().into())
    }
}

/// What a panel does as soon as it is there.
pub fn opened(panel: &mut Panel, cx: &mut Context<SettingsPage>) {
    match panel {
        Panel::Dns(dns) => dns.test_all(cx),
        Panel::Models(models) => models.request(cx),
        _ => {}
    }
}

type Page = WeakEntity<SettingsPage>;

fn close(page: &Page) -> impl Fn(&mut Window, &mut App) + 'static {
    let page = page.clone();
    move |_, cx| {
        let _ = page.update(cx, SettingsPage::close);
    }
}

/// Changes something in the open panel.
fn change(page: &Page, cx: &mut App, change: impl FnOnce(&mut Panel, &mut Context<SettingsPage>)) {
    let _ = page.update(cx, |page, cx| {
        if let Some((panel, true)) = &mut page.panel {
            change(panel, cx);
            cx.notify();
        }
    });
}

fn dialog(
    id: &'static str,
    title: impl Into<SharedString>,
    open: bool,
    page: &Page,
) -> AlertDialog {
    AlertDialog::new(id, title)
        .open(open)
        .on_dismiss(close(page))
}

fn cancel(page: &Page) -> DialogAction {
    DialogAction::new(t!(cancel), close(page))
}

/// The dialog of `panel`, on its way out when it is not `open`.
pub fn show(
    page: &SettingsPage,
    panel: &Panel,
    open: bool,
    window: &Window,
    cx: &mut Context<SettingsPage>,
) -> AnyElement {
    let weak = cx.weak_entity();
    let store = page.frame.store.clone();
    let primary = Theme::current(cx).scheme.primary;
    match panel {
        Panel::Sheet(sheet) => super::sheets::show(page, *sheet, open, window, cx),
        Panel::Color(hex) => {
            let color = stored_hex(hex);
            let invalid = color.is_none();
            let (typed, hex, done) = (weak.clone(), hex.clone(), close(&weak));
            dialog("custom-color", t!(custom_color), open, &weak)
                .child(move || {
                    let typed = typed.clone();
                    ColorPicker::new(hex.clone(), move |hex, _, cx| {
                        change(&typed, cx, |panel, _| {
                            *panel = Panel::Color(clean_hex(&hex).into())
                        })
                    })
                })
                .action(cancel(&weak))
                .action(
                    DialogAction::new(t!(change), move |window, cx| {
                        if let Some(color) = color.clone() {
                            store.update(cx, |store, cx| {
                                store.text(keys::CUSTOM_THEME_COLOR, color, cx);
                                store.text(keys::THEME_COLOR_SOURCE, "CUSTOM", cx);
                            });
                        }
                        done(window, cx);
                    })
                    .disabled(invalid),
                )
                .into_any_element()
        }
        Panel::ReverbHelp => dialog("reverb-help-dialog", t!(reverb_help_title), open, &weak)
            .child(|| ReverbHelp)
            .action(DialogAction::new(t!(ok), close(&weak)))
            .into_any_element(),
        Panel::SavePreset {
            bands,
            preamp,
            name,
        } => {
            let (typed, shown, done) = (weak.clone(), name.clone(), close(&weak));
            let (preset, bands, preamp) = (name.trim().to_owned(), bands.clone(), *preamp);
            dialog("save-preset", t!(equalizer_save_preset), open, &weak)
                .child(move || PresetName {
                    name: shown.clone(),
                    page: typed.clone(),
                })
                .action(cancel(&weak).color(primary))
                .action(
                    DialogAction::new(t!(save), move |window, cx| {
                        let (preset, bands) = (preset.clone(), bands.clone());
                        store.update(cx, |store, cx| {
                            store.write(
                                move |client| {
                                    api::settings::save_preset(client, &preset, &bands, preamp)
                                },
                                cx,
                            )
                        });
                        done(window, cx);
                    })
                    .color(primary)
                    .disabled(name.trim().is_empty()),
                )
                .into_any_element()
        }
        Panel::DeletePreset(name) => {
            let done = close(&weak);
            let preset = name.clone();
            dialog("delete-preset", "", open, &weak)
                .text(t!(equalizer_delete_preset, name.as_str()))
                .action(cancel(&weak).color(primary))
                .action(
                    DialogAction::new(t!(delete), move |window, cx| {
                        let preset = preset.clone();
                        store.update(cx, |store, cx| {
                            store.write(
                                move |client| api::settings::delete_preset(client, &preset),
                                cx,
                            )
                        });
                        done(window, cx);
                    })
                    .color(primary),
                )
                .into_any_element()
        }
        Panel::Models(models) => models.dialog(page, open, weak),
        Panel::Dns(dns) => dns.dialog(page, open, weak),
        Panel::AiApps(app) => app.dialog(page, open, weak, window),
    }
}

#[derive(IntoElement)]
struct PresetName {
    name: SharedString,
    page: Page,
}
impl RenderOnce for PresetName {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        div().w(px(dialog_width(window))).child(
            OutlinedTextField::new("preset-name", self.name, t!(equalizer_preset_name))
                .role(Role::BodyMedium)
                .fill_width()
                .on_change(move |typed, _, cx| {
                    change(&self.page, cx, |panel, _| {
                        if let Panel::SavePreset { name, .. } = panel {
                            *name = typed;
                        }
                    })
                }),
        )
    }
}

#[derive(IntoElement)]
struct ReverbHelp;
impl RenderOnce for ReverbHelp {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let small = |text: &'static str| Text::new(text).role(Role::BodySmall);
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(small(t!(reverb_help_intro)))
            .children(room_facts().map(|(room, facts, about)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(Text::new(room).role(Role::LabelMedium))
                    .child(caption(facts, cx))
                    .child(small(about))
            }))
            .child(small(t!(reverb_help_rt60_meaning)))
            .child(small(t!(reverb_help_predelay_meaning)))
            .child(small(t!(reverb_help_damping_meaning)))
            .child(small(t!(reverb_help_mix)))
    }
}

/// How an import is getting on, over whatever is open.
pub fn import(importing: Option<&Import>) -> AlertDialog {
    let Some(import) = importing else {
        return AlertDialog::new("import-dialog", "").open(false);
    };
    let dismiss = |_: &mut Window, cx: &mut App| {
        super::store::run(api::services::dismiss_import, cx, |done, cx| {
            if let Err(error) = done {
                session::fail(error, cx);
            }
        })
    };
    let title = if import.step == "error" {
        t!(import_failed)
    } else {
        t!(import_data)
    };
    let mut dialog = AlertDialog::new("import-dialog", title).open(true);
    if import.finished() {
        dialog = dialog
            .on_dismiss(dismiss)
            .action(DialogAction::new(t!(ok), dismiss));
    } else if import.step == "matching" {
        // Nothing is written until every song has been looked for, so this can still be stopped.
        dialog = dialog.action(DialogAction::new(t!(cancel), dismiss));
    }
    let import = import.clone();
    dialog.child(move || ImportBody(import.clone()))
}

#[derive(IntoElement)]
struct ImportBody(Import);
impl RenderOnce for ImportBody {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let import = self.0;
        let said = |text: String| Text::new(text).role(Role::BodyMedium);
        let bar = |part: Option<f32>| {
            let bar = Progress::linear("import-progress", t!(import_data));
            div().pt(px(12.)).child(match part {
                Some(part) => bar.progress(part),
                None => bar,
            })
        };
        let column = div().w(px(dialog_width(window)));
        match import.step.as_str() {
            "preparing" => column
                .child(said(t!(import_reading_file).into()))
                .child(bar(None)),
            "matching" => column
                .child(said(t!(
                    import_progress_matching,
                    import.processed,
                    import.total
                )))
                .child(bar(Some(import.part()))),
            "importing" => column
                .child(said(t!(
                    import_progress_songs,
                    import.processed,
                    import.total
                )))
                .child(bar(Some(import.part()))),
            "success" => {
                let more = [
                    (import.not_found > 0).then(|| t!(import_result_not_found, import.not_found)),
                    (import.skipped > 0).then(|| t!(import_result_skipped, import.skipped)),
                ];
                column
                    .child(said(t!(import_result, import.playlists, import.songs)))
                    .children(more.into_iter().flatten().map(|line| {
                        div()
                            .pt(px(8.))
                            .child(Text::new(line).role(Role::BodySmall))
                    }))
            }
            _ => column.child(said(import.message)),
        }
    }
}

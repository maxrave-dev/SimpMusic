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

//! Which model of the AI provider to use: picked from the provider's own list, or typed.

use super::{Page, Panel, change, close, dialog};
use crate::{
    api,
    components::{
        dialog::{DialogAction, dialog_width},
        option_list::{Marks, OptionList},
        progress::Progress,
        text::Text,
        text_field::FormField,
    },
    icons::Icon,
    models::settings::{Settings, keys},
    t,
    theme::{Theme, typography::Role},
    ui::{
        pages::settings::{lyrics, page::SettingsPage},
        session,
    },
};
use gpui_kit::*;
use std::rc::Rc;

#[derive(Clone)]
enum List {
    Loading,
    Loaded(Rc<Vec<String>>),
    /// The provider gives none, so an ID has to be typed.
    Unavailable,
}

pub struct Models {
    list: List,
    typing: bool,
    query: SharedString,
    selected: SharedString,
    typed: SharedString,
    _request: Option<Task<()>>,
}

impl Models {
    pub fn new(settings: &Settings) -> Self {
        let model: SharedString = settings.text(keys::AI_MODEL).to_owned().into();
        Self {
            list: List::Loading,
            typing: false,
            query: SharedString::default(),
            selected: model.clone(),
            typed: model,
            _request: None,
        }
    }

    /// Asks the provider for its models.
    pub fn request(&mut self, cx: &mut Context<SettingsPage>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        self._request = Some(cx.spawn(async move |page, cx| {
            let answer = api::settings::ai_models(&client.patient()).await;
            let _ = page.update(cx, |page, cx| {
                if let Some((Panel::Models(models), _)) = &mut page.panel {
                    models.list = match answer {
                        Ok(answer) if !answer.models.is_empty() => {
                            List::Loaded(Rc::new(answer.models))
                        }
                        _ => List::Unavailable,
                    };
                    cx.notify();
                }
            });
        }));
    }

    pub fn dialog(&self, page: &SettingsPage, open: bool, weak: Page) -> AnyElement {
        let store = page.frame.store.clone();
        let done = close(&weak);
        let value = self.value().cloned();
        let body = ModelsBody {
            list: self.list.clone(),
            by_hand: self.by_hand(),
            query: self.query.clone(),
            selected: self.selected.clone(),
            typed: self.typed.clone(),
            provider: lyrics::provider_name(&page.frame.settings),
            page: weak.clone(),
        };
        let typing = self.typing;
        let (back, leave) = (weak.clone(), close(&weak));
        dialog("ai-model", t!(custom_ai_model_id), open, &weak)
            .child(move || body.clone())
            .action(DialogAction::new(
                if typing { t!(back_to_list) } else { t!(cancel) },
                move |window, cx| {
                    if typing {
                        change(&back, cx, |panel, _| {
                            if let Panel::Models(models) = panel {
                                models.typing = false;
                            }
                        })
                    } else {
                        leave(window, cx)
                    }
                },
            ))
            .action(
                DialogAction::new(t!(set), {
                    let value = value.clone();
                    move |window, cx| {
                        if let Some(value) = value.clone() {
                            store.update(cx, |store, cx| store.text(keys::AI_MODEL, value, cx));
                        }
                        done(window, cx);
                    }
                })
                .disabled(value.is_none()),
            )
            .into_any_element()
    }

    fn by_hand(&self) -> bool {
        self.typing || matches!(self.list, List::Unavailable)
    }

    /// What Set would store, if it can be stored.
    fn value(&self) -> Option<&SharedString> {
        let value = if self.by_hand() {
            &self.typed
        } else {
            &self.selected
        };
        let ready = !matches!(self.list, List::Loading);
        (ready && !value.is_empty() && !value.contains(' ')).then_some(value)
    }
}

fn matching(models: &[String], query: &str) -> Vec<SharedString> {
    let query = query.trim().to_lowercase();
    models
        .iter()
        .filter(|model| model.to_lowercase().contains(&query))
        .map(|model| model.clone().into())
        .collect()
}

#[derive(Clone, IntoElement)]
struct ModelsBody {
    list: List,
    by_hand: bool,
    query: SharedString,
    selected: SharedString,
    typed: SharedString,
    provider: SharedString,
    page: Page,
}
impl RenderOnce for ModelsBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let edit = |page: &Page| {
            let page = page.clone();
            move |cx: &mut App, edit: &dyn Fn(&mut Models)| {
                change(&page, cx, |panel, _| {
                    if let Panel::Models(models) = panel {
                        edit(models);
                    }
                })
            }
        };
        let column = div().w(px(dialog_width(window)));
        match self.list {
            List::Loading => column
                .py(px(24.))
                .child(Progress::linear("models-loading", t!(loading))),
            _ if self.by_hand => {
                let typed = edit(&self.page);
                let error = Theme::current(cx).scheme.error;
                column
                    .children(matches!(self.list, List::Unavailable).then(|| {
                        div().pb(px(4.)).child(
                            Text::new(t!(ai_model_list_unavailable, self.provider))
                                .role(Role::BodyMedium)
                                .color(error),
                        )
                    }))
                    .child(Text::new(t!(custom_model_id_messages)).role(Role::BodyMedium))
                    .child(
                        div().py(px(6.)).child(
                            FormField::new("model-id", self.typed)
                                .label(t!(ai_model_id))
                                .on_change(move |value, _, cx| {
                                    let value: SharedString = value.trim().to_owned().into();
                                    typed(cx, &|models| models.typed = value.clone())
                                }),
                        ),
                    )
            }
            List::Loaded(models) => {
                let (searched, chosen) = (edit(&self.page), edit(&self.page));
                let mut shown = matching(&models, &self.query);
                let marked = shown.iter().position(|model| *model == self.selected);
                let count = shown.len();
                let names = shown.clone();
                shown.push(t!(other_ai_model).into());
                column
                    .child(
                        FormField::new("model-search", self.query)
                            .placeholder(t!(search_ai_models))
                            .leading_icon(Icon::Search)
                            .on_change(move |query, _, cx| {
                                searched(cx, &|models| models.query = query.clone())
                            }),
                    )
                    .child(
                        OptionList::new(
                            "ai-models",
                            Rc::new(shown),
                            Marks::One(marked),
                            move |index, _, cx| {
                                chosen(cx, &|models| {
                                    if index == count {
                                        models.typed = models.selected.clone();
                                        models.typing = true;
                                    } else {
                                        models.selected = names[index].clone();
                                    }
                                })
                            },
                        )
                        .max_height(400.)
                        .still(),
                    )
            }
            List::Unavailable => column,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{List, Models, Settings, matching};
    use std::rc::Rc;

    #[test]
    fn a_model_is_set_from_the_list_or_typed() {
        let settings: Settings = serde_json::from_value(serde_json::json!({
            "values": { "custom_model_id": "gpt-6" },
        }))
        .unwrap();
        let mut models = Models::new(&settings);
        assert!(models.value().is_none(), "the list is still on its way");
        models.list = List::Loaded(Rc::new(vec!["a".into()]));
        assert_eq!(models.value().unwrap(), "gpt-6");
        models.typing = true;
        models.typed = "two words".into();
        assert!(models.value().is_none());
        models.typing = false;
        models.list = List::Unavailable;
        models.typed = "typed".into();
        assert_eq!(models.value().unwrap(), "typed", "no list: by hand");
        let all = ["GPT-6".to_owned(), "claude".to_owned()];
        assert_eq!(matching(&all, " gpt "), ["GPT-6"]);
        assert_eq!(matching(&all, "").len(), 2);
    }
}

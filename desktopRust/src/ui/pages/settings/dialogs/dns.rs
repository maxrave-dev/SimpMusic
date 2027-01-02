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

//! Which server answers the app's Secure DNS questions, each asked a real one while the dialog is open.

use super::{Page, Panel, cancel, change, close, dialog};
use crate::{
    api::{self, settings::Probe},
    components::{
        button::{Button, ButtonKind},
        dialog::{DialogAction, dialog_width},
        effect_controls::caption,
        option_list::OptionRow,
        setting::words,
        text::Text,
        text_field::FormField,
    },
    models::settings::{DnsProvider, Settings, keys},
    t,
    theme::{Theme, typography::Role},
    ui::{pages::settings::page::SettingsPage, session},
};
use gpui_kit::*;
use std::{collections::HashMap, rc::Rc, time::Duration};

const CUSTOM_DNS: &str = "custom";
/// How long typing has to rest before the address is asked.
const TYPING: Duration = Duration::from_millis(600);

pub struct Dns {
    selected: String,
    url: SharedString,
    presets: Rc<Vec<DnsProvider>>,
    /// One without an answer is still being asked.
    answers: HashMap<String, Probe>,
    custom: Option<Probe>,
    testing: bool,
    _tests: Vec<Task<()>>,
    _custom_test: Option<Task<()>>,
}

impl Dns {
    pub fn new(settings: &Settings) -> Self {
        let stored = settings.text(keys::DNS_PROVIDER);
        let known = &settings.options.dns_providers;
        Self {
            selected: if known.iter().any(|it| it.id == stored) {
                stored.to_owned()
            } else {
                String::new()
            },
            url: settings.text(keys::DNS_CUSTOM_URL).to_owned().into(),
            presets: Rc::new(
                known
                    .iter()
                    .filter(|it| it.id != CUSTOM_DNS)
                    .cloned()
                    .collect(),
            ),
            answers: HashMap::new(),
            custom: None,
            testing: false,
            _tests: Vec::new(),
            _custom_test: None,
        }
    }

    fn test_custom(&mut self, cx: &mut Context<SettingsPage>) {
        self.custom = None;
        let url = self.url.trim().to_owned();
        self.testing = !url.is_empty();
        self._custom_test = if self.testing {
            probe(url, TYPING, cx, |dns, answer| {
                dns.custom = Some(answer);
                dns.testing = false;
            })
        } else {
            None
        };
    }

    /// Asks every server again.
    pub fn test_all(&mut self, cx: &mut Context<SettingsPage>) {
        self.answers.clear();
        self._tests = self
            .presets
            .iter()
            .filter_map(|preset| {
                let id = preset.id.clone();
                probe(preset.url.clone(), Duration::ZERO, cx, |dns, answer| {
                    dns.answers.insert(id, answer);
                })
            })
            .collect();
        self.test_custom(cx);
    }

    pub fn dialog(&self, page: &SettingsPage, open: bool, weak: Page) -> AnyElement {
        let store = page.frame.store.clone();
        let done = close(&weak);
        let body = DnsBody {
            selected: self.selected.clone(),
            url: self.url.clone(),
            presets: self.presets.clone(),
            answers: Rc::new(self.answers.clone()),
            custom: self.custom.clone(),
            testing: self.testing,
            page: weak.clone(),
        };
        let (provider, url) = (self.selected.clone(), self.url.clone());
        dialog("secure-dns-dialog", t!(secure_dns), open, &weak)
            .child(move || body.clone())
            .action(cancel(&weak))
            .action(
                DialogAction::new(t!(change), move |window, cx| {
                    let (provider, url) = (provider.clone(), url.clone());
                    store.update(cx, |store, cx| {
                        store.text(keys::DNS_CUSTOM_URL, url, cx);
                        store.text(keys::DNS_PROVIDER, provider, cx);
                    });
                    done(window, cx);
                })
                .disabled(!self.can_keep()),
            )
            .into_any_element()
    }

    /// A server of one's own can be kept only once it has answered.
    fn can_keep(&self) -> bool {
        self.selected != CUSTOM_DNS || self.custom.as_ref().is_some_and(|it| it.millis.is_some())
    }
}

fn failure(reason: &str) -> &'static str {
    match reason {
        "NOT_DOH" => t!(secure_dns_not_doh),
        "NO_ANSWER" => t!(secure_dns_no_answer),
        "TIMEOUT" => t!(secure_dns_timeout),
        _ => t!(secure_dns_unreachable),
    }
}

/// Asks one server a real question, after `wait`.
fn probe(
    url: String,
    wait: Duration,
    cx: &mut Context<SettingsPage>,
    done: impl FnOnce(&mut Dns, Probe) + 'static,
) -> Option<Task<()>> {
    let client = session::client(cx)?;
    Some(cx.spawn(async move |page, cx| {
        cx.background_executor().timer(wait).await;
        let answer = api::settings::probe_dns(&client, &url)
            .await
            .unwrap_or(Probe {
                millis: None,
                failure: None,
            });
        let _ = page.update(cx, |page, cx| {
            if let Some((Panel::Dns(dns), _)) = &mut page.panel {
                done(dns, answer);
                cx.notify();
            }
        });
    }))
}

#[derive(Clone, IntoElement)]
struct DnsBody {
    selected: String,
    url: SharedString,
    presets: Rc<Vec<DnsProvider>>,
    answers: Rc<HashMap<String, Probe>>,
    custom: Option<Probe>,
    testing: bool,
    page: Page,
}

fn edit_dns(page: &Page, cx: &mut App, edit: impl FnOnce(&mut Dns, &mut Context<SettingsPage>)) {
    change(page, cx, |panel, cx| {
        if let Panel::Dns(dns) = panel {
            edit(dns, cx);
        }
    })
}

impl DnsBody {
    fn row(&self, id: &str, name: impl Into<SharedString>) -> OptionRow {
        let (page, chosen) = (self.page.clone(), id.to_owned());
        OptionRow::radio(
            SharedString::from(format!("dns-{id}")),
            name,
            self.selected == id,
            move |_, cx| edit_dns(&page, cx, |dns, _| dns.selected = chosen.clone()),
        )
    }

    /// How the last question to a preset went.
    fn answer(&self, id: &str, cx: &App) -> Text {
        match self.answers.get(id) {
            None => caption(t!(secure_dns_testing), cx),
            Some(Probe {
                millis: Some(millis),
                ..
            }) => caption(t!(secure_dns_millis, millis), cx),
            Some(_) => {
                caption(t!(secure_dns_not_reachable), cx).color(Theme::current(cx).scheme.error)
            }
        }
    }

    fn own_answer(&self, cx: &App) -> Option<Text> {
        let scheme = Theme::current(cx).scheme;
        match &self.custom {
            None => self.testing.then(|| caption(t!(secure_dns_testing), cx)),
            Some(Probe {
                millis: Some(millis),
                ..
            }) => Some(caption(t!(secure_dns_works, millis), cx).color(scheme.primary)),
            Some(probe) => {
                let reason = failure(probe.failure.as_deref().unwrap_or_default());
                Some(caption(reason, cx).color(scheme.error))
            }
        }
    }
}

impl RenderOnce for DnsBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (again, typed) = (self.page.clone(), self.page.clone());
        let primary = Theme::current(cx).scheme.primary;
        let presets = self.presets.clone();
        let mut rows = vec![self.row("", t!(secure_dns_off))];
        rows.extend(presets.iter().map(|preset| {
            self.row(&preset.id, preset.name.clone())
                .trailing(self.answer(&preset.id, cx))
        }));
        rows.push(self.row(CUSTOM_DNS, t!(secure_dns_custom)));
        let own = (self.selected == CUSTOM_DNS).then(|| {
            let failed = self.custom.as_ref().is_some_and(|it| it.millis.is_none());
            div()
                .pt(px(6.))
                .child(
                    FormField::new("dns-url", self.url.clone())
                        .label(t!(secure_dns_custom_url))
                        .placeholder(words::DNS_EXAMPLE)
                        .error(failed)
                        .on_change(move |url, _, cx| {
                            edit_dns(&typed, cx, |dns, cx| {
                                dns.url = url.trim().to_owned().into();
                                dns.test_custom(cx);
                            })
                        }),
                )
                .children(
                    self.own_answer(cx)
                        .map(|answer| div().pt(px(6.)).child(answer)),
                )
        });
        div()
            .w(px(dialog_width(window)))
            .child(Text::new(t!(secure_dns_description)).role(Role::BodySmall))
            .child(
                div().flex().child(
                    Button::new("dns-again", t!(secure_dns_test_again))
                        .kind(ButtonKind::Text)
                        .color(primary)
                        .on_click(move |_, _, cx| edit_dns(&again, cx, Dns::test_all)),
                ),
            )
            .children(rows.into_iter().map(|row| div().py(px(2.)).child(row)))
            .children(own)
    }
}

#[cfg(test)]
mod tests {
    use super::{Dns, Probe, Settings, failure};
    use crate::t;

    #[test]
    fn a_dns_server_of_ones_own_has_to_answer_first() {
        let settings: Settings = serde_json::from_value(serde_json::json!({
            "values": { "doh_provider": "custom", "doh_custom_url": "https://dns.example/q" },
            "options": { "dnsProviders": [
                { "id": "quad9", "name": "Quad9", "url": "https://dns.quad9.net/dns-query" },
                { "id": "custom", "name": "Custom", "url": "" },
            ]},
        }))
        .unwrap();
        let mut dns = Dns::new(&settings);
        assert_eq!(dns.presets.len(), 1, "one's own is no preset");
        assert!(!dns.can_keep());
        dns.custom = Some(Probe {
            millis: None,
            failure: Some("TIMEOUT".into()),
        });
        assert!(!dns.can_keep());
        dns.custom = Some(Probe {
            millis: Some(20),
            failure: None,
        });
        assert!(dns.can_keep());
        dns.custom = None;
        dns.selected = "quad9".into();
        assert!(dns.can_keep(), "a preset is kept without waiting");
        assert_eq!(failure("NOT_DOH"), t!(secure_dns_not_doh));
        assert_eq!(failure(""), t!(secure_dns_unreachable));
    }
}

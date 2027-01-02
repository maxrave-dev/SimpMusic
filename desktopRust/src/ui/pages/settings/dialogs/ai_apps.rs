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

use super::super::{
    ai_apps::{copy_key, copy_text, host_port},
    page::SettingsPage,
};
use super::{Page, Panel, change, close, dialog};
use crate::{
    components::{
        chip::Chip,
        dialog::{DialogAction, dialog_width},
        text::Text,
    },
    models::settings::AiTools,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use serde::Serialize;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ClientApp {
    #[default]
    Claude,
    ChatGpt,
    ClaudeCode,
    Codex,
    Cursor,
    AnotherComputer,
}

impl ClientApp {
    fn tabs() -> [(Self, &'static str); 6] {
        [
            (Self::Claude, "Claude"),
            (Self::ChatGpt, "ChatGPT"),
            (Self::ClaudeCode, "Claude Code"),
            (Self::Codex, "Codex"),
            (Self::Cursor, t!(ai_apps_cursor)),
            (Self::AnotherComputer, t!(ai_apps_another_computer)),
        ]
    }

    fn steps(self) -> impl Iterator<Item = &'static str> {
        match self {
            Self::Claude => [
                Some(t!(ai_apps_claude_open)),
                Some(t!(ai_apps_claude_paste)),
                Some(t!(ai_apps_claude_restart)),
            ],
            Self::ChatGpt => [
                Some(t!(ai_apps_chatgpt_open)),
                Some(t!(ai_apps_chatgpt_paste)),
                Some(t!(ai_apps_chatgpt_restart)),
            ],
            Self::ClaudeCode | Self::Codex => [Some(t!(ai_apps_terminal)), None, None],
            Self::Cursor => [Some(t!(ai_apps_cursor_paste)), None, None],
            Self::AnotherComputer => [
                Some(t!(ai_apps_remote_enable)),
                Some(t!(ai_apps_remote_run)),
                None,
            ],
        }
        .into_iter()
        .flatten()
    }

    pub(super) fn dialog(
        self,
        page: &SettingsPage,
        open: bool,
        weak: Page,
        window: &Window,
    ) -> AnyElement {
        let selected = self;
        let ai = &page.frame.settings.ai_tools;
        let key = ai.key.clone();
        let code: SharedString = self.code(ai, cfg!(windows)).into();
        let copied = code.clone();
        let width = dialog_width(window);
        dialog("connect-ai-app", t!(ai_apps_connect), open, &weak)
            .child({
                let weak = weak.clone();
                move || Body {
                    selected,
                    code: code.clone(),
                    page: weak.clone(),
                    key: key.clone(),
                    width,
                }
            })
            .action(DialogAction::new(
                t!(customactivityoncrash_error_activity_error_details_close),
                close(&weak),
            ))
            .action(
                DialogAction::new(t!(ai_apps_copy), move |_, cx| {
                    copy_text(copied.to_string(), cx)
                })
                .filled()
                .disabled(selected != Self::AnotherComputer && ai.command.is_empty()),
            )
            .into_any_element()
    }

    fn code(self, ai: &AiTools, windows: bool) -> String {
        let command = &ai.command;
        let args = &ai.arguments;
        match self {
            Self::Claude | Self::Cursor => mcp_json(command, args),
            Self::ChatGpt if args.is_empty() => command.clone(),
            Self::ChatGpt | Self::ClaudeCode | Self::Codex => {
                let start = match self {
                    Self::ClaudeCode => "claude mcp add simpmusic -- ",
                    Self::Codex => "codex mcp add simpmusic -- ",
                    _ => "",
                };
                let mut line = format!("{start}{}", quote(command, windows));
                for arg in args {
                    line.push(' ');
                    line.push_str(&quote(arg, windows));
                }
                line
            }
            Self::AnotherComputer => {
                let address = ai
                    .addresses
                    .first()
                    .map_or(t!(ai_apps_address_placeholder), String::as_str);
                let target = host_port(address, ai.port);
                format!(
                    "claude mcp add --transport http simpmusic http://{target}/mcp --header \"Authorization: Bearer <key>\""
                )
            }
        }
    }
}

fn mcp_json(command: &str, args: &[String]) -> String {
    #[derive(Serialize)]
    struct Config<'a> {
        #[serde(rename = "mcpServers")]
        mcp_servers: Servers<'a>,
    }
    #[derive(Serialize)]
    struct Servers<'a> {
        simpmusic: Command<'a>,
    }
    #[derive(Serialize)]
    struct Command<'a> {
        command: &'a str,
        #[serde(skip_serializing_if = "<[String]>::is_empty")]
        args: &'a [String],
    }
    serde_json::to_string_pretty(&Config {
        mcp_servers: Servers {
            simpmusic: Command { command, args },
        },
    })
    .expect("the command and arguments are strings")
}

fn quote(word: &str, windows: bool) -> String {
    if !word.is_empty()
        && word.bytes().all(|ch| {
            ch.is_ascii_alphanumeric() || b"_+-./:".contains(&ch) || windows && ch == b'\\'
        })
    {
        return word.to_owned();
    }
    if windows {
        // PowerShell expands variables even inside double quotes.
        format!(
            "\"{}\"",
            word.replace('`', "``")
                .replace('$', "`$")
                .replace('"', "`\"")
        )
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

#[derive(IntoElement)]
struct Body {
    selected: ClientApp,
    code: SharedString,
    page: Page,
    /// Null while other devices are not let in.
    key: Option<String>,
    width: f32,
}

impl RenderOnce for Body {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = &Theme::current(cx).scheme;
        let tabs = ClientApp::tabs()
            .into_iter()
            .enumerate()
            .map(|(index, (app, label))| {
                let page = self.page.clone();
                Chip::new(("ai-apps-tab", index), label)
                    .compact()
                    .selected(app == self.selected)
                    .on_click(move |_, _, cx| {
                        change(&page, cx, |panel, _| *panel = Panel::AiApps(app))
                    })
            });
        div()
            .w(px(self.width))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex().flex_wrap().gap(px(6.)).children(tabs))
            .child(div().flex().flex_col().gap(px(4.)).children(
                self.selected.steps().enumerate().map(|(i, step)| {
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .child(Text::new(format!("{}.", i + 1)).role(Role::BodySmall)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Text::new(step).role(Role::BodySmall)),
                        )
                }),
            ))
            .child(
                div()
                    .id("ai-apps-code")
                    .test_support()
                    .w_full()
                    .min_w_0()
                    .p(px(12.))
                    .rounded(px(12.))
                    .bg(scheme.surface_container_lowest)
                    .child(
                        Text::new(self.code)
                            .role(Role::BodySmall)
                            .monospace()
                            .align(TextAlign::Left)
                            .color(scheme.on_surface),
                    ),
            )
            .when(self.selected == ClientApp::AnotherComputer, |body| {
                body.children(self.key.map(|key| {
                    div()
                        .flex()
                        .child(copy_key("ai-apps-dialog-copy-key", Some(key)))
                }))
                .child(Text::new(t!(ai_apps_remote_tunnel)).role(Role::BodySmall))
                .child(Text::new(t!(ai_apps_remote_firewall)).role(Role::BodySmall))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{mcp_json, quote};

    #[test]
    fn config_round_trips_paths_and_omits_empty_arguments() {
        let command = r#"C:\Some "music"\simpmusic-mcp.exe"#;
        let args = ["--data".into(), r#"C:\Some path\"#.into()];
        let document = |args: &[String]| {
            serde_json::from_str::<serde_json::Value>(&mcp_json(command, args)).unwrap()
        };
        assert_eq!(
            document(&args)["mcpServers"]["simpmusic"],
            serde_json::json!({"command": command, "args": args})
        );
        assert_eq!(
            document(&[])["mcpServers"]["simpmusic"],
            serde_json::json!({"command": command})
        );
    }

    #[test]
    fn shell_arguments_stay_single_tokens() {
        assert_eq!(quote("mcp", false), "mcp");
        assert_eq!(quote("", false), "''");
        assert_eq!(
            quote("/Music app/It's $HOME", false),
            r"'/Music app/It'\''s $HOME'"
        );
        assert_eq!(
            quote(r"C:\Program Files\SimpMusic\", true),
            r#""C:\Program Files\SimpMusic\""#
        );
        assert_eq!(quote("a`$\"b", true), "\"a```$`\"b\"");
    }
}

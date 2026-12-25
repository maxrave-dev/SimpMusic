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

use super::{
    Act,
    button::{Button, ButtonKind, Clickable},
    dialog::Dialog,
    progress::Progress,
    reveal::Crossfade,
    surface::Surface,
    text::Text,
};
use crate::{
    models::now_playing::Download,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::{rc::Rc, time::Duration};

/// One thing the Info sheet knows of a song: what it is, and under it what it says.
#[derive(IntoElement)]
pub struct SongFact {
    label: SharedString,
    value: Value,
}

enum Value {
    Line(SharedString),
    Text(SharedString),
    Link(SharedString),
    Row(Vec<AnyElement>),
}

impl SongFact {
    /// On one line, which scrolls when it is too long.
    pub fn line(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: Value::Line(value.into()),
        }
    }
    pub fn text(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: Value::Text(value.into()),
        }
    }
    /// An address that opens in the browser.
    pub fn link(label: impl Into<SharedString>, address: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: Value::Link(address.into()),
        }
    }
    pub fn row(label: impl Into<SharedString>, chips: Vec<AnyElement>) -> Self {
        Self {
            label: label.into(),
            value: Value::Row(chips),
        }
    }
}

impl RenderOnce for SongFact {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = Theme::current(cx).sheet_colors().content;
        let id: ElementId = self.label.clone().into();
        let line = |value: SharedString| {
            Text::new(value).role(Role::BodyMedium).lines(1).marquee(
                (id.clone(), "value"),
                u32::MAX,
                Duration::from_millis(1200),
            )
        };
        let middle = || div().w_full().flex().justify_center();
        let value = match self.value {
            Value::Line(value) => middle().px(px(10.)).child(line(value)),
            Value::Text(value) => div().w_full().px(px(10.)).child(
                Text::new(value)
                    .role(Role::BodyMedium)
                    .align(TextAlign::Center),
            ),
            Value::Link(address) => {
                let opened = address.clone();
                let face = div()
                    .relative()
                    .min_w_0()
                    .underline()
                    .child(Text::new(address.clone()).role(Role::BodyMedium).lines(1));
                middle().child(
                    Clickable {
                        id: (id.clone(), "link").into(),
                        label: address,
                        face,
                        ink: content,
                        radius: 0.,
                        dense: true,
                        disabled: false,
                        glass: false,
                        checked: None,
                        click: Some(Box::new(move |_, _, cx| cx.open_url(&opened))),
                    }
                    .render(window, cx)
                    .min_w_0(),
                )
            }
            Value::Row(chips) => middle().px(px(20.)).flex_wrap().gap(px(8.)).children(chips),
        };
        div()
            .w_full()
            .child(
                div().py(px(10.)).child(
                    Text::new(self.label)
                        .role(Role::LabelMedium)
                        .color(content)
                        .align(TextAlign::Center),
                ),
            )
            .child(value)
    }
}

/// How saving the song goes, until the listener has seen how it ended (InfoPlayerBottomSheet).
#[derive(IntoElement)]
pub struct SaveDialog {
    download: Option<Download>,
    done: Act,
}

impl SaveDialog {
    pub fn new(download: Option<Download>, done: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            download,
            done: Rc::new(done),
        }
    }
}

impl RenderOnce for SaveDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (download, done) = (self.download, self.done);
        Dialog::new("save-song")
            .open(download.is_some())
            .label(t!(downloading))
            .child(move || SaveBody(download.clone().unwrap_or_default(), done.clone()))
    }
}

#[derive(IntoElement)]
struct SaveBody(Download, Act);

impl RenderOnce for SaveBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(download, done) = self;
        let colors = Theme::current(cx).sheet_colors();
        let ended = download.is_done || download.is_error;
        let line = |text: String| Text::new(text).role(Role::BodyMedium);
        let (state, said) = if download.is_merging {
            (0, vec![t!(merging_audio_and_video).to_owned()])
        } else if download.is_error {
            (1, vec![t!(error_occurred).to_owned(), download.error])
        } else if download.is_done {
            let place = t!(to_download_folder).replace('"', "");
            (2, vec![format!("{}{place}", t!(downloaded))])
        } else {
            let percent = |part: f32| format!("{}%", part * 100.);
            let mut said = Vec::new();
            if download.audio != 0. {
                said.push(t!(downloading_audio, percent(download.audio)));
            }
            if download.video != 0. {
                said.push(t!(downloading_video, percent(download.video)));
            }
            if download.speed != 0 {
                said.push(t!(download_speed, format!("{} kb/s", download.speed)));
            }
            (3, said)
        };
        let words = div().children(
            said.into_iter()
                .map(|text| div().py(px(5.)).child(line(text))),
        );
        Surface::new()
            .fill(colors.container)
            .content_color(colors.content)
            .radius(16.)
            .elevation(1.)
            .child(
                div()
                    .id("save-song-surface")
                    .test_support()
                    .w(window.viewport_size().width.min(px(560.)))
                    .p(px(20.))
                    .child(Text::new(t!(downloading)).role(Role::HeadlineMedium))
                    .child(
                        div()
                            .mt(px(20.))
                            .flex()
                            .items_center()
                            .gap(px(15.))
                            .children(
                                (!ended)
                                    .then(|| Progress::circular("save-song-spinner", t!(loading))),
                            )
                            .child(Crossfade::new("save-song-words", state, words)),
                    )
                    .children(ended.then(|| {
                        div().mt(px(10.)).flex().child(
                            Button::new("save-song-done", t!(ok))
                                .kind(ButtonKind::Outlined)
                                .on_click(move |_, window, cx| done(window, cx)),
                        )
                    })),
            )
    }
}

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

use super::NowPlaying;
use crate::{
    api::{self, Client},
    components::{
        output::{OutputHeading, OutputRow},
        sheet::Sheet,
    },
    icons::Icon,
    models::now_playing::{Output, OutputKind, Outputs, ReceiverKind},
    t,
    theme::{self, Theme},
    ui::session,
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// Where the sound goes: this computer's own outputs and the receivers of the home network in one list
/// (AppleMusicOutputSheet.kt).
pub(crate) struct OutputSheet {
    now: Entity<NowPlaying>,
    open: bool,
    _changes: Subscription,
}

impl OutputSheet {
    pub(super) fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&now, |this, _, cx| {
                if this.open {
                    cx.notify();
                }
            }),
            now,
            open: false,
        }
    }

    pub(super) fn show(&mut self, cx: &mut Context<Self>) {
        self.watch(true, cx);
    }

    /// Receivers are looked for only while the list is on screen: that keeps the network busy.
    fn watch(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            tell(|client| api::player::watch_outputs(client, open), cx);
            cx.notify();
        }
    }
}

fn tell(tell: impl FnOnce(&Client), cx: &App) {
    if let Some(client) = session::client(cx) {
        tell(&client);
    }
}

/// What to call an output. A name that says nothing, such as the computer's "auto", comes empty, and the kind
/// stands in for it.
pub(super) fn name(output: &Output) -> SharedString {
    if !output.name.trim().is_empty() {
        return output.name.clone().into();
    }
    match output.kind {
        OutputKind::Wired => t!(audio_output_wired),
        OutputKind::Bluetooth => t!(audio_output_bluetooth),
        OutputKind::Usb => t!(audio_output_usb),
        OutputKind::Hdmi => t!(audio_output_hdmi),
        OutputKind::DeviceSpeaker | OutputKind::Other => t!(audio_output_system_default),
    }
    .into()
}

/// How it is connected, when its name does not say so.
fn connection(output: &Output) -> Option<&'static str> {
    let named = !output.name.trim().is_empty();
    match output.kind {
        OutputKind::Bluetooth => Some(t!(audio_output_bluetooth)),
        OutputKind::Usb if named => Some(t!(audio_output_usb)),
        OutputKind::Hdmi if named => Some(t!(audio_output_hdmi)),
        _ => None,
    }
}

fn symbol(kind: OutputKind) -> Icon {
    match kind {
        OutputKind::Wired | OutputKind::Bluetooth | OutputKind::Usb => Icon::Headphones,
        OutputKind::DeviceSpeaker | OutputKind::Hdmi | OutputKind::Other => Icon::Speaker,
    }
}

fn list(outputs: &Outputs, remote: bool, sheet: &WeakEntity<OutputSheet>) -> Div {
    let pick = |pick: fn(&Client, &str), id: String| {
        let sheet = sheet.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            tell(|client| pick(client, &id), cx);
            // A pick is the whole job.
            let _ = sheet.update(cx, |sheet, cx| sheet.watch(false, cx));
        }
    };
    let here = outputs.outputs.iter().map(|output| {
        let playing = output.is_active && !remote;
        let status = if playing {
            Some(t!(audio_output_playing_here))
        } else {
            connection(output)
        };
        OutputRow::new(
            ElementId::Name(format!("output-{}", output.id).into()),
            symbol(output.kind),
            name(output),
            pick(api::player::select_output, output.id.clone()),
        )
        .status(status)
        .selected(playing)
    });
    let there = outputs.receivers.iter().map(|receiver| {
        let status = if receiver.is_connected {
            t!(audio_output_playing_here)
        } else {
            match receiver.kind {
                ReceiverKind::Dlna => t!(cast_protocol_dlna),
                ReceiverKind::Sonos => t!(cast_protocol_sonos),
                ReceiverKind::Fcast => t!(cast_protocol_fcast),
                ReceiverKind::GoogleCast => t!(cast_protocol_google),
            }
        };
        let (connected, connect) = (
            receiver.is_connected,
            pick(api::player::connect_receiver, receiver.id.clone()),
        );
        OutputRow::new(
            ElementId::Name(format!("receiver-{}", receiver.id).into()),
            Icon::MusicCast,
            receiver.name.clone(),
            move |event, window, cx| {
                if !connected {
                    connect(event, window, cx);
                }
            },
        )
        .status(Some(status))
        .selected(connected)
    });
    div()
        .w_full()
        .pb(px(12.))
        .child(OutputHeading::new(t!(audio_output)))
        .children(here)
        .children(
            (!outputs.receivers.is_empty())
                .then(|| OutputHeading::receivers(t!(audio_output_cast))),
        )
        .children(there)
}

impl Render for OutputSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.now.read(cx);
        let (outputs, remote) = (Rc::new(state.outputs.clone()), state.session.is_remote);
        let (sheet, closing) = (cx.weak_entity(), cx.weak_entity());
        theme::scoped(
            Theme::current(cx).force_dark(),
            Sheet::new("output-sheet")
                .label(t!(audio_output))
                .open(self.open)
                .on_dismiss(move |_, cx| {
                    let _ = closing.update(cx, |sheet, cx| sheet.watch(false, cx));
                })
                .child(move || list(&outputs, remote, &sheet)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Output, OutputKind, connection, name};

    #[::core::prelude::v1::test]
    fn an_output_without_a_name_is_called_by_its_kind() {
        let output = |name: &str, kind| Output {
            id: "id".into(),
            name: name.into(),
            kind,
            is_active: false,
        };
        let usb = output("DAC", OutputKind::Usb);
        assert_eq!((&*name(&usb), connection(&usb)), ("DAC", Some("USB audio")));
        let bare = output(" ", OutputKind::Usb);
        assert_eq!((&*name(&bare), connection(&bare)), ("USB audio", None));
        let speaker = output("", OutputKind::DeviceSpeaker);
        assert_eq!(connection(&speaker), None);
        assert_ne!(&*name(&speaker), "");
    }
}

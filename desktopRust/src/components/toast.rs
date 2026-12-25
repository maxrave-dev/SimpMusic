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
    overlay::{Anchor, floating},
    text::Text,
};
use crate::theme::{motion::Motion, typography::Role};
use gpui_kit::{base::TestSupportExt as _, *};
use std::time::{Duration, Instant};

pub const COPIED: &str = "Copied to clipboard"; // OpenUrl.jvm.kt

#[derive(Clone, Copy)]
pub enum ToastDuration {
    Short,
    Long,
}

struct Toast {
    message: SharedString,
    /// When it began to come up, and how far up it already was.
    since: Instant,
    from: f32,
    until: Instant,
}

impl Toast {
    fn shown(&self, now: Instant, still: bool) -> f32 {
        let leaving = now >= self.until;
        if still {
            return if leaving { 0. } else { 1. };
        }
        let sample = |start| Motion::Visibility.sample(now.saturating_duration_since(start));
        if leaving {
            1. - sample(self.until)
        } else {
            self.from + (1. - self.from) * sample(self.since)
        }
    }
}

#[derive(Default)]
pub struct ToastHost {
    current: Option<Toast>,
    timeout: Option<Task<()>>,
    body: Anchor,
}

impl ToastHost {
    pub fn show(
        &mut self,
        message: impl Into<SharedString>,
        duration: ToastDuration,
        cx: &mut Context<Self>,
    ) {
        let duration = Duration::from_millis(match duration {
            ToastDuration::Short => 2000,
            ToastDuration::Long => 4000,
        }); // ToastHost.kt:55–62
        let now = cx.background_executor().now();
        // Over one still there, only the text and the time change; one on its way out turns back (ToastHost.kt:50–63).
        let (since, from) = match &self.current {
            Some(toast) if now < toast.until => (toast.since, toast.from),
            Some(toast) => (now, toast.shown(now, cx.reduce_motion())),
            None => (now, 0.),
        };
        self.current = Some(Toast {
            message: message.into(),
            since,
            from,
            until: now + duration,
        });
        let hold = cx.background_executor().timer(duration);
        let remove = cx
            .background_executor()
            .timer(duration + Duration::from_millis(300));
        self.timeout = Some(cx.spawn(async move |this, cx| {
            hold.await;
            let _ = this.update(cx, |_, cx| cx.notify());
            remove.await;
            let _ = this.update(cx, |this, cx| {
                this.current = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl ToastHost {
    pub(crate) fn stands(&self) -> bool {
        self.current.is_some()
    }
}

impl Render for ToastHost {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(toast) = &self.current else {
            return div().absolute().into_any_element();
        };
        let now = cx.background_executor().now();
        let still = cx.reduce_motion();
        let alpha = toast.shown(now, still).clamp(0., 1.);
        let moving = now >= toast.until
            || now.saturating_duration_since(toast.since) < Duration::from_millis(450);
        if moving && !still && !cx.is_test() {
            w.request_animation_frame();
        }
        let size = w.viewport_size();
        let height = self
            .body
            .bounds()
            .map_or(px(0.), |bounds| bounds.size.height);
        let body = div()
            .absolute()
            .left_0()
            .top(px(0.))
            .w(size.width)
            .h(size.height)
            .flex()
            .items_end()
            .justify_center()
            .pb(px(100.).min(size.height / 2.)) // Platform.kt:19–20
            .child(
                div()
                    .id("toast")
                    .test_support()
                    .role(gpui_kit::Role::Status)
                    .aria_label(toast.message.clone())
                    .relative()
                    .child(self.body.measure())
                    .layer_opacity(alpha)
                    .layer_translate(point(px(0.), height * (1. - alpha)))
                    .max_w((size.width - px(32.)).max(px(1.)))
                    .rounded(px(30.))
                    .bg(black())
                    .px(px(12.))
                    .pt(px(16.))
                    .pb(px(12.))
                    .child(
                        Text::new(toast.message.clone())
                            .role(Role::LabelLarge)
                            .color(white())
                            .align(TextAlign::Center),
                    ),
            ); // ToastHost.kt:104–133
        floating(body, usize::MAX)
    }
}

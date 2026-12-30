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

use super::{Click, button::Clickable, progress::animation_seconds, text::Text};
use crate::{
    api::{RequestFailure, ServerExit},
    effects,
    icons::{Icon, icon},
    t,
    theme::{Theme, motion::cubic_bezier, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, Progress as Behavior},
    prelude::*,
    *,
};

#[derive(IntoElement)]
pub struct OfflineErrorState {
    id: ElementId,
    only: bool,
    retry: Click,
    downloaded: Click,
}
impl OfflineErrorState {
    pub fn new(
        id: impl Into<ElementId>,
        offline_only: bool,
        retry_or_turn_off: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        downloaded: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            only: offline_only,
            retry: Box::new(retry_or_turn_off),
            downloaded: Box::new(downloaded),
        }
    }
}
impl RenderOnce for OfflineErrorState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let (title, subtitle, primary, secondary, first, next) = if self.only {
            (
                t!(offline_only),
                t!(offline_only_home_message),
                t!(listen_to_downloaded),
                t!(turn_off),
                self.downloaded,
                self.retry,
            )
        } else {
            (
                t!(home_offline_title),
                t!(home_offline_subtitle),
                t!(retry),
                t!(listen_to_downloaded),
                self.retry,
                self.downloaded,
            )
        };
        let rtl = LayoutDirection::global(cx).is_rtl();
        let mut action = |slot, label: &'static str, click, primary: bool, leading: bool| {
            let ink = if primary {
                c.background
            } else {
                c.on_background
            };
            Clickable {
                id: (self.id.clone(), slot).into(),
                label: label.into(),
                ink,
                radius: 22.,
                dense: false,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(click),
                face: div()
                    .w_full()
                    .min_h(px(40.))
                    .px(px(12.))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .rounded_full()
                    .when(rtl, |d| d.flex_row_reverse())
                    .when(primary, |d| d.bg(c.on_background))
                    .when(leading, |d| d.child(icon(Icon::Download, 18., ink)))
                    .child(
                        Text::new(label)
                            .role(Role::LabelLarge)
                            .color(ink)
                            .align(TextAlign::Center),
                    ),
            }
            .render(window, cx)
            .w_full()
            .flex()
            .items_center()
        };
        let main = action("primary", primary, first, true, false);
        let alt = action("secondary", secondary, next, false, !self.only);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(420.))
                    .px(px(24.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(icon(Icon::CloudOff, 80., c.on_background.opacity(0.85)))
                    .child(
                        div().mt(px(20.)).child(
                            Text::new(title)
                                .role(Role::TitleLarge)
                                .color(c.on_background)
                                .align(TextAlign::Center),
                        ),
                    )
                    .child(
                        div().mt(px(8.)).child(
                            Text::new(subtitle)
                                .role(Role::BodyMedium)
                                .color(c.on_background.opacity(0.6))
                                .align(TextAlign::Center),
                        ),
                    )
                    .child(div().w_full().mt(px(28.)).child(main))
                    .child(div().w_full().mt(px(4.)).child(alt)),
            )
    }
}

/// Nothing works without the server, so what to do about it stays on the page.
#[derive(IntoElement)]
pub struct ServerStopped(pub ServerExit);
impl RenderOnce for ServerStopped {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        div()
            .id("server-stopped")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(20.))
            .px(px(24.))
            .child(icon(Icon::CloudOff, 80., c.on_background.opacity(0.85)))
            .child(
                div().max_w(px(372.)).child(
                    Text::new(exit_message(self.0))
                        .role(Role::BodyMedium)
                        .color(c.on_background.opacity(0.6))
                        .align(TextAlign::Center),
                ),
            )
    }
}

fn exit_message(reason: ServerExit) -> &'static str {
    match reason {
        ServerExit::Spawn => {
            "Couldn't start the SimpMusic server. Check that Java and the server are installed."
        }
        ServerExit::Exited => {
            "The SimpMusic server stopped. Close this window and open SimpMusic again."
        }
        ServerExit::Duplicate => "SimpMusic is already open. Quit it, then open this again.",
        ServerExit::Timeout => {
            "The SimpMusic server took too long to start. Close this window and try again."
        }
        ServerExit::Early => "The SimpMusic server exited before it was ready.",
    }
}

pub fn request_message(error: anyhow::Error) -> String {
    match error.downcast_ref::<RequestFailure>() {
        Some(RequestFailure::Unreadable) => "The server returned an unreadable response.".into(),
        Some(RequestFailure::Incomplete) => "The server didn't finish its response.".into(),
        Some(RequestFailure::Unreachable) => "Couldn't reach the SimpMusic server.".into(),
        Some(RequestFailure::Status(status)) => format!("The server returned HTTP {status}."),
        None => error.to_string(),
    }
}

/// How a playlist's and a podcast's page tell that they could not be read (PlaylistScreen.kt:1421).
pub fn page_error(message: &str) -> String {
    format!("Error: {message}")
}

#[derive(IntoElement)]
pub struct EndOfPage {
    credit: Option<(i16, SharedString)>,
}
impl EndOfPage {
    pub fn blank() -> Self {
        Self { credit: None }
    }
    pub fn with_credit(year: i16, version: impl Into<SharedString>) -> Self {
        Self {
            credit: Some((year, version.into())),
        }
    }
}
impl RenderOnce for EndOfPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .h(px(280.))
            .pt(px(20.))
            .children(self.credit.map(|(year, version)| {
                effects::group_opacity(
                    Text::new(format!(
                        "@{year} {} {}
maxrave-dev",
                        t!(app_name),
                        t!(version_format, version)
                    ))
                    .role(Role::BodySmall)
                    .align(TextAlign::Center),
                    0.8,
                )
            }))
    }
}

/// Three dots that hop one after the other, for as long as something loads (CenterLoadingBox.kt).
#[derive(IntoElement)]
pub struct LoadingIndicator {
    id: ElementId,
    scale: f32,
}
impl LoadingIndicator {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scale: 1.,
        }
    }
    /// All of it that much smaller, for beside a line of text.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

/// How high a dot stands, from 0 at rest to 1, so many seconds after its own start.
fn hop(seconds: f32) -> f32 {
    // The last dot is down at 1.12, and the dots rest for a second before the next wave.
    let at = seconds.max(0.) % 2.12;
    if at < 0.38 {
        cubic_bezier([0.3, 0., 0.2, 1.], at / 0.38)
    } else {
        1. - cubic_bezier([0.5, 0., 0.6, 1.], ((at - 0.38) / 0.42).min(1.))
    }
}

impl RenderOnce for LoadingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dot_size = 8. * self.scale;
        let t = animation_seconds((self.id.clone(), "hop").into(), window, cx);
        let color = Theme::current(cx).scheme.on_surface;
        Behavior::new(self.id)
            .accessibility_label(t!(loading))
            .w(px(44. * self.scale))
            .h(px(24. * self.scale))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, (), window, _| {
                        for dot in [0., 1., 2.] {
                            let up = hop(t - dot * 0.16);
                            // The dots rest a little under the middle, so the wave as a whole looks centred.
                            let center = b.center()
                                + point(
                                    px((dot - 1.) * dot_size * 2.18),
                                    px(dot_size * (0.3 - up * 1.25)),
                                );
                            window.paint_quad(
                                fill(
                                    Bounds::centered_at(center, size(px(dot_size), px(dot_size))),
                                    color.opacity(0.5 + up / 2.),
                                )
                                .corner_radii(px(dot_size / 2.)),
                            );
                        }
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::hop;

    #[test]
    fn a_dot_hops_once_a_wave_and_rests_until_the_next() {
        // Before its own start a dot waits at rest.
        assert_eq!(hop(-0.32), 0.);
        assert_eq!(hop(0.), 0.);
        assert!((hop(0.38) - 1.).abs() < 0.001);
        assert!(hop(0.15) > 0.1 && hop(0.6) > 0.1);
        assert!(hop(0.81).abs() < 0.001 && hop(2.1).abs() < 0.001);
        assert!((hop(0.15) - hop(2.12 + 0.15)).abs() < 0.001);
    }
}

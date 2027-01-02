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
    button::{Button, ButtonKind},
    overlay::{Content, Dismiss, Keypress, Overlay, Timing},
    progress::Progress,
    surface::Surface,
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{Theme, metrics::DIALOG_RADIUS, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::{rc::Rc, time::Duration};

// Dialog.skiko.kt:76–82,289–297,348–360.
const ENTER: Timing = Timing::new(200, |t| ease_out(t, 0.2));
const EXIT: Timing = Timing::new(100, |t| ease_out(t, 0.1));
fn ease_out(t: Duration, duration: f32) -> f32 {
    1. - (1. - t.as_secs_f32() / duration).powi(2)
}

#[derive(IntoElement)]
pub struct Dialog {
    layer: Overlay,
    content: Option<Content>,
    scrim: f32,
    label: Option<SharedString>,
    alert: bool,
    keys: Option<Keypress>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            layer: Overlay::new(id),
            content: None,
            scrim: 0.6,
            label: None,
            alert: false,
            keys: None,
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.layer.open = open;
        self
    }
    /// Gets what is pressed on the keyboard while it is open, but for Escape.
    pub fn on_key(
        mut self,
        keypress: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.keys = Some(Rc::new(keypress));
        self
    }
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.dismiss = Some(Rc::new(dismiss));
        self
    }
    pub fn on_closed(mut self, closed: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.closed = Some(Rc::new(closed));
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn scrim(mut self, alpha: f32) -> Self {
        self.scrim = alpha;
        self
    }
    pub fn child<E: IntoElement>(mut self, child: impl Fn() -> E + 'static) -> Self {
        self.content = Some(Rc::new(move || child().into_any_element()));
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((frame, content)) =
            self.layer
                .frame((ENTER, EXIT), Theme::current(cx), self.content, w, cx)
        else {
            return div().absolute().into_any_element();
        };
        let viewport = w.viewport_size();
        let max = viewport.width.min(px(560.)); // AlertDialog.kt:409–412
        let alpha = 0.2 + 0.8 * frame.progress;
        let body = div()
            .id("dialog-content")
            .occlude()
            .min_w(max.min(px(280.)))
            .max_w(max)
            .max_h(viewport.height)
            .overflow_y_scroll()
            .layer_opacity(alpha)
            .layer_scale(0.95 + 0.05 * frame.progress)
            .relative()
            .top(px(10. * (1. - frame.progress)))
            .children(content.as_ref().as_ref().map(|content| content()));
        let frame = match self.keys {
            Some(keys) => frame.keys(move |event, window, cx| keys(event, window, cx)),
            None => frame,
        };
        frame.modal(
            if self.alert {
                gpui_kit::Role::AlertDialog
            } else {
                gpui_kit::Role::Dialog
            },
            self.label,
            black().opacity(self.scrim * alpha),
            body,
            w,
        )
    }
}

/// What a dialog's text gets when it asks for the whole width (AlertDialog.kt:409–412, its 24 of padding).
pub fn dialog_width(window: &Window) -> f32 {
    f32::from(window.viewport_size().width).min(560.) - 2. * 24.
}

#[derive(Clone)]
pub struct DialogAction {
    label: SharedString,
    kind: ButtonKind,
    color: Option<Hsla>,
    disabled: bool,
    click: Dismiss,
}
impl DialogAction {
    pub fn new(
        label: impl Into<SharedString>,
        click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            kind: ButtonKind::Text,
            color: None,
            disabled: false,
            click: Rc::new(click),
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn filled(mut self) -> Self {
        self.kind = ButtonKind::Filled;
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(IntoElement)]
pub struct AlertDialog {
    dialog: Dialog,
    content: AlertContent,
}

#[derive(Clone, IntoElement)]
struct AlertContent {
    title: SharedString,
    text: Option<SharedString>,
    icon: Option<Icon>,
    logo: bool,
    plain: bool,
    actions: Vec<DialogAction>,
    /// What its title and its actions are written in, where that is not the usual.
    role: Option<Role>,
    title_role: Option<Role>,
    extra: Option<Content>,
}

impl AlertDialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        let mut dialog = Dialog::new(id).label(title.clone());
        dialog.alert = true;
        Self {
            dialog,
            content: AlertContent {
                title,
                text: None,
                icon: None,
                logo: false,
                plain: false,
                actions: Vec::new(),
                role: None,
                title_role: None,
                extra: None,
            },
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.dialog = self.dialog.open(open);
        self
    }
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dialog = self.dialog.on_dismiss(dismiss);
        self
    }
    pub fn on_closed(mut self, closed: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dialog = self.dialog.on_closed(closed);
        self
    }
    pub fn scrim(mut self, alpha: f32) -> Self {
        self.dialog = self.dialog.scrim(alpha);
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.content.role = Some(role);
        self
    }
    /// For a title that is not written as its actions are.
    pub fn title_role(mut self, role: Role) -> Self {
        self.content.title_role = Some(role);
        self
    }
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.content.text = Some(text.into());
        self
    }
    pub fn plain(mut self) -> Self {
        self.content.plain = true;
        self
    }
    pub fn icon(mut self, symbol: Icon) -> Self {
        self.content.icon = Some(symbol);
        self
    }
    /// The app's own logo in place of an icon.
    pub fn logo(mut self) -> Self {
        self.content.logo = true;
        self
    }
    pub fn action(mut self, action: DialogAction) -> Self {
        self.content.actions.push(action);
        self
    }
    pub fn child<E: IntoElement>(mut self, child: impl Fn() -> E + 'static) -> Self {
        self.content.extra = Some(Rc::new(move || child().into_any_element()));
        self
    }
    /// What stands in it, for a host that draws the layer around it itself.
    pub fn content(self) -> impl IntoElement {
        self.content
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.dialog.child(move || self.content.clone())
    }
}

impl RenderOnce for AlertContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let scheme = &theme.scheme;
        let label = Role::BodyMedium.resolve(&theme, None, None).color;
        let align_center = self.icon.is_some() || self.logo;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let sheet = self.plain.then(|| theme.sheet_colors());
        div()
            .id("alert-dialog-surface")
            .test_support()
            .rounded(px(DIALOG_RADIUS))
            .bg(sheet
                .as_ref()
                .map(|colors| colors.container)
                .or(theme.sheet_container)
                .unwrap_or(scheme.surface_container_high)) // DialogTokens.kt:32
            .p(px(24.))
            .max_h(window.viewport_size().height)
            .flex()
            .flex_col()
            .children(self.icon.map(|symbol| {
                div()
                    .self_center()
                    .mb(px(16.))
                    .child(icon(symbol, 24., scheme.secondary))
            }))
            .when(self.logo, |el| {
                el.child(
                    div().self_center().mb(px(16.)).child(
                        svg()
                            .path("mono")
                            .size(px(48.))
                            .text_color(scheme.secondary),
                    ),
                )
            })
            .children((!self.title.is_empty()).then(|| {
                div()
                    .mb(px(16.))
                    .when(align_center, |el| el.self_center())
                    .child(
                        Text::new(self.title)
                            .role(self.title_role.or(self.role).unwrap_or(Role::TitleSmall)),
                    )
            }))
            .when(self.text.is_some() || self.extra.is_some(), |el| {
                el.child(
                    // Only the text scrolls once the window is too low for all of it.
                    div()
                        .id("dialog-text")
                        .min_h_0()
                        .overflow_y_scroll()
                        .mb(px(24.))
                        .children(self.text.map(|text| Text::new(text).role(Role::BodyMedium)))
                        .children(self.extra.map(|extra| extra())),
                )
            })
            .child(
                // AlertDialog.kt:382–401: the last action stands at the end, and on top once they wrap.
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(8.))
                    .when(!rtl, |el| el.flex_row_reverse())
                    .children(
                        self.actions
                            .into_iter()
                            .enumerate()
                            .rev()
                            .map(|(i, action)| {
                                let click = action.click;
                                let button = Button::new(("dialog-action", i), action.label)
                                    .kind(action.kind)
                                    .role(self.role.unwrap_or(Role::LabelLarge))
                                    .disabled(action.disabled)
                                    .on_click(move |_, w, cx| click(w, cx));
                                match action.color {
                                    Some(ink) => button.color(ink),
                                    None if matches!(action.kind, ButtonKind::Text) => {
                                        button.color(label)
                                    }
                                    None => button,
                                }
                            }),
                    ),
            )
    }
}

#[derive(IntoElement)]
pub struct LoadingDialog {
    dialog: Dialog,
}
impl LoadingDialog {
    pub fn new(id: impl Into<ElementId>, loading: bool, message: impl Into<SharedString>) -> Self {
        let message = message.into();
        Self {
            dialog: Dialog::new(id)
                .open(loading)
                .child(move || LoadingBody(message.clone())),
        }
    }
}
impl RenderOnce for LoadingDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.dialog
    }
}

#[derive(IntoElement)]
struct LoadingBody(SharedString);
impl RenderOnce for LoadingBody {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let loading = t!(loading);
        Surface::new()
            .fill(colors.container)
            .content_color(colors.content)
            .radius(16.)
            .elevation(1.) // LoadingDialog.kt:56–61
            .child(
                div()
                    .id("loading-dialog-surface")
                    .test_support()
                    .w(w.viewport_size().width.min(px(560.))) // LoadingDialog.kt:55, fillMaxWidth in AlertDialog.kt:409
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(20.))
                    .child(Text::new(loading).role(Role::HeadlineMedium))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(15.))
                            .child(Progress::circular("loading-spinner", loading))
                            .child(Text::new(self.0).role(Role::BodyLarge)),
                    ),
            )
    }
}

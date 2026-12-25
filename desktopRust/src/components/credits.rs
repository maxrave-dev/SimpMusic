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

//! The pieces of the credits page (CreditScreen.kt).

use super::{Click, Follow, button::Clickable, guard, rich_text::RichText, text::Text};
use crate::{
    artwork::{Picture, render_image},
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::Button as Behavior, prelude::*, *};
use std::sync::{Arc, OnceLock};

const ICON: f32 = 150.;

/// The app's icon, cut round.
#[derive(IntoElement)]
pub struct AppPortrait;
impl RenderOnce for AppPortrait {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        static IMAGE: OnceLock<Arc<RenderImage>> = OnceLock::new();
        let image = IMAGE.get_or_init(|| {
            let icon = image::load_from_memory(include_bytes!(
                "../../../composeApp/src/commonMain/composeResources/drawable/app_icon.png"
            ))
            .expect("bundled app icon");
            render_image(icon.thumbnail(512, 512).into_rgba8())
        });
        div()
            .size(px(ICON))
            .child(Picture::Image(image.clone()).paint("app-icon", ICON / 2.))
    }
}

/// A name that is a link only by its underline.
#[derive(IntoElement)]
pub struct UnderlinedName {
    pub id: ElementId,
    pub name: SharedString,
    pub click: Click,
}
impl RenderOnce for UnderlinedName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Behavior::new(self.id)
            .role(gpui_kit::Role::Link)
            .accessibility_label(self.name.clone())
            .cursor_pointer()
            .on_click(guard(self.click))
            .child(
                div()
                    .underline()
                    .child(Text::new(self.name).role(Role::BodyMedium)),
            )
    }
}

/// One of the page's links: a text button, with a line under its name where it needs one.
#[derive(IntoElement)]
pub struct CreditLink {
    id: SharedString,
    name: SharedString,
    detail: Option<SharedString>,
    click: Click,
}
impl CreditLink {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            detail: None,
            click: Box::new(move |_, window, cx| click(window, cx)),
        }
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}
impl RenderOnce for CreditLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        // The page gives up the 48 of touch height, and with it the 40 of the button itself.
        let face = div()
            .relative()
            .px(px(12.))
            .py(px(8.))
            .min_w(px(58.))
            .min_h(px(40.))
            .flex()
            .flex_col()
            .justify_center()
            .rounded(px(20.))
            .child(
                Text::new(self.name.clone())
                    .role(Role::LabelLarge)
                    .color(theme.content),
            )
            .children(
                self.detail
                    .map(|detail| Text::new(detail).role(Role::BodySmall)),
            );
        Clickable {
            id: self.id.into(),
            label: self.name,
            face,
            ink: theme.scheme.primary,
            radius: 20.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
    }
}

/// README's legal text, bundled with the app, as multiplatform-markdown-renderer sets it.
#[derive(IntoElement)]
pub struct LegalText {
    open: Follow,
}
impl LegalText {
    pub fn new(open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        Self {
            open: std::rc::Rc::new(open),
        }
    }
}
impl RenderOnce for LegalText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = include_str!(
            "../../../composeApp/src/commonMain/composeResources/files/legal_disclaimer.md"
        );
        // Every line break of the source leaves 2 of room, and so does every block (MarkdownExtension.kt).
        let mut room = 0.;
        let mut blocks = Vec::new();
        for line in text.lines() {
            room += 2.;
            if !line.trim().is_empty() {
                blocks.push((room, line));
                room = 2.;
            }
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .children(blocks.into_iter().enumerate().map(|(i, (room, block))| {
                let id = SharedString::from(format!("legal-{i}"));
                let open = self.open.clone();
                let piece = if let Some(title) = block.strip_prefix("### ") {
                    Text::new(title.to_owned())
                        .role(Role::LabelSmall)
                        .into_any_element()
                } else if let Some(title) = block.strip_prefix("## ") {
                    Text::new(title.to_owned())
                        .role(Role::TitleMedium)
                        .into_any_element()
                } else {
                    RichText::new(id, Role::BodyMedium, block)
                        .on_open(move |url, window, cx| open(url, window, cx))
                        .into_any_element()
                };
                div().w_full().mt(px(room)).child(piece)
            }))
    }
}

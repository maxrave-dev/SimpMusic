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

use super::{Click, button::Clickable, text::Text, tip::Tipped};
use crate::{
    artwork::Picture,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

#[derive(IntoElement)]
pub struct SectionHeaderButton {
    id: ElementId,
    label: SharedString,
    action: Click,
}
impl SectionHeaderButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            action: Box::new(action),
        }
    }
}
impl RenderOnce for SectionHeaderButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        let face = div()
            .min_w(px(58.))
            .px(px(12.))
            .py(px(2.))
            .relative()
            .flex()
            .justify_center()
            .child(
                Text::new(self.label.clone())
                    .role(Role::BodySmall)
                    .color(ink)
                    .lines(1),
            );
        Clickable {
            id: self.id,
            label: self.label,
            face,
            ink,
            radius: 20.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.action),
        }
        .render(window, cx)
    }
}

#[derive(IntoElement)]
pub struct SectionHeader {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    picture: Option<Picture>,
    action: Option<Click>,
    button: Option<SectionHeaderButton>,
    tip: Option<&'static str>,
}
impl SectionHeader {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            picture: None,
            action: None,
            button: None,
            tip: None,
        }
    }
    /// The tip that points at the title.
    pub fn tip(mut self, id: &'static str) -> Self {
        self.tip = Some(id);
        self
    }
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    pub fn avatar(mut self, picture: Picture) -> Self {
        self.picture = Some(picture);
        self
    }
    pub fn button(mut self, button: SectionHeaderButton) -> Self {
        self.button = Some(button);
        self
    }
    pub fn on_open(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}
impl RenderOnce for SectionHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let words = Text::new(self.title.clone())
            .role(Role::HeadlineMedium)
            .color(ink)
            .lines(1);
        let words = match self.tip {
            // As wide as the words alone, which is what the tip cuts out.
            Some(tip) => div()
                .flex()
                .when(rtl, |d| d.flex_row_reverse())
                .child(Tipped::new(tip, words))
                .into_any_element(),
            None => words.into_any_element(),
        };
        let title = div()
            .relative()
            .flex()
            .w_full()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .gap(px(10.))
            .children(self.picture.map(|picture| {
                div()
                    .size(px(36.))
                    .flex_shrink_0()
                    .child(picture.paint((self.id.clone(), "avatar"), 18.))
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .children(
                        self.subtitle
                            .filter(|s| !s.is_empty())
                            .map(|s| Text::new(s).role(Role::BodySmall)),
                    )
                    .child(words),
            );
        let title = if let Some(action) = self.action {
            Clickable {
                id: self.id,
                label: self.title,
                face: title,
                ink,
                radius: 8.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(action),
            }
            .render(window, cx)
            .into_any_element()
        } else {
            title.into_any_element()
        };
        div()
            .flex()
            .w_full()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(div().flex_1().min_w_0().child(title))
            .children(self.button.map(|b| div().flex_shrink_0().child(b)))
    }
}

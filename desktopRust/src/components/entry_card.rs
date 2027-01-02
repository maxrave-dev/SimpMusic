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

use super::{Click, button::Clickable, stats::row, text::Text};
use crate::{
    effects,
    icons::{Icon, icon},
    theme::{
        Theme,
        metrics::{ARTWORK_RADIUS, CARD_RADIUS, shadows},
        typography::Role,
    },
};
use gpui_kit::*;

/// One picture, two lines, and a disc that says what a tap does (WrappedEntryCard.kt).
#[derive(IntoElement)]
pub struct EntryCard {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    symbol: Icon,
    picture: AnyElement,
    click: Click,
}
impl EntryCard {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        symbol: Icon,
        picture: impl IntoElement,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            symbol,
            picture: picture.into_any_element(),
            click: Box::new(click),
        }
    }
}

/// The app's primary disc with a symbol in it.
pub(super) fn disc(symbol: Icon, fill: Hsla, ink: Hsla) -> Div {
    div()
        .size(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(fill)
        .child(icon(symbol, 22., ink))
}

impl RenderOnce for EntryCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        let face = row(cx)
            .relative()
            .w_full()
            .rounded(px(CARD_RADIUS))
            .shadow(shadows(1.))
            .bg(scheme.surface_container_high)
            .p(px(14.))
            .items_center()
            .child(
                effects::clip_corners(div().size(px(68.)).flex_shrink_0(), ARTWORK_RADIUS)
                    .child(self.picture),
            )
            .child(div().w(px(14.)).flex_shrink_0())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        Text::new(self.title.clone())
                            .role(Role::TitleSmall)
                            .color(scheme.on_surface)
                            .lines(1),
                    )
                    .child(
                        Text::new(self.subtitle)
                            .role(Role::BodySmall)
                            .color(scheme.on_surface_variant)
                            .lines(2),
                    ),
            )
            .child(div().w(px(12.)).flex_shrink_0())
            .child(disc(self.symbol, scheme.primary, scheme.on_primary));
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: scheme.on_surface,
            radius: CARD_RADIUS,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full()
    }
}

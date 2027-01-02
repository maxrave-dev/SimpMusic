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

//! What the menu of measured headphones shows: a search, how the list is doing, and the headphones (AutoEqPicker.kt).

use super::{
    Act, effect_controls::caption, progress::Progress, text::Text, text_field::OutlinedTextField,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// What the list is doing, so that it can say so instead of looking empty.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum HeadphoneState {
    #[default]
    Ready,
    /// Nothing on disk yet: the first download has to end before there is a list.
    Downloading,
    /// It failed, and there is nothing on disk to show instead.
    Unavailable,
    /// One was picked, and its curve is on the way.
    Applying,
}

type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct HeadphoneMenu {
    pub query: SharedString,
    pub state: HeadphoneState,
    pub failed: bool,
    pub rows: Vec<HeadphoneRow>,
    pub search: Typed,
}
impl RenderOnce for HeadphoneMenu {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let busy = matches!(
            self.state,
            HeadphoneState::Downloading | HeadphoneState::Applying
        );
        let error = Theme::current(cx).scheme.error;
        let said = |text: Text| div().py(px(12.)).child(text).into_any_element();
        let search = self.search;
        div()
            .w_full()
            .px(px(12.))
            .child(
                OutlinedTextField::new("headphone-search", self.query, t!(equalizer_autoeq_search))
                    .role(Role::BodyMedium)
                    .fill_width()
                    .on_change(move |query, window, cx| search(query, window, cx)),
            )
            .children(busy.then(|| {
                div()
                    .w_full()
                    .pt(px(8.))
                    .child(Progress::linear("headphones-busy", t!(loading)))
            }))
            .children(
                self.failed
                    .then(|| said(caption(t!(equalizer_autoeq_failed), cx).color(error))),
            )
            .child(match self.state {
                HeadphoneState::Downloading => said(caption(t!(equalizer_autoeq_downloading), cx)),
                HeadphoneState::Unavailable => said(caption(t!(equalizer_autoeq_unavailable), cx)),
                _ if self.rows.is_empty() => said(caption(t!(equalizer_autoeq_empty), cx)),
                _ => div()
                    .id("headphones")
                    .test_support()
                    .w_full()
                    .max_h(px(280.))
                    .overflow_y_scroll()
                    .children(self.rows)
                    .into_any_element(),
            })
    }
}

/// A measured headphone. The mark at its end says whether its curve is here already.
#[derive(IntoElement)]
pub struct HeadphoneRow {
    pub id: SharedString,
    pub name: SharedString,
    pub detail: SharedString,
    pub downloaded: bool,
    pub click: Act,
}
impl RenderOnce for HeadphoneRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let click = self.click;
        let (symbol, ink) = if self.downloaded {
            (Icon::DownloadForOffline, c.primary)
        } else {
            (
                Icon::DownloadForOfflineOutlined,
                c.on_surface_variant.opacity(0.4),
            )
        };
        div()
            .id(self.id)
            .test_support()
            .role(gpui_kit::Role::Button)
            .aria_label(self.name.clone())
            .w_full()
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .on_click(move |_, window, cx| click(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.name).role(Role::BodyMedium))
                    .child(
                        Text::new(self.detail)
                            .role(Role::BodySmall)
                            .color(c.on_surface_variant),
                    ),
            )
            .child(icon(symbol, 18., ink))
    }
}

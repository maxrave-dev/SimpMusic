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
    Click, button::Clickable, icon_button::IconButton, pad_inline, take_click, text::Text,
};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

/// Something YouTube suggests while a search is typed (SuggestItemRow).
#[derive(IntoElement)]
pub struct SuggestionRow {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    picture: Picture,
    round: bool,
    open: Click,
}

impl SuggestionRow {
    /// Without a `subtitle` the row says so, in a word the app has no string for.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: Option<SharedString>,
        open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.unwrap_or_else(|| "Unknown".into()),
            picture: Picture::None,
            round: false,
            open: Box::new(open),
        }
    }
    pub fn artwork(mut self, picture: Picture) -> Self {
        self.picture = picture;
        self
    }
    /// Says who made a playlist; one without an author is YouTube Music's own.
    pub fn author(mut self, author: &str) -> Self {
        self.subtitle = if author.is_empty() {
            "YouTube Music".into()
        } else {
            author.to_owned().into()
        };
        self
    }
    /// An artist's picture is a circle.
    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }
}

impl RenderOnce for SuggestionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let ink = theme.scheme.on_surface_variant;
        let face = div()
            .relative()
            .w_full()
            .px(px(16.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(24.))
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(
                div().size(px(40.)).flex_shrink_0().child(
                    self.picture
                        .paint((self.id.clone(), "art"), if self.round { 20. } else { 4. })
                        .row(false),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        Text::new(self.title.clone())
                            .role(Role::LabelSmall)
                            .lines(1),
                    )
                    .children((!self.subtitle.is_empty()).then(|| {
                        Text::new(self.subtitle)
                            .role(Role::BodySmall)
                            .color(ink)
                            .lines(1)
                    })),
            );
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: theme.content,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.open),
        }
        .render(window, cx)
        .w_full()
    }
}

/// A search to run again or to go on writing, by the arrow at its end.
#[derive(IntoElement)]
pub struct QueryRow {
    id: ElementId,
    query: SharedString,
    earlier: bool,
    search: Click,
    write: Click,
}

impl QueryRow {
    pub fn new(
        id: impl Into<ElementId>,
        query: impl Into<SharedString>,
        search: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        write: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            query: query.into(),
            earlier: false,
            search: Box::new(search),
            write: Box::new(write),
        }
    }
    /// One searched for before rather than one YouTube offers.
    pub fn earlier(mut self) -> Self {
        self.earlier = true;
        self
    }
}

impl RenderOnce for QueryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let write = self.write;
        let face = div()
            .relative()
            .w_full()
            .px(px(12.))
            .when(!self.earlier, |d| d.py(px(2.)))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .children(self.earlier.then(|| {
                pad_inline(div(), 0., 24., rtl).flex_shrink_0().child(icon(
                    Icon::History,
                    24.,
                    theme.content,
                ))
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.query.clone()).role(Role::BodyMedium)),
            )
            .child(
                div().flex_shrink_0().child(
                    IconButton::new(
                        (self.id.clone(), "write"),
                        Icon::ArrowOutward,
                        "Search suggestion",
                    )
                    .on_click(move |event, window, cx| {
                        take_click(cx);
                        write(event, window, cx);
                    }),
                ),
            );
        Clickable {
            id: self.id,
            label: self.query,
            face,
            ink: theme.content,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.search),
        }
        .render(window, cx)
        .w_full()
    }
}

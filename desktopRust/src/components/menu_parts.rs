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

//! What the action sheets are made of besides the rows in `sheet.rs`.

use super::{
    Click, button::Clickable, heart::HeartCheckBox, icon_button::IconButton, overlay::Dismiss,
    switch::Switch, take_click, text::Text,
};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    t,
    theme::{Theme, color::SEED, metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// The bar at the top of a sheet, with the room over and under it.
#[derive(IntoElement)]
pub struct SheetGrip {
    width: f32,
    above: f32,
    below: f32,
    faint: bool,
}
impl SheetGrip {
    pub fn new(width: f32, above: f32, below: f32) -> Self {
        Self {
            width,
            above,
            below,
            faint: false,
        }
    }
    pub fn faint(mut self) -> Self {
        self.faint = true;
        self
    }
}
impl RenderOnce for SheetGrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        div()
            .w_full()
            .flex()
            .flex_shrink_0()
            .justify_center()
            .pt(px(self.above))
            .pb(px(self.below))
            .child(
                div()
                    .w(px(self.width))
                    .h(px(4.))
                    .rounded_full()
                    .bg(if self.faint {
                        colors.disabled
                    } else {
                        colors.handle
                    }),
            )
    }
}

/// Grip, title and close (LyricsSourcesSheet.kt:227–251).
#[derive(IntoElement)]
pub struct SheetTitle {
    title: SharedString,
    close: Click,
}
impl SheetTitle {
    pub fn new(
        title: impl Into<SharedString>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            close: Box::new(close),
        }
    }
}
impl RenderOnce for SheetTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = Theme::current(cx).sheet_colors().content;
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .flex_shrink_0()
            .child(SheetGrip::new(32., 8., 6.))
            .child(
                super::pad_inline(div(), 20., 8., rtl)
                    .flex()
                    .items_center()
                    .when(rtl, |el| el.flex_row_reverse())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Text::new(self.title).role(Role::TitleMedium).color(content)),
                    )
                    .child(
                        IconButton::new("sheet-close", Icon::Close, t!(cancel))
                            .color(content)
                            .on_click(self.close),
                    ),
            )
    }
}

/// CheckBoxActionButton (ModalBottomSheet.kt:2330–2383).
#[derive(IntoElement)]
pub struct LikeRow {
    id: ElementId,
    liked: bool,
    toggle: Dismiss,
}
impl LikeRow {
    pub fn new(
        id: impl Into<ElementId>,
        liked: bool,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            liked,
            toggle: Rc::new(toggle),
        }
    }
}
impl RenderOnce for LikeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = Theme::current(cx).sheet_colors().content;
        let label = if self.liked { t!(liked) } else { t!(like) };
        let heart = self.toggle.clone();
        let face = div()
            .w_full()
            .px(px(20.))
            .flex()
            .items_center()
            .gap(px(10.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div().p(px(10.)).child(
                    HeartCheckBox::new((self.id.clone(), "heart"), self.liked)
                        .size(30.)
                        .tint(content)
                        .on_click(move |_, window, cx| {
                            take_click(cx);
                            heart(window, cx);
                        }),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(label).role(Role::TitleSmall).color(content)),
            );
        Clickable {
            id: self.id,
            label: label.into(),
            face,
            ink: content,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: Some(self.liked),
            click: Some(Box::new(move |_, window, cx| (self.toggle)(window, cx))),
        }
        .render(window, cx)
        .w_full()
    }
}

/// One playlist or artist to choose.
#[derive(IntoElement)]
pub struct PickRow {
    id: ElementId,
    symbol: Icon,
    label: SharedString,
    pad: f32,
    ink: Option<Hsla>,
    held: bool,
    click: Click,
}
impl PickRow {
    /// ModalBottomSheet.kt:3107–3154; one that is `held` has the song already.
    pub fn playlist(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        held: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            symbol: if held { Icon::Done } else { Icon::PlaylistAdd },
            label: label.into(),
            pad: 12.,
            ink: None,
            held,
            click: Box::new(click),
        }
    }
    /// ModalBottomSheet.kt:3206–3230
    pub fn artist(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cx: &App,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            symbol: Icon::PeopleAlt,
            pad: 20.,
            ink: Some(Theme::current(cx).content),
            ..Self::playlist(id, label, false, click)
        }
    }
}
impl RenderOnce for PickRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let ink = self.ink.unwrap_or(if self.held {
            colors.disabled
        } else {
            colors.content
        });
        let face = div()
            .w_full()
            .p(px(self.pad))
            .flex()
            .items_center()
            .gap(px(10.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(icon(self.symbol, 24., colors.content))
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(self.label.clone())
                        .role(Role::LabelSmall)
                        .color(ink),
                ),
            );
        div().w_full().flex_shrink_0().child(
            Clickable {
                id: self.id,
                label: self.label,
                face,
                ink: colors.content,
                radius: 0.,
                dense: true,
                disabled: self.held,
                glass: false,
                checked: self.held.then_some(true),
                click: Some(self.click),
            }
            .render(window, cx)
            .w_full(),
        )
    }
}

/// ModalBottomSheet.kt:3693–3719
#[derive(IntoElement)]
pub struct SortRow {
    id: ElementId,
    label: SharedString,
    selected: bool,
    click: Click,
}
impl SortRow {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected,
            click: Box::new(click),
        }
    }
}
impl RenderOnce for SortRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = Theme::current(cx).sheet_colors().content;
        let seed: Hsla = rgb(SEED).into();
        let face = div()
            .w_full()
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(self.label.clone())
                        .role(Role::LabelMedium)
                        .regular()
                        .color(if self.selected { seed } else { content }),
                ),
            )
            .child(
                div()
                    .size(px(32.))
                    .flex_shrink_0()
                    .when(self.selected, |el| el.child(icon(Icon::Done, 32., seed))),
            );
        div().w_full().py(px(4.)).child(
            Clickable {
                id: self.id,
                label: self.label,
                face,
                ink: content,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: Some(self.selected),
                click: Some(self.click),
            }
            .render(window, cx)
            .w_full(),
        )
    }
}

/// A song or an artist and whether it is blocked (BlockedContentSheets.kt:236–289).
#[derive(IntoElement)]
pub struct BlockRow {
    id: ElementId,
    artist: bool,
    title: SharedString,
    subtitle: SharedString,
    picture: Picture,
    blocked: bool,
    change: super::Change,
}
impl BlockRow {
    pub fn new(
        id: impl Into<ElementId>,
        artist: bool,
        title: impl Into<SharedString>,
        picture: Picture,
        blocked: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            artist,
            title: title.into(),
            subtitle: if artist { t!(artist) } else { t!(song) }.into(),
            picture,
            blocked,
            change: Box::new(change),
        }
    }
}
impl RenderOnce for BlockRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let radius = if self.artist { 20. } else { ARTWORK_RADIUS };
        let has_picture = !matches!(self.picture, Picture::None);
        div()
            .w_full()
            .px(px(20.))
            .py(px(8.))
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius))
                    .bg(colors.handle)
                    .child(icon(
                        if self.artist {
                            Icon::Person
                        } else {
                            Icon::MusicNote
                        },
                        20.,
                        colors.content,
                    ))
                    .when(has_picture, |el| {
                        el.child(
                            div()
                                .absolute()
                                .inset_0()
                                .child(self.picture.paint((self.id.clone(), "picture"), radius)),
                        )
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(px(14.))
                    .mr(px(12.))
                    .when(LayoutDirection::global(cx).is_rtl(), |el| {
                        el.ml(px(12.)).mr(px(14.))
                    })
                    .child(
                        Text::new(self.title.clone())
                            .role(Role::TitleSmall)
                            .color(colors.content)
                            .lines(1),
                    )
                    .child(
                        Text::new(self.subtitle)
                            .role(Role::BodySmall)
                            .color(colors.subtitle)
                            .lines(1),
                    ),
            )
            .child(
                Switch::new(self.id, self.title)
                    .checked(self.blocked)
                    .on_change(self.change),
            )
    }
}

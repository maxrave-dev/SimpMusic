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

use super::{Click, button::Clickable, text::Text};
use crate::{
    artwork::{Picture, playlist_gradient},
    icons::{Icon, icon},
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

#[derive(IntoElement)]
pub struct LibraryHeader {
    pub face: Div,
    pub selected: bool,
    pub click: Click,
}

impl RenderOnce for LibraryHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        Clickable {
            id: "nav-library".into(),
            label: crate::t!(your_library).into(),
            face: self.face,
            ink: if self.selected {
                scheme.primary
            } else {
                scheme.on_surface
            },
            radius: 24.,
            dense: true,
            disabled: false,
            glass: self.selected,
            checked: self.selected.then_some(true),
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full()
    }
}

pub enum Cover {
    Picture(Picture),
    Gradient(SharedString),
    Pinned(Icon, Hsla),
}

#[derive(IntoElement)]
pub struct LibraryRow {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: String,
    pub cover: Cover,
    pub round: bool,
    pub pinned: bool,
    pub playing: bool,
    pub collapsed: bool,
    pub click: Option<Click>,
}

impl RenderOnce for LibraryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let radius = if self.round { 24. } else { 4. };
        let tile = div()
            .relative()
            .size(px(48.))
            .flex_shrink_0()
            .rounded(px(radius));
        let tile = match self.cover {
            Cover::Picture(picture) => tile.child(
                picture
                    .paint((ElementId::from(self.id.clone()), "cover"), radius)
                    .row(false),
            ),
            Cover::Gradient(title) => {
                let (a, b) = playlist_gradient(&title);
                tile.bg(linear_gradient(
                    135.,
                    linear_color_stop(a, 0.),
                    linear_color_stop(b, 1.),
                ))
            }
            Cover::Pinned(symbol, tint) => tile
                .bg(c.surface_container_highest)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbol, 24., tint)),
        };
        let ink = if self.playing {
            c.primary
        } else {
            c.on_surface
        };
        let row = div()
            .relative()
            .w_full()
            .h(px(56.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |d| d.flex_row_reverse())
            .when(!self.collapsed, |d| d.px(px(8.)))
            .child(tile)
            .when(!self.collapsed, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Text::new(self.title.clone())
                                .role(Role::BodyMedium)
                                .color(ink)
                                .lines(1),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .min_w_0()
                                .when(rtl, |d| d.flex_row_reverse())
                                .children(self.pinned.then(|| {
                                    icon(Icon::PushPin, 14., c.primary).with_transformation(
                                        Transformation::rotate(Radians(30_f32.to_radians())),
                                    )
                                }))
                                .child(div().min_w_0().child(
                                    Text::new(self.subtitle).role(Role::BodySmall).lines(1),
                                )),
                        ),
                )
                .children(self.playing.then(|| icon(Icon::VolumeUp, 18., c.primary)))
            });
        div().mx(px(if self.collapsed { 12. } else { 8. })).child(
            Clickable {
                id: self.id.into(),
                label: self.title,
                face: row,
                ink,
                radius: 8.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: self.click,
            }
            .render(window, cx)
            .w_full(),
        )
    }
}

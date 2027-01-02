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

//! A tile of Home's Speed dial, and where each stands (SpeedDial.kt).

use super::{
    Click,
    media_card::{MenuAction, OnFocus, card_focus, card_motion, hover_play, item_button},
    text::Text,
};
use crate::{
    artwork::{Picture, playlist_gradient},
    effects::{self, ControlInteraction},
    icons::{Icon, icon},
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

pub const TILE: f32 = 112.;
pub const GAP: f32 = 8.;
/// From one tile to the next.
pub const STEP: f32 = TILE + GAP;
const RADIUS: f32 = 4.;

/// How many stand beside each other in `width`.
pub fn columns(width: f32) -> usize {
    (((width + GAP) / STEP) as usize).max(1)
}

/// What stands in each column, of two rows that are read across, one windowful of `columns` after another, as the pages
/// on a phone are. All in one row where that is enough. None is an empty place.
pub fn cells(count: usize, columns: usize) -> Vec<[Option<usize>; 2]> {
    if count <= columns {
        return (0..count).map(|index| [Some(index), None]).collect();
    }
    (0..count)
        .step_by(columns * 2)
        .flat_map(|start| {
            let end = (start + columns * 2).min(count);
            let across = (end - start).div_ceil(2);
            (start..start + across)
                .map(move |index| [Some(index), Some(index + across).filter(|at| *at < end)])
        })
        .collect()
}

/// What a tile shows.
pub enum Cover {
    Picture(Picture),
    /// An artist, who is round everywhere.
    Round(Picture),
    /// The colours a playlist of this app without a picture has everywhere, by its title.
    Gradient,
}

#[derive(IntoElement)]
pub struct SpeedDialTile {
    id: ElementId,
    title: SharedString,
    cover: Cover,
    opens: bool,
    pinned: bool,
    /// The bars that move with the song, while it is this one that plays.
    playing: Option<AnyView>,
    open: Option<Click>,
    play: Option<Click>,
    menu: Option<MenuAction>,
    on_focus: Option<OnFocus>,
}

impl SpeedDialTile {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, cover: Cover) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            cover,
            opens: false,
            pinned: false,
            playing: None,
            open: None,
            play: None,
            menu: None,
            on_focus: None,
        }
    }
    /// An arrow says that it opens a page instead of playing.
    pub fn opens_page(mut self, opens: bool) -> Self {
        self.opens = opens;
        self
    }
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }
    pub fn playing(mut self, bars: Option<AnyView>) -> Self {
        self.playing = bars;
        self
    }
    pub fn on_open(mut self, open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Box::new(open));
        self
    }
    pub fn on_play(mut self, play: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.play = Some(Box::new(play));
        self
    }
    pub fn on_menu(
        mut self,
        menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(menu));
        self
    }
    /// Hears, each time it is drawn, whether the keyboard's focus is on it.
    pub(crate) fn on_focus(mut self, hear: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_focus = Some(Box::new(hear));
        self
    }
}

impl RenderOnce for SpeedDialTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        // What stands on the picture is on a dark foot in either theme.
        let dark = theme.force_dark().scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let focus = card_focus(&self.id, window, cx);
        let focused = focus.contains_focused(window, cx);
        if let Some(hear) = &self.on_focus {
            hear(focused, window, cx);
        }
        let active = self.play.is_some()
            && (interaction.hovered(cx) || focused && window.last_input_was_keyboard());
        let progress = card_motion(&self.id, active, window, cx);
        let art = (self.id.clone(), "art");
        let cover = match self.cover {
            Cover::Picture(picture) => {
                effects::hover_zoom(picture.paint(art, RADIUS), RADIUS, progress)
            }
            Cover::Round(picture) => {
                let across = TILE * 0.86;
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(across))
                            .child(picture.paint(art, across / 2.)),
                    )
            }
            Cover::Gradient => {
                let (from, to) = playlist_gradient(&self.title);
                div().size_full().rounded(px(RADIUS)).bg(linear_gradient(
                    135.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
            }
        };
        let foot = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .px(px(7.))
            .pb(px(5.))
            .child(
                div()
                    .w_full()
                    .min_h(px(16.))
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(self.title.clone())
                                .role(Role::BodySmall)
                                .color(dark.on_surface)
                                .lines(1),
                        ),
                    )
                    .map(|foot| match self.playing {
                        Some(bars) => {
                            foot.child(div().w(px(18.)).h(px(12.)).flex_shrink_0().child(bars))
                        }
                        None => foot.children(self.opens.then(|| {
                            icon(Icon::ArrowForwardIos, 9., dark.on_surface.opacity(0.85))
                        })),
                    }),
            );
        let pin = self.pinned.then(|| {
            div()
                .absolute()
                .top(px(5.))
                .when(rtl, |d| d.left(px(5.)))
                .when(!rtl, |d| d.right(px(5.)))
                .size(px(22.))
                .rounded_full()
                .bg(black().opacity(0.55))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    icon(Icon::PushPin, 13., dark.on_surface)
                        .with_transformation(Transformation::rotate(Radians(30_f32.to_radians()))),
                )
        });
        let layer = interaction.layer(
            super::state_shape(RADIUS),
            theme.scheme.on_surface,
            window,
            cx,
        );
        let face = div()
            .size(px(TILE))
            .relative()
            .rounded(px(RADIUS))
            .bg(theme.scheme.surface_container)
            .child(cover)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(TILE * 0.52))
                    .child(effects::foot_scrim(black().opacity(0.82), RADIUS)),
            )
            .child(foot)
            .children(pin)
            .child(layer);
        let control = item_button(
            self.id.clone(),
            self.title,
            face,
            self.open,
            self.menu.clone(),
            self.menu,
            &interaction,
            window,
            cx,
        );
        let play = hover_play(
            (self.id, "play").into(),
            32.,
            progress,
            active,
            self.play,
            &theme,
            window,
            cx,
        );
        div()
            .track_focus(&focus)
            .relative()
            .size(px(TILE))
            .flex_shrink_0()
            .child(control)
            .children(play.map(|play| div().absolute().inset_0().child(play)))
    }
}

#[cfg(test)]
mod tests {
    use super::{GAP, STEP, columns};

    /// The same values as in SpeedDialCellsTest.kt, which counts from one.
    #[test]
    fn two_rows_are_read_across_one_windowful_after_another() {
        let cells = |count, columns| {
            let flat = super::cells(count, columns).into_iter().flatten();
            flat.map(|at| at.map_or(0, |at| at + 1)).collect::<Vec<_>>()
        };
        assert_eq!(cells(12, 5), [1, 6, 2, 7, 3, 8, 4, 9, 5, 10, 11, 12]);
        assert_eq!(cells(7, 5), [1, 5, 2, 6, 3, 7, 4, 0]);
        assert_eq!(cells(5, 2), [1, 3, 2, 4, 5, 0]);
        // One row.
        assert_eq!(cells(3, 5), [1, 0, 2, 0, 3, 0]);
        assert!(cells(0, 5).is_empty());
    }

    #[test]
    fn as_many_stand_beside_each_other_as_fit_whole() {
        assert_eq!(columns(677.), 5);
        assert_eq!(columns(5. * STEP - GAP), 5);
        assert_eq!(columns(50.), 1);
    }
}

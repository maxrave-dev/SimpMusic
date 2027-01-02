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

//! The top five as one block of pictures, the first twice the size of the rest (FiveImagesComponent.kt).

use super::{Click, button::Clickable, stats::row, text::Text};
use crate::{
    artwork::Picture,
    effects,
    theme::{metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::*;
use std::time::Duration;

pub struct Tile {
    id: ElementId,
    picture: Picture,
    title: SharedString,
    subtitle: SharedString,
    third: Option<SharedString>,
    click: Click,
}
impl Tile {
    pub fn new(
        id: impl Into<ElementId>,
        picture: Picture,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            picture,
            title: title.into(),
            subtitle: subtitle.into(),
            third: None,
            click: Box::new(click),
        }
    }
    pub fn third(mut self, text: impl Into<SharedString>) -> Self {
        self.third = Some(text.into());
        self
    }

    fn draw(self, ratio: f32, window: &mut Window, cx: &mut App) -> Div {
        let line = |name: &'static str, text: SharedString, role: Role| {
            Text::new(text).role(role).marquee(
                (self.id.clone(), name),
                u32::MAX,
                Duration::from_millis(1200),
            )
        };
        let labels = div()
            .absolute()
            .bottom(px(12.))
            .left(px(12.))
            .right(px(12.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(line("title", self.title.clone(), Role::LabelSmall).color(white()))
            .child(line("subtitle", self.subtitle, Role::BodySmall).color(white()))
            .children(self.third.map(|text| line("third", text, Role::BodySmall)));
        let face = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(self.picture.paint((self.id.clone(), "art"), 0.).bare())
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(effects::scrim(black().opacity(0.), black())),
            )
            .child(labels);
        div().relative().w_full().aspect_ratio(ratio).child(
            div().absolute().inset_0().child(
                Clickable {
                    id: self.id,
                    label: self.title,
                    face,
                    ink: white(),
                    radius: 0.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(self.click),
                }
                .render(window, cx)
                .size_full(),
            ),
        )
    }
}

#[derive(IntoElement)]
pub struct Mosaic {
    tiles: Vec<Tile>,
    wide: bool,
}
impl Mosaic {
    pub fn new(tiles: Vec<Tile>) -> Self {
        Self { tiles, wide: false }
    }
    /// The first beside the others instead of over them, half as tall as the block is wide.
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }
}

/// How many tiles stand in each row under or beside the first, leaving no gap at any count.
fn rows(rest: usize, wide: bool) -> Vec<usize> {
    if wide {
        return match rest {
            0 => vec![],
            1 => vec![1],
            2 => vec![1, 1],
            3 => vec![1, 2],
            _ => vec![2, 2],
        };
    }
    let mut rows = vec![2; rest / 2];
    rows.extend((rest % 2 == 1).then_some(1));
    rows
}

impl RenderOnce for Mosaic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wide = self.wide;
        let mut tiles = self.tiles.into_iter();
        let Some(first) = tiles.next() else {
            return div();
        };
        let rest = tiles.len();
        let beside = wide && rest > 0;
        let first = first.draw(if beside { 1. } else { 2. }, window, cx);
        let mut others = div().flex().flex_col();
        for count in rows(rest, wide) {
            // One tile alone beside the first is as tall as it.
            let ratio = if count == 2 || (beside && rest == 1) {
                1.
            } else {
                2.
            };
            let mut line = row(cx).w_full();
            for tile in tiles.by_ref().take(count) {
                line = line.child(div().flex_1().min_w_0().child(tile.draw(ratio, window, cx)));
            }
            others = others.child(line);
        }
        let block = if beside {
            row(cx)
                .child(div().flex_1().min_w_0().child(first))
                .child(others.flex_1().min_w_0())
        } else {
            div().flex().flex_col().child(first).child(others)
        };
        effects::clip_corners(block.w_full(), ARTWORK_RADIUS)
    }
}

#[cfg(test)]
mod tests {
    use super::rows;

    #[test]
    fn every_count_fills_the_block() {
        for (count, under, beside) in [
            (0, vec![], vec![]),
            (1, vec![1], vec![1]),
            (2, vec![2], vec![1, 1]),
            (3, vec![2, 1], vec![1, 2]),
            (4, vec![2, 2], vec![2, 2]),
        ] {
            assert_eq!(rows(count, false), under);
            assert_eq!(rows(count, true), beside);
            assert_eq!(under.iter().sum::<usize>(), count);
        }
    }
}

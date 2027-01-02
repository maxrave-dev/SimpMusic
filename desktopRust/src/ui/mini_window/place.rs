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

//! Where the window of the mini player stands, kept from one start of the app to the next.

use super::{Floating, LEAST};
use crate::{api, components::mini_window::MiniLayout, ui::session};
use gpui_kit::*;

/// What the settings say, until the window has stood somewhere else.
pub(in crate::ui) fn restore_bounds(value: &str, cx: &mut App) {
    let floating = cx.default_global::<Floating>();
    if floating.bounds.is_none() {
        floating.bounds = parsed(value);
    }
}

/// Four numbers: left, top, width and height.
fn parsed(value: &str) -> Option<Bounds<Pixels>> {
    let numbers: Vec<f32> = value
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [x, y, width, height] = numbers[..] else {
        return None;
    };
    let sound = [x, y, width, height]
        .iter()
        .all(|number| number.is_finite());
    (sound && width >= LEAST.0 && height >= LEAST.1).then_some(Bounds::new(
        point(px(x), px(y)),
        size(px(width), px(height)),
    ))
}

/// How high the cover, a line of the lyrics and the bar under them are together. In a lower window they are smaller.
const WHOLE: f32 = 130.;

/// Where it opens: where it stood, or in the bottom right corner of the screen. High enough for what is in it, unless
/// it is so narrow that only the buttons are.
pub(super) fn bounds(cx: &App) -> Bounds<Pixels> {
    let stood = cx.try_global::<Floating>();
    let stood = stood.and_then(|floating| floating.bounds);
    stood
        .and_then(|bounds| Some((bounds, screen_of(bounds, cx)?)))
        .map(|(mut bounds, screen)| {
            let narrow =
                MiniLayout::for_size(bounds.size.width.into(), WHOLE) == MiniLayout::Compact;
            if !narrow && bounds.size.height < px(WHOLE) {
                bounds.size.height = px(WHOLE);
                // What stood at the bottom of the screen grows upwards.
                bounds.origin.y = bounds.origin.y.min(screen.bottom() - bounds.size.height);
            }
            bounds
        })
        .unwrap_or_else(|| {
            let size = size(px(400.), px(WHOLE));
            cx.primary_display().map_or_else(
                || Bounds::centered(None, size, cx),
                |display| {
                    let corner = display.visible_bounds().bottom_right();
                    Bounds::new(corner - point(size.width, size.height), size)
                },
            )
        })
}

/// The screen it can be seen on. It can outlive the monitor the listener put it on.
fn screen_of(bounds: Bounds<Pixels>, cx: &App) -> Option<Bounds<Pixels>> {
    let mut screens = cx
        .displays()
        .into_iter()
        .map(|display| display.visible_bounds());
    screens.find(|screen| {
        bounds.left() + px(100.) <= screen.right()
            && bounds.right() - px(100.) >= screen.left()
            && bounds.top() >= screen.top()
            && bounds.top() + px(24.) <= screen.bottom()
    })
}

pub(super) fn remember(bounds: WindowBounds, screen: Option<DisplayId>, cx: &mut App) {
    let WindowBounds::Windowed(bounds) = bounds else {
        return;
    };
    let floating = cx.default_global::<Floating>();
    floating.screen = screen;
    if floating.bounds.replace(bounds) == Some(bounds) {
        return;
    }
    if let Some(client) = session::client(cx) {
        let numbers = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ];
        let value = numbers.map(|side| f32::from(side).to_string()).join(",");
        api::settings::keep_mini_window(&client, &value);
    }
}

#[cfg(test)]
mod tests {
    use super::{parsed, px};

    #[::core::prelude::v1::test]
    fn what_was_kept_may_lie_on_a_monitor_left_of_the_first_one_but_must_make_a_window() {
        let bounds = parsed("-415,80,428,76").unwrap();
        assert_eq!(bounds.origin.x, px(-415.));
        assert_eq!(bounds.size.width, px(428.));
        for broken in [
            "",
            "NaN,80,428,76",
            "0,0,199,76",
            "0,0,400,55",
            "0,0,400,56,0",
        ] {
            assert!(parsed(broken).is_none(), "{broken}");
        }
    }
}

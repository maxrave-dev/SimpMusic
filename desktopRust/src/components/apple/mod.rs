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

//! What the Apple Music style of Now Playing is made of (ui/screen/player/content/applemusic).

mod canvas;
mod dock;
mod ground;
mod header;
mod lyrics;
mod playback;
mod queue;
mod strip;

pub use canvas::{CanvasRow, CanvasShades};
pub use dock::{Dock, DockAction, FloatingButton, Tab};
pub use ground::MeshPage;
pub use header::{CompactHeader, HeaderActions, TitleRow};
pub use lyrics::LyricsPage;
pub use playback::{ThinSeekBar, Times, Transport};
pub use queue::{ContinuePlaying, QueuePills};
pub use strip::{LyricStrip, StripLine, StripWord};

use super::{
    Click,
    button::{Clickable, swelling},
};
use crate::{
    icons::{Icon, icon},
    theme::{Theme, color::lerp},
};
use gpui_kit::*;

const GUTTER: f32 = 20.;
/// How far a button grows under the finger; a wide one would run into the next.
const SWELL: f32 = 1.35;
const WIDE_SWELL: f32 = 1.08;

/// Artist, times and captions: a veil of white, which stays lighter than any page under it.
fn secondary() -> Hsla {
    white().opacity(0.55)
}

/// The colours this style takes from the cover.
#[derive(Clone, Copy)]
pub struct Tones {
    seed: Hsla,
    /// Of what is on: a light ground, and dark on it.
    container: Hsla,
    content: Hsla,
}

impl Tones {
    /// Out of a player's accent, which is black while no cover has been read.
    pub fn of(accent: Hsla) -> Self {
        let seed = if accent == black() {
            Theme::seed()
        } else {
            accent
        };
        Self {
            seed,
            container: lerp(seed, white(), 0.75),
            content: lerp(seed, black(), 0.6),
        }
    }

    /// What a page of this style ends in at its foot.
    pub fn foot(self) -> Hsla {
        self.page(1.)
    }

    /// The page's gradient at this share of its height, always the cover's own colour darkened.
    fn page(self, fraction: f32) -> Hsla {
        let dark = |by: f32| lerp(self.seed, black(), by);
        if fraction <= 0.48 {
            lerp(dark(0.05), dark(0.32), (fraction / 0.48).clamp(0., 1.))
        } else {
            lerp(
                dark(0.32),
                dark(0.78),
                ((fraction - 0.48) / 0.52).clamp(0., 1.),
            )
        }
    }
}

/// A round button, `size` across, that swells while it is held.
struct Round {
    id: ElementId,
    label: SharedString,
    size: f32,
    symbol: Icon,
    glyph: f32,
    ink: Hsla,
    fill: Option<Hsla>,
    disabled: bool,
    click: Click,
}

impl Round {
    fn new(
        id: impl Into<ElementId>,
        symbol: Icon,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            size: 24.,
            symbol,
            glyph: 24.,
            ink: white(),
            fill: None,
            disabled: false,
            click: Box::new(click),
        }
    }

    fn render(self, window: &mut Window, cx: &mut App) -> Div {
        let mut face = div()
            .size(px(self.size))
            .relative()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .child(icon(self.symbol, self.glyph, self.ink));
        if let Some(fill) = self.fill {
            face = face.bg(fill);
        }
        let control = Clickable {
            id: self.id.clone(),
            label: self.label,
            face,
            ink: white(),
            radius: self.size / 2.,
            dense: true,
            disabled: self.disabled,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx);
        swelling(&self.id, SWELL, control, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::Tones;
    use crate::theme::Theme;
    use gpui_kit::{Hsla, black, rgb};

    #[::core::prelude::v1::test]
    fn the_page_darkens_the_covers_own_colour_and_stands_on_the_apps_without_one() {
        let red: Hsla = rgb(0xb02020).into();
        let tones = Tones::of(red);
        let stops = [0., 0.25, 0.48, 0.75, 1.].map(|at| tones.page(at).l);
        assert!(stops.is_sorted_by(|a, b| a > b), "{stops:?}");
        assert!((tones.page(0.4801).l - tones.page(0.48).l).abs() < 0.001);
        assert!(tones.container.l > 0.7 && tones.content.l < 0.25);
        assert_eq!(Tones::of(black()).seed, Theme::seed());
    }
}

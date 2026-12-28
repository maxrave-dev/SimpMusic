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

use super::Theme;
use gpui_kit::*;
use std::sync::LazyLock;

pub const POPPINS: &[u8] =
    include_bytes!("../../../composeApp/src/commonMain/composeResources/font/poppins_medium.ttf");
pub const FAMILY: &str = "Fz Poppins";
/// The receipt's own type.
pub const SPACE_MONO: &[u8] = include_bytes!(
    "../../../composeApp/src/commonMain/composeResources/font/space_mono_regular.ttf"
);
pub const MONO_FAMILY: &str = "Space Mono";
/// The country flags of Twemoji, for Windows alone (packaging/licenses).
pub const FLAGS: &[u8] = include_bytes!("../../assets/fonts/twemoji_flags.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    TitleSmall,
    TitleMedium,
    TitleLarge,
    BodySmall,
    BodyMedium,
    BodyLarge,
    DisplayLarge,
    HeadlineMedium,
    HeadlineLarge,
    LabelMedium,
    LabelSmall,
    LabelLarge,
    HeadlineSmall,
    DisplayMedium,
    DisplaySmall,
}

impl Role {
    pub const ALL: [Self; 15] = [
        Self::TitleSmall,
        Self::TitleMedium,
        Self::TitleLarge,
        Self::BodySmall,
        Self::BodyMedium,
        Self::BodyLarge,
        Self::DisplayLarge,
        Self::HeadlineMedium,
        Self::HeadlineLarge,
        Self::LabelMedium,
        Self::LabelSmall,
        Self::LabelLarge,
        Self::HeadlineSmall,
        Self::DisplayMedium,
        Self::DisplaySmall,
    ];

    pub fn resolve(self, theme: &Theme, size: Option<f32>, color: Option<Hsla>) -> Type {
        use self::Role::*;
        use FontWeight as W;
        let (default_size, weight, height, tracking) = match self {
            TitleSmall => (13., W::SEMIBOLD, None, 0.),
            TitleMedium => (18., W::SEMIBOLD, None, 0.),
            TitleLarge => (25., W::BOLD, None, 0.),
            BodySmall => (11., W::NORMAL, None, 0.),
            BodyMedium => (13., W::NORMAL, None, 0.),
            BodyLarge => (18., W::NORMAL, None, 0.),
            DisplayLarge => (20., W::NORMAL, None, 0.),
            HeadlineMedium => (20., W::BOLD, None, 0.),
            HeadlineLarge => (23., W::BOLD, None, 0.),
            LabelMedium => (16., W::BOLD, None, 0.),
            LabelSmall => (14., W::SEMIBOLD, None, 0.),
            LabelLarge => (14., W::MEDIUM, Some(20.), 0.1),
            HeadlineSmall => (24., W::NORMAL, Some(32.), 0.),
            DisplayMedium => (45., W::NORMAL, Some(52.), 0.),
            DisplaySmall => (36., W::NORMAL, Some(44.), 0.),
        };
        let is_title = matches!(self, TitleSmall | TitleMedium | TitleLarge);
        let is_system = height.is_some() || theme.appearance.system_font;
        let color =
            color.unwrap_or_else(
                || match (is_title, theme.force_dark_text, height.is_some()) {
                    (_, true, true) => theme.content,
                    (true, true, false) => rgb(0xffffff).into(),
                    (true, false, _) => theme.scheme.on_background,
                    (false, true, false) => rgb(0xa8a8a8).into(),
                    _ => theme.content,
                },
            );
        let scale = theme.appearance.text_scale;
        let size = px(size.unwrap_or(default_size) * scale);
        let mut font = with_emoji(if is_system { ".SystemUIFont" } else { FAMILY });
        font.weight = if is_system { weight } else { W::MEDIUM };
        Type {
            font,
            size,
            color,
            height: height.map(|h| px(h * scale)),
            tracking: tracking * scale,
            bold: !is_system && weight == W::BOLD,
        }
    }
}

/// `family`, and for what it lacks the emoji font before any other. Linux asks its fonts in an order of its own, where
/// one that draws a flag as two letters in boxes comes first. The emoji font of Windows has no flag of any country, only
/// those letters, so there the app brings its own.
fn with_emoji(family: &'static str) -> Font {
    static EMOJI: LazyLock<FontFallbacks> = LazyLock::new(|| {
        let first = if cfg!(windows) {
            "Twemoji Flags"
        } else {
            "Noto Color Emoji"
        };
        FontFallbacks::from_fonts(vec![first.into()])
    });
    Font {
        fallbacks: (!cfg!(target_os = "macos")).then(|| EMOJI.clone()),
        ..font(family)
    }
}

pub struct Type {
    pub font: Font,
    pub size: Pixels,
    pub color: Hsla,
    height: Option<Pixels>,
    tracking: f32,
    bold: bool,
}

impl Type {
    /// A style of its own, outside the app's scale and its settings.
    pub(crate) fn of(family: &'static str, size: f32, color: Hsla) -> Self {
        let mut font = with_emoji(family);
        font.weight = FontWeight::MEDIUM;
        Self {
            font,
            size: px(size),
            color,
            height: None,
            tracking: 0.,
            bold: false,
        }
    }

    /// Extra room after each letter, in ems.
    pub(crate) fn spaced(&mut self, ems: f32) {
        self.font.letter_spacing = LetterSpacing(ems);
    }

    pub(crate) fn track(&mut self, tracking: Pixels) {
        self.tracking = tracking.into();
    }

    pub(crate) fn custom_line_height(&mut self, height: Pixels) {
        self.height = Some(height);
    }

    pub(crate) fn set_weight(&mut self, weight: FontWeight) {
        if self.font.family.as_ref() == FAMILY {
            self.bold = weight == FontWeight::BOLD;
        } else {
            self.font.weight = weight;
        }
    }

    /// As one line: a title from YouTube can hold a line break, and shaping one ends the app.
    pub(crate) fn shape(&self, text: SharedString, window: &Window) -> ShapedLine {
        let text = if text.contains('\n') {
            text.replace('\n', " ").into()
        } else {
            text
        };
        let run = self.run(&text);
        window
            .text_system()
            .shape_line(text, self.size, &[run], None)
    }

    pub(crate) fn edge(&self) -> Pixels {
        if !self.bold {
            return px(0.);
        }
        let size = f32::from(self.size);
        let k = 1. / 24. + (1. / 32. - 1. / 24.) * ((size - 9.) / 27.).clamp(0., 1.);
        self.size * (0.5 * k)
    }

    pub(crate) fn paint_line(
        &self,
        line: &ShapedLine,
        origin: Point<Pixels>,
        height: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let edge = self.edge();
        if edge > px(0.) {
            for (x, y) in [
                (edge, px(0.)),
                (-edge, px(0.)),
                (px(0.), edge),
                (px(0.), -edge),
            ] {
                let _ = line.paint(
                    origin + point(x, y),
                    height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        }
        let _ = line.paint(origin, height, TextAlign::Left, None, window, cx);
    }

    /// [`Self::paint_line`] in a colour of its own. Its strokes lie over one another, so `color` is to be opaque or
    /// go under a blur.
    pub(crate) fn paint_tinted(
        &self,
        line: &ShapedLine,
        origin: Point<Pixels>,
        height: Pixels,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) {
        let run = DecorationRun {
            len: line.len() as u32,
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let layout: &LineLayout = line;
        let edge = self.edge();
        let none = px(0.);
        let around = [(edge, none), (-edge, none), (none, edge), (none, -edge)];
        let bold = around.into_iter().filter(|_| edge > none);
        for (x, y) in bold.chain([(none, none)]) {
            let origin = origin + point(x, y);
            let run = std::slice::from_ref(&run);
            let _ = layout.paint(origin, height, TextAlign::Left, None, run, window, cx);
        }
    }

    pub fn run(&self, text: &str) -> TextRun {
        TextRun {
            len: text.len(),
            font: self.font.clone(),
            color: self.color,
            background_color: None,
            underline: None,
            strikethrough: None,
        }
    }

    pub fn line_height(&self, text: &str, window: &Window, cx: &App) -> Pixels {
        if let Some(h) = self.height {
            return h;
        }
        let system = window.text_system();
        let resolved = system.resolve_font(&self.font);
        let platform = &cx.global::<super::FontMetricsSource>().0;
        // As Skia lays a line out: half the gap above, half below (Run.cpp calculateMetrics). A font's
        // descent is negative here.
        let extent = |id| {
            let font = platform.font_metrics(id);
            let half_gap = font.line_gap(self.size) / 2.;
            (
                font.ascent(self.size) + half_gap,
                half_gap - font.descent(self.size),
            )
        };
        let height = |ids: &[FontId]| {
            let (above, below) = ids
                .iter()
                .map(|&id| extent(id))
                .reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)))
                .unwrap_or_else(|| extent(resolved));
            above + below
        };
        if text.is_ascii() {
            return height(&[resolved]);
        }
        // Only the fonts that drew the text count, the role's own among them or not.
        text.split('\n')
            .map(|line| {
                let run = self.run(line);
                let line = system.shape_line(line.to_owned().into(), self.size, &[run], None);
                height(&line.runs.iter().map(|run| run.font_id).collect::<Vec<_>>())
            })
            .fold(px(0.), Pixels::max)
    }

    pub fn style(&self, el: Div, text: &str, window: &Window, cx: &App) -> Div {
        let el = el
            .font(self.font.clone())
            .text_size(self.size)
            .line_height(self.line_height(text, window, cx))
            .text_color(self.color)
            .letter_spacing(self.tracking / f32::from(self.size));
        if !self.bold {
            return el;
        }
        let edge = self.edge();
        el.px(edge).text_shadow(
            [
                (edge, px(0.)),
                (-edge, px(0.)),
                (px(0.), edge),
                (px(0.), -edge),
            ]
            .map(|(x, y)| TextShadow {
                color: self.color,
                offset: point(x, y),
                blur: px(0.),
            }),
        )
    }
}

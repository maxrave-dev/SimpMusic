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

use crate::{
    components::{
        Act,
        crossfade::crossfade,
        guard,
        text::{Sung, Text, reads_from_right},
    },
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::Button as Behavior, prelude::FluentBuilder as _, *};
use std::{ops::Range, rc::Rc, time::Duration};

const GUTTER: f32 = 20.;
const CHANGE: u64 = 340;
/// How far a line travels as it comes and goes, in lines.
const TRAVEL: f32 = 0.35;
const DOT: f32 = 5.;
const DOT_GAP: f32 = 4.;

/// A line of the lyrics, and how it is told from the others.
#[derive(Clone, PartialEq)]
pub struct StripLine {
    pub start_ms: i64,
    pub text: SharedString,
    /// Whether it is lit word by word. Any other line is lit whole.
    pub by_word: bool,
}

/// How far the line being sung has got: `bytes` of it by `progress`, with all before them.
#[derive(Clone)]
pub struct StripWord {
    pub bytes: Range<usize>,
    pub progress: f32,
}

#[derive(Clone, PartialEq)]
enum Shown {
    /// The song has no timed lyrics.
    Nothing,
    /// They have not begun.
    Waiting,
    Line(Rc<StripLine>),
}

/// The line being sung, over the foot of the page: one line high whatever it has to say, so that nothing under it ever
/// moves.
#[derive(IntoElement)]
pub struct LyricStrip {
    /// Whether the song has timed lyrics.
    pub timed: bool,
    pub line: Option<Rc<StripLine>>,
    pub word: Option<StripWord>,
    pub open: Act,
}

impl LyricStrip {
    pub fn height(window: &Window, cx: &App) -> Pixels {
        Role::LabelSmall
            .resolve(&Theme::current(cx), None, None)
            .line_height("", window, cx)
    }
}

impl RenderOnce for LyricStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = Self::height(window, cx);
        let shown = match self.line {
            _ if !self.timed => Shown::Nothing,
            Some(line) => Shown::Line(line),
            None => Shown::Waiting,
        };
        let layers = crossfade("apple-strip-line", shown.clone(), CHANGE, window, cx);
        let word = self.word;
        // A new line rises into place as the old one rises away.
        let lines = layers.into_iter().map(|(layer, alpha)| {
            let singing = layer == shown;
            let way = if singing { 1. } else { -1. };
            div()
                .absolute()
                .inset_0()
                .top(height * (way * TRAVEL * (1. - alpha)))
                .h(height)
                .when(alpha < 1., |line| line.layer_opacity(alpha))
                .child(strip(layer, word.as_ref().filter(|_| singing)))
        });
        let lines = div().relative().size_full().children(lines);
        let open = self.open;
        Behavior::new("apple-lyric-strip")
            .accessibility_label(t!(lyrics))
            .disabled(!self.timed)
            .w_full()
            .h(height)
            .on_click(guard(Box::new(move |_, window, cx| open(window, cx))))
            .child(lines)
    }
}

/// `word` is where the light has got to in the line being sung; one that is on its way out stays lit.
fn strip(shown: Shown, word: Option<&StripWord>) -> Div {
    let row = div().size_full().px(px(GUTTER)).flex().items_center();
    match shown {
        Shown::Nothing => row,
        Shown::Waiting => row
            .gap(px(DOT_GAP))
            .children((0..3).map(|_| div().size(px(DOT)).rounded_full().bg(white().opacity(0.45)))),
        Shown::Line(line) => {
            let rtl = reads_from_right(&line.text);
            let sung = line.by_word.then(|| {
                let end = line.text.len();
                let (word, progress) =
                    word.map_or((end..end, 1.), |word| (word.bytes.clone(), word.progress));
                Sung {
                    word,
                    progress,
                    unlit: white().opacity(0.45),
                }
            });
            row.when(rtl, |row| row.justify_end()).child(
                Text::new(line.text.clone())
                    .role(Role::LabelSmall)
                    .color(white())
                    .reading(rtl)
                    .lines(1)
                    .marquee(
                        ("apple-strip", line.start_ms as usize),
                        u32::MAX,
                        Duration::from_millis(1200),
                    )
                    .sung(sung),
            )
        }
    }
}

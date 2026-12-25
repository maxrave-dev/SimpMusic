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

use crate::theme::{
    Theme,
    typography::{Role, Type},
};
use gpui_kit::{base::LayoutDirection, *};

/// One line of letters with their colours, ready for either drawing.
#[derive(Clone)]
pub(crate) struct Line {
    pub shaped: ShapedLine,
    /// Up to which byte each colour goes.
    pub colors: Vec<(usize, Hsla)>,
    /// How far a synthesized bold swells the letters.
    pub edge: f32,
    /// Nothing is drawn further right than this.
    pub cut: Option<f32>,
}

/// A text before it is laid out. Sizes are logical pixels, tracking and leading are ems.
pub(crate) struct Words {
    text: String,
    colors: Vec<(usize, Option<Hsla>)>,
    style: Type,
    leading: Option<f32>,
    align: Option<TextAlign>,
    clipped: bool,
}

/// A text laid out: Compose gives the first line its natural ascent and the last its natural descent, and puts
/// the line height between them (SkikoParagraphBuilder, LineHeightStyle.Trim.Both).
pub(crate) struct Block {
    lines: Vec<Line>,
    pub width: f32,
    pub height: f32,
    /// From the top to the letters' feet on the first line.
    pub baseline: f32,
    leading: f32,
    align: TextAlign,
}

impl Words {
    pub fn new(role: Role, theme: &Theme) -> Self {
        Self::styled(role.resolve(theme, None, None))
    }
    pub fn sized(role: Role, size: f32, theme: &Theme) -> Self {
        Self::styled(role.resolve(theme, Some(size), None))
    }
    pub fn styled(style: Type) -> Self {
        Self {
            text: String::new(),
            colors: Vec::new(),
            style,
            leading: None,
            align: None,
            clipped: false,
        }
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.style.color = color;
        self
    }
    pub fn bold(mut self) -> Self {
        self.style.set_weight(FontWeight::BOLD);
        self
    }
    pub fn tracking(mut self, ems: f32) -> Self {
        self.style.spaced(ems);
        self
    }
    /// The line height as a multiple of the letters' size.
    pub fn leading(mut self, ems: f32) -> Self {
        self.leading = Some(ems * f32::from(self.style.size));
        self
    }
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }
    /// What does not fit is left out without an ellipsis (TextOverflow.Clip).
    pub fn clipped(mut self) -> Self {
        self.clipped = true;
        self
    }
    pub fn text(self, text: &str) -> Self {
        self.add(text, None)
    }
    pub fn tinted(self, text: &str, color: Hsla) -> Self {
        self.add(text, Some(color))
    }
    fn add(mut self, text: &str, color: Option<Hsla>) -> Self {
        self.text.push_str(text);
        self.colors.push((self.text.len(), color));
        self
    }

    /// Makes the letters as large as one line of `width` lets them be, in Compose's quarter steps.
    pub fn fit(mut self, width: f32, smallest: f32, window: &Window) -> Self {
        let largest = f32::from(self.style.size);
        let natural = f32::from(self.style.shape(self.text.clone().into(), window).width());
        if natural > width {
            let steps = ((largest * width / natural - smallest) / 0.25)
                .floor()
                .max(0.);
            self.style.size = px((smallest + steps * 0.25).min(largest));
        }
        self
    }

    fn runs(&self, from: usize, to: usize, extra: usize) -> (Vec<TextRun>, Vec<(usize, Hsla)>) {
        let mut runs = Vec::new();
        let mut colors = Vec::new();
        let mut at = from;
        for &(end, color) in &self.colors {
            let end = end.min(to);
            if end > at {
                let mut run = self.style.run(&self.text[at..end]);
                run.color = color.unwrap_or(self.style.color);
                colors.push((end - from, run.color));
                runs.push(run);
                at = end;
            }
        }
        // What an ellipsis adds takes the colour of the letters before it.
        if extra > 0
            && let (Some(run), Some(color)) = (runs.last_mut(), colors.last_mut())
        {
            run.len += extra;
            color.0 += extra;
        }
        (runs, colors)
    }

    /// Breaks the text into lines no wider than `width`; what does not fit in `max_lines` ends in an ellipsis.
    pub fn lay(self, width: f32, max_lines: usize, window: &Window, cx: &App) -> Block {
        let edge = f32::from(self.style.edge());
        let mut lines = Vec::new();
        let mut wrapper = cx
            .text_system()
            .line_wrapper(self.style.font.clone(), self.style.size);
        let room = px(width);
        let mut start = 0;
        'text: for paragraph in self.text.split('\n') {
            let end = start + paragraph.len();
            let fragments = [LineFragment::text(paragraph)];
            let mut breaks: Vec<usize> = wrapper
                .wrap_line(&fragments, room, IndentAdjustment::NoIndent)
                .map(|boundary| start + boundary.ix)
                .collect();
            breaks.push(end);
            let mut from = start;
            for (index, &to) in breaks.iter().enumerate() {
                let last = lines.len() + 1 == max_lines;
                let cut = last && (index + 1 < breaks.len() || end < self.text.len());
                let (to, tail) = if cut && !self.clipped {
                    let rest = &self.text[from..end];
                    let fits = wrapper.truncation_range(rest, room, "…", TruncateFrom::End);
                    // A line that fits on its own is still cut short by the ones after it.
                    (from + fits.map_or(rest.len(), |gone| gone.start), "…")
                } else {
                    (from + self.text[from..to].trim_end().len(), "")
                };
                let (runs, colors) = self.runs(from, to, tail.len());
                let text = format!("{}{tail}", &self.text[from..to]);
                let shaped =
                    window
                        .text_system()
                        .shape_line(text.into(), self.style.size, &runs, None);
                lines.push(Line {
                    shaped,
                    colors,
                    edge,
                    cut: None,
                });
                if last {
                    break 'text;
                }
                from = breaks[index];
            }
            start = end + 1;
        }
        let sample = lines.first().map(|line| line.shaped.text.clone());
        let natural = f32::from(
            self.style
                .line_height(&sample.unwrap_or_default(), window, cx),
        );
        let leading = self.leading.unwrap_or(natural);
        let baseline = lines.first().map_or(0., |line| {
            let (up, down) = (
                f32::from(line.shaped.ascent),
                f32::from(line.shaped.descent),
            );
            (natural - up - down) / 2. + up
        });
        Block {
            width: lines
                .iter()
                .map(|line| f32::from(line.shaped.width()))
                .fold(0., f32::max),
            height: natural + leading * (lines.len().max(1) - 1) as f32,
            baseline,
            leading,
            align: self
                .align
                .unwrap_or(if LayoutDirection::global(cx).is_rtl() {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                }),
            lines,
        }
    }

    /// One line, however long.
    pub fn line(self, window: &Window, cx: &App) -> Block {
        self.lay(f32::MAX, 1, window, cx)
    }
}

impl Block {
    /// Lines keep to their side of `width` instead of the longest line's.
    pub fn within(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// A line that may not wrap: where `width` is too little it starts at its left and is cut off on the right.
    pub fn cut_to(mut self, width: f32) -> Self {
        if self.width > width {
            self.align = TextAlign::Left;
            for line in &mut self.lines {
                line.cut = Some(width);
            }
        }
        self.within(width)
    }
    pub(super) fn lines(&self) -> impl Iterator<Item = (&Line, f32, f32)> {
        self.lines.iter().enumerate().map(|(index, line)| {
            let free = self.width - f32::from(line.shaped.width());
            let x = match self.align {
                TextAlign::Left => 0.,
                TextAlign::Center => free / 2.,
                TextAlign::Right => free,
            };
            (line, x, self.baseline + self.leading * index as f32)
        })
    }
}

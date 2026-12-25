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

//! A picture as a list of marks, laid out once and drawn twice: on the window, and into the file that is shared.
//! The engine cannot hand a window's pixels back outside its tests, so a shared picture is drawn here instead of
//! being captured, and showing the same marks on screen is what keeps the two alike.

mod picture;
mod screen;
mod text;

pub(crate) use text::{Block, Words};

use crate::theme::Theme;
use gpui_kit::*;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
}

pub(crate) type Spot = (f32, f32);

#[derive(Clone)]
pub(crate) enum Mark {
    Fill {
        area: Area,
        radius: f32,
        color: Hsla,
    },
    /// Colours from top to bottom; more than two of them only on square corners.
    Shade {
        area: Area,
        radius: f32,
        stops: Vec<(f32, Hsla)>,
    },
    /// The part of a picture lying over `whole` that shows in `area`.
    Picture {
        area: Area,
        whole: Area,
        radius: f32,
        image: Arc<RenderImage>,
    },
    Shape {
        points: Vec<Spot>,
        color: Hsla,
    },
    /// Round at its corners and ends. A dash is (drawn, left out), and its ends are square.
    Stroke {
        points: Vec<Spot>,
        closed: bool,
        width: f32,
        color: Hsla,
        dash: Option<(f32, f32)>,
    },
    Symbol {
        name: &'static str,
        area: Area,
        color: Hsla,
    },
    Text {
        line: Box<text::Line>,
        x: f32,
        /// Where the letters stand.
        baseline: f32,
    },
}

#[derive(Clone)]
pub struct Drawing {
    pub(crate) size: (f32, f32),
    marks: Arc<Vec<Mark>>,
}

/// Puts marks down in the order they are drawn.
pub(crate) struct Pen<'a> {
    pub window: &'a mut Window,
    pub cx: &'a mut App,
    pub theme: Theme,
    marks: Vec<Mark>,
}

impl<'a> Pen<'a> {
    /// `theme` without the reader's text size: what is shared is the same picture for everyone.
    pub fn new(mut theme: Theme, window: &'a mut Window, cx: &'a mut App) -> Self {
        theme.appearance.text_scale = 1.;
        Self {
            window,
            cx,
            theme,
            marks: Vec::new(),
        }
    }

    pub fn finish(self, width: f32, height: f32) -> Drawing {
        Drawing {
            size: (width, height),
            marks: Arc::new(self.marks),
        }
    }

    pub fn fill(&mut self, area: Area, radius: f32, color: Hsla) {
        self.marks.push(Mark::Fill {
            area,
            radius,
            color,
        });
    }
    pub fn shade(&mut self, area: Area, radius: f32, stops: &[(f32, Hsla)]) {
        self.marks.push(Mark::Shade {
            area,
            radius,
            stops: stops.to_vec(),
        });
    }
    /// A picture that fills its area, cropped, as ContentScale.Crop does.
    pub fn picture(&mut self, area: Area, radius: f32, image: Arc<RenderImage>) {
        let source = image.size(0);
        let (w, h) = (source.width.0 as f32, source.height.0 as f32);
        let zoom = (area.w / w).max(area.h / h);
        let (w, h) = (w * zoom, h * zoom);
        let whole = Area::new(area.x + (area.w - w) / 2., area.y + (area.h - h) / 2., w, h);
        self.marks.push(Mark::Picture {
            area,
            whole,
            radius,
            image,
        });
    }
    /// The same picture again and again down the area, each as wide as it.
    pub fn tiles(&mut self, area: Area, image: &Arc<RenderImage>) {
        let source = image.size(0);
        let step = (area.w * source.height.0 as f32 / source.width.0 as f32)
            .round()
            .max(1.);
        let mut y = 0.;
        while y < area.h {
            let whole = Area::new(area.x, area.y + y, area.w, step);
            self.marks.push(Mark::Picture {
                area: Area {
                    h: step.min(area.h - y),
                    ..whole
                },
                whole,
                radius: 0.,
                image: image.clone(),
            });
            y += step;
        }
    }
    pub fn shape(&mut self, points: Vec<Spot>, color: Hsla) {
        self.marks.push(Mark::Shape { points, color });
    }
    pub fn stroke(&mut self, points: Vec<Spot>, closed: bool, width: f32, color: Hsla) {
        self.marks.push(Mark::Stroke {
            points,
            closed,
            width,
            color,
            dash: None,
        });
    }
    pub fn dashes(
        &mut self,
        points: Vec<Spot>,
        closed: bool,
        width: f32,
        color: Hsla,
        dash: (f32, f32),
    ) {
        self.marks.push(Mark::Stroke {
            points,
            closed,
            width,
            color,
            dash: Some(dash),
        });
    }
    pub fn symbol(&mut self, name: &'static str, area: Area, color: Hsla) {
        self.marks.push(Mark::Symbol { name, area, color });
    }
    /// Draws a laid out text with its top left corner here.
    pub fn text(&mut self, block: &Block, x: f32, y: f32) {
        for (line, dx, baseline) in block.lines() {
            self.marks.push(Mark::Text {
                line: Box::new(line.clone()),
                x: x + dx,
                baseline: y + baseline,
            });
        }
    }
    /// The logo and the app's name, as every picture that leaves the app is signed.
    pub fn logo(&mut self, x: f32, y: f32, disc: f32, glyph: f32, ink: Hsla, ground: Hsla) {
        self.fill(Area::new(x, y, disc, disc), disc / 2., ink);
        let inset = (disc - glyph) / 2.;
        self.symbol(
            "mono",
            Area::new(x + inset, y + inset, glyph, glyph),
            ground,
        );
    }
}

/// The pieces a dashed line is drawn in, each as its two ends.
fn dash_pieces(points: &[Spot], closed: bool, (on, off): (f32, f32)) -> Vec<(Spot, Spot)> {
    let mut pieces = Vec::new();
    let mut at = 0.;
    let ends = points
        .iter()
        .zip(points.iter().skip(1).chain(closed.then_some(&points[0])));
    for (&(x0, y0), &(x1, y1)) in ends {
        let length = (x1 - x0).hypot(y1 - y0);
        if length == 0. {
            continue;
        }
        let along = |t: f32| (x0 + (x1 - x0) * t / length, y0 + (y1 - y0) * t / length);
        let mut from = 0.;
        while from < length {
            let phase = at % (on + off);
            let step = if phase < on {
                on - phase
            } else {
                on + off - phase
            };
            let to = (from + step.max(0.001)).min(length);
            if phase < on {
                pieces.push((along(from), along(to)));
            }
            at += to - from;
            from = to;
        }
    }
    pieces
}

/// The four corners of a straight piece of line.
fn bar((x0, y0): Spot, (x1, y1): Spot, width: f32) -> Vec<Spot> {
    let length = (x1 - x0).hypot(y1 - y0).max(f32::EPSILON);
    let (nx, ny) = (
        -(y1 - y0) / length * width / 2.,
        (x1 - x0) / length * width / 2.,
    );
    vec![
        (x0 + nx, y0 + ny),
        (x1 + nx, y1 + ny),
        (x1 - nx, y1 - ny),
        (x0 - nx, y0 - ny),
    ]
}

/// Points along a circle, clockwise from the top; angles in turns.
pub(crate) fn arc((cx, cy): Spot, radius: f32, start: f32, sweep: f32) -> Vec<Spot> {
    let steps = ((radius * sweep.abs() * std::f32::consts::TAU / 2.) as usize).clamp(2, 720);
    (0..=steps)
        .map(|step| {
            let turn = start + sweep * step as f32 / steps as f32 - 0.25;
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            (cx + radius * cos, cy + radius * sin)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::dash_pieces;

    #[test]
    fn dashes_go_on_around_a_corner() {
        let pieces = dash_pieces(&[(0., 0.), (10., 0.), (10., 10.)], false, (6., 5.));
        let rounded: Vec<_> = pieces
            .iter()
            .map(|(a, b)| (a.0.round(), a.1.round(), b.0.round(), b.1.round()))
            .collect();
        assert_eq!(rounded, [(0., 0., 6., 0.), (10., 1., 10., 7.)]);
    }
}

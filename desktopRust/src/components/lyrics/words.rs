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

//! A line whose words light up as they are sung.

use super::{Look, is_rtl, letters_stand_alone, motion};
use crate::theme::{
    Theme,
    color::{BADGE_LIGHT, lerp},
    typography::{Role, Type},
};
use gpui_kit::*;
use std::rc::Rc;

/// A word of a line, and when it is sung.
#[derive(Clone, Debug)]
pub struct SungWord {
    pub text: SharedString,
    pub start_ms: i64,
    pub end_ms: i64,
}

/// Between two words, and between two rows of an Apple Music line.
const GAP: f32 = 4.;
const ROW_GAP: f32 = 2.;

/// The colour of words still to come, opaque, and how much of it shows: in a line that is not being sung, and in the
/// one that is. A page as bright as a grey would swallow it.
fn resting(look: Look, is_sung: bool) -> (Hsla, f32) {
    match look {
        Look::Apple => (white(), 0.55),
        Look::Classic => (rgb(BADGE_LIGHT).into(), if is_sung { 0.6 } else { 0.35 }),
    }
}

pub(super) struct Words {
    pub words: Rc<[SungWord]>,
    pub look: Look,
    /// Other than the look's own, for a line in a small place.
    pub size: Option<f32>,
    /// When the line begins, and the moment it is at while it is the one being sung.
    pub since: i64,
    pub now: Option<i64>,
    /// Nothing glows, rises or swells.
    pub still: bool,
}

/// A line of its own in a small place, its words lighting up in letters of this size (RichSyncLyricsLineItem).
#[derive(IntoElement)]
pub struct SungLine {
    pub words: Rc<[SungWord]>,
    pub since: i64,
    pub now: i64,
    pub size: f32,
    /// What it keeps over and under it.
    pub room: f32,
}

impl RenderOnce for SungLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().w_full().py(px(self.room)).child(Words {
            words: self.words,
            look: Look::Classic,
            size: Some(self.size),
            since: self.since,
            now: Some(self.now),
            still: cx.reduce_motion(),
        })
    }
}

/// One letter, or a word whose letters cannot stand apart, at its place in the line.
struct Glyph {
    at: Point<Pixels>,
    line: ShapedLine,
}

struct Placed {
    bounds: Bounds<Pixels>,
    /// None of its letters is drawn by itself.
    whole: bool,
    glyphs: Vec<Glyph>,
}

pub(super) struct Laid {
    style: Type,
    height: Pixels,
    words: Vec<Placed>,
}

impl Words {
    fn style(&self, cx: &App) -> Type {
        let apple = (self.look == Look::Apple).then_some(super::row::APPLE_SIZE);
        let size = self.size.or(apple);
        Role::HeadlineLarge.resolve(&Theme::current(cx), size, Some(white()))
    }

    /// Lays the words out in rows as wide as this.
    fn lay_out(&self, width: Pixels, window: &Window, cx: &App) -> Laid {
        let style = self.style(cx);
        let scale = window.scale_factor();
        // Each letter is a text of its own, as wide as whole device pixels.
        let whole = |width: Pixels| px((f32::from(width) * scale).ceil() / scale);
        let line: String = self.words.iter().map(|word| word.text.as_ref()).collect();
        let rtl = is_rtl(&line, false);
        let row_gap = px(if self.look == Look::Apple {
            ROW_GAP
        } else {
            0.
        });
        let mut words = Vec::with_capacity(self.words.len());
        let (mut x, mut y, mut row) = (px(0.), px(0.), px(0.));
        for word in self.words.iter() {
            let height = style.line_height(&word.text, window, cx);
            let apart = letters_stand_alone(&word.text, rtl);
            let shaped = style.shape(word.text.clone(), window);
            let mut size = size(whole(shaped.width()), height);
            let mut glyphs = Vec::new();
            if apart && (self.now.is_some() || size.width > width) {
                let mut at = point(px(0.), px(0.));
                size.width = px(0.);
                for letter in word.text.chars() {
                    let line = style.shape(String::from(letter).into(), window);
                    let wide = whole(line.width());
                    // A word wider than the page goes on under itself.
                    if at.x > px(0.) && at.x + wide > width {
                        at = point(px(0.), at.y + height);
                        size.height += height;
                    }
                    glyphs.push(Glyph { at, line });
                    at.x += wide;
                    size.width = size.width.max(at.x);
                }
            } else {
                glyphs.push(Glyph {
                    at: point(px(0.), px(0.)),
                    line: shaped,
                });
            }
            if x > px(0.) && x + px(GAP) + size.width > width {
                (x, y, row) = (px(0.), y + row + row_gap, px(0.));
            }
            if x > px(0.) {
                x += px(GAP);
            }
            let left = if rtl { width - x - size.width } else { x };
            words.push(Placed {
                bounds: Bounds::new(point(left, y), size),
                whole: !apart,
                glyphs,
            });
            x += size.width;
            row = row.max(size.height);
        }
        Laid {
            style,
            height: y + row,
            words,
        }
    }
}

impl Placed {
    fn moved(&self, origin: Point<Pixels>) -> Bounds<Pixels> {
        Bounds::new(origin + self.bounds.origin, self.bounds.size)
    }
}

impl Laid {
    fn row(&self, word: &Placed) -> Pixels {
        let rows = word.glyphs.last().map_or(px(0.), |glyph| glyph.at.y);
        word.bounds.size.height - rows
    }

    /// `word` as it rests: opaque, for a layer that fades it.
    fn rest(
        &self,
        word: &Placed,
        origin: Point<Pixels>,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = self.row(word);
        for glyph in &word.glyphs {
            let at = origin + word.bounds.origin + glyph.at;
            self.style
                .paint_tinted(&glyph.line, at, height, color, window, cx);
        }
    }

    fn sing(
        &self,
        word: &Placed,
        sung: &motion::Word,
        origin: Point<Pixels>,
        (color, share): (Hsla, f32),
        window: &mut Window,
        cx: &mut App,
    ) {
        let size = self.style.size;
        let height = self.row(word);
        let count = if word.whole { 1 } else { word.glyphs.len() };
        let place = |at: usize| {
            let lift = size * sung.rise(at, count);
            origin + word.bounds.origin + word.glyphs[at].at - point(px(0.), lift)
        };
        let faded = |opacity: f32| LayerFilter {
            opacity: Some(opacity),
            ..LayerFilter::default()
        };
        let bounds = word.moved(origin);
        let reach = size * 0.5;
        let glow = |at: usize| {
            if word.whole {
                sung.whole_glow()
            } else {
                sung.glow(at, count)
            }
        };
        if (0..count).any(|at| glow(at) > 0.004) {
            let blur = LayerFilter {
                blur: Some(size * sung.glow_radius() * 0.577_35 + px(0.5)),
                ..LayerFilter::default()
            };
            window.with_filter(bounds, blur, reach, |window| {
                for (at, glyph) in word.glyphs.iter().enumerate() {
                    // Five strokes lie over one another and add up to this.
                    let light = 1. - (1. - glow(at)).powf(0.2);
                    let color = white().opacity(light);
                    self.style
                        .paint_tinted(&glyph.line, place(at), height, color, window, cx);
                }
            });
        }
        if word.whole {
            let glyph = &word.glyphs[0];
            let draw = |color, window: &mut Window, cx: &mut App| {
                self.style
                    .paint_tinted(&glyph.line, place(0), height, color, window, cx);
            };
            if sung.progress < 1. {
                window.with_filter(bounds, faded(share), reach, |window| {
                    draw(color, window, cx)
                });
            }
            let mut lit = bounds;
            lit.size.width = bounds.size.width * sung.progress;
            if !glyph.line.reads_left_to_right() {
                lit.origin.x = bounds.right() - lit.size.width;
            }
            // Up and down there is room for what the letters are lifted by and for their strokes.
            lit.origin.y -= reach;
            lit.size.height += reach * 2.;
            if sung.progress >= 1. {
                draw(white(), window, cx);
            } else if sung.progress > 0. {
                window.with_content_mask(Some(ContentMask { bounds: lit }), |window| {
                    draw(white(), window, cx);
                });
            }
            return;
        }
        let ahead = (sung.progress * count as f32).ceil() as usize;
        if ahead < count {
            window.with_filter(bounds, faded(share), reach, |window| {
                for (at, glyph) in word.glyphs.iter().enumerate().skip(ahead) {
                    self.style
                        .paint_tinted(&glyph.line, place(at), height, color, window, cx);
                }
            });
        }
        for (at, glyph) in word.glyphs.iter().enumerate().take(ahead) {
            let line = &glyph.line;
            let lit = sung.letter(at, count);
            if lit >= 1. {
                self.style
                    .paint_tinted(line, place(at), height, white(), window, cx);
            } else {
                let filter = faded(share + (1. - share) * lit);
                window.with_filter(bounds, filter, reach, |window| {
                    let color = lerp(color, white(), lit);
                    self.style
                        .paint_tinted(line, place(at), height, color, window, cx);
                });
            }
        }
    }
}

impl Element for Words {
    type RequestLayoutState = ();
    type PrepaintState = Laid;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let line = Self {
            words: self.words.clone(),
            ..*self
        };
        let measure = move |known: Size<Option<Pixels>>,
                            space: Size<AvailableSpace>,
                            window: &mut Window,
                            cx: &mut App| {
            let width = known.width.unwrap_or(match space.width {
                AvailableSpace::Definite(width) => width,
                _ => Pixels::MAX,
            });
            size(width, line.lay_out(width, window, cx).height)
        };
        (window.request_measured_layout(style, measure), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Laid {
        self.lay_out(bounds.size.width, window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        laid: &mut Laid,
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = bounds.origin;
        let (color, share) = resting(self.look, self.now.is_some());
        let reach = laid.style.size * 0.5;
        let moves = if self.still { Look::Classic } else { self.look };
        let moments = self
            .now
            .map(|now| motion::words(&self.words, self.since, now, moves))
            .unwrap_or_default();
        let begun = moments.iter().filter(|word| word.progress > 0.).count();
        let (sung, ahead) = laid.words.split_at(begun);
        if !ahead.is_empty() {
            let faded = LayerFilter {
                opacity: Some(share),
                ..LayerFilter::default()
            };
            window.with_filter(bounds, faded, reach, |window| {
                for word in ahead {
                    laid.rest(word, origin, color, window, cx);
                }
            });
        }
        for (word, moment) in sung.iter().zip(&moments) {
            let held = LayerFilter {
                scale: Some(1. + moment.held.scale),
                translate: Some(point(px(0.), laid.style.size * -moment.held.lift)),
                ..LayerFilter::default()
            };
            window.with_filter(word.moved(origin), held, reach * 2., |window| {
                laid.sing(word, moment, origin, (color, share), window, cx);
            });
        }
    }
}

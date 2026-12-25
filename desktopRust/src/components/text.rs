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
    motion::{FramePacing, infinite_pacing, infinite_redraw},
    typography::{MONO_FAMILY, Role, Type},
};
use gpui_kit::{base::LayoutDirection, *};
use icu_properties::{CodePointMapData, props::BidiClass};
use std::{
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

#[derive(IntoElement)]
pub struct Text {
    value: SharedString,
    role: Role,
    color: Option<Hsla>,
    size: Option<f32>,
    lines: Option<usize>,
    dots: bool,
    align: Option<TextAlign>,
    height: Option<f32>,
    weight: Option<FontWeight>,
    family: Option<&'static str>,
    tracking: f32,
    unscaled: bool,
    wrap: bool,
    marquee: Option<Marquee>,
    rtl: Option<bool>,
}

/// How far a line has been sung: `word` of it by `progress`, and all before that word.
#[derive(Clone)]
pub(super) struct Sung {
    pub word: Range<usize>,
    pub progress: f32,
    /// What is still to come.
    pub unlit: Hsla,
}

/// Whether a text reads from right to left, by its first letter with a direction; without one it does not.
pub(crate) fn reads_from_right(text: &str) -> bool {
    let classes = CodePointMapData::<BidiClass>::new();
    text.chars()
        .map(|letter| classes.get(letter))
        .find(|class| {
            matches!(
                *class,
                BidiClass::LeftToRight | BidiClass::RightToLeft | BidiClass::ArabicLetter
            )
        })
        .is_some_and(|class| class != BidiClass::LeftToRight)
}

/// What the system calls FontFamily.Monospace.
pub(super) const MONOSPACE: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "monospace"
};

impl Text {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            role: Role::BodyMedium,
            color: None,
            size: None,
            lines: None,
            dots: true,
            align: None,
            height: None,
            weight: None,
            family: None,
            tracking: 0.,
            unscaled: false,
            wrap: true,
            marquee: None,
            rtl: None,
        }
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
    pub fn lines(mut self, max: usize) -> Self {
        self.lines = Some(max.max(1));
        self
    }
    /// `lines` without the dots: TextOverflow.Clip, what Compose does unless told otherwise.
    pub fn clipped(mut self, max: usize) -> Self {
        self.dots = false;
        self.lines(max)
    }
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }
    pub fn line_height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn bold(mut self) -> Self {
        self.weight = Some(FontWeight::BOLD);
        self
    }

    pub(super) fn monospace(mut self) -> Self {
        self.family = Some(MONOSPACE);
        self
    }

    /// The log's own type.
    pub(super) fn space_mono(mut self) -> Self {
        self.family = Some(MONO_FAMILY);
        self
    }

    /// Extra room after each letter.
    pub(super) fn tracking(mut self, tracking: f32) -> Self {
        self.tracking = tracking;
        self
    }

    /// Its size is the one given, whatever size of text the settings ask for.
    pub(super) fn unscaled(mut self) -> Self {
        self.unscaled = true;
        self
    }

    /// Every line stays one line, however long.
    pub(super) fn unwrapped(mut self) -> Self {
        self.wrap = false;
        self
    }

    /// The way the text itself reads, whichever way the app does.
    pub(super) fn reading(mut self, rtl: bool) -> Self {
        self.rtl = Some(rtl);
        self
    }

    /// Scrolls when it does not fit. `id` keeps its place, so every marquee under one parent needs its own.
    pub fn marquee(
        mut self,
        id: impl Into<ElementId>,
        iterations: u32,
        initial_delay: Duration,
    ) -> Self {
        self.marquee = Some(Marquee {
            id: id.into(),
            iterations,
            initial_delay,
            repeat_delay: Duration::from_millis(1200),
            speed: 30.,
            sung: None,
            hovered: None,
        });
        self
    }

    /// Whether the pointer is on what holds the marquee, which has it go by again.
    pub(super) fn hovered(mut self, hovered: bool) -> Self {
        if let Some(marquee) = &mut self.marquee {
            marquee.hovered = Some(hovered);
        }
        self
    }

    /// Lights a marquee as far as it has been sung.
    pub(super) fn sung(mut self, sung: Option<Sung>) -> Self {
        if let Some(marquee) = &mut self.marquee {
            marquee.sung = sung;
        }
        self
    }

    pub fn marquee_timing(
        mut self,
        id: impl Into<ElementId>,
        iterations: u32,
        speed: f32,
        pause: Duration,
    ) -> Self {
        self.marquee = Some(Marquee {
            id: id.into(),
            iterations,
            initial_delay: pause,
            repeat_delay: pause,
            speed,
            sung: None,
            hovered: None,
        });
        self
    }

    pub(super) fn regular(mut self) -> Self {
        self.weight = Some(FontWeight::NORMAL);
        self
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let scale = theme.appearance.text_scale;
        let given = if self.unscaled { 1. / scale } else { 1. };
        let size = self.size.map(|size| size * given);
        let mut role = self.role.resolve(&theme, size, self.color);
        if let Some(weight) = self.weight {
            role.set_weight(weight);
        }
        if let Some(family) = self.family {
            role.font.family = family.into();
        }
        if self.tracking > 0. {
            role.track(px(self.tracking * scale * given));
        }
        if let Some(height) = self.height {
            role.custom_line_height(px(height * scale * given));
        }
        let rtl = self
            .rtl
            .unwrap_or_else(|| LayoutDirection::global(cx).is_rtl());
        let align = self.align.unwrap_or(if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        });
        if let Some(marquee) = self.marquee {
            return marquee
                .render(
                    self.value,
                    role,
                    rtl,
                    theme.appearance.title_marquee,
                    window,
                    cx,
                )
                .into_any_element();
        }
        let el = role
            .style(div().min_w_0(), &self.value, window, cx)
            .text_align(align);
        let el = match self.lines {
            Some(lines) if !self.dots => el.line_clamp(lines),
            Some(1) => el.truncate(),
            Some(lines) => el.line_clamp(lines).text_ellipsis(),
            None if !self.wrap => el.whitespace_nowrap(),
            None => el,
        };
        el.child(self.value).into_any_element()
    }
}

struct Marquee {
    id: ElementId,
    iterations: u32,
    initial_delay: Duration,
    repeat_delay: Duration,
    speed: f32,
    sung: Option<Sung>,
    hovered: Option<bool>,
}

/// A line that is too long goes by this often and then rests, until the pointer comes to it: while one moves, the whole
/// window is drawn for every frame.
const ROUNDS: u32 = 3;

/// A line that scrolls. It is drawn again by itself, with nothing around it, which a line that never stands still would
/// otherwise have built anew every frame.
struct Running {
    line: Option<Rc<Line>>,
    text: SharedString,
    width: Pixels,
    full_width: Pixels,
    elapsed: Duration,
    last: Instant,
    running: bool,
    /// Whether every other frame is enough, on a screen that shows more than some 60 a second.
    every_other: bool,
    /// Whether the frame after the next is asked for.
    asked: bool,
    /// Draws it again once it has stood still for long enough.
    wake: Option<Task<()>>,
    hovered: bool,
    /// Its rounds are over.
    done: bool,
}

/// What a line shows, as what holds it said last.
struct Line {
    marquee: Marquee,
    text: SharedString,
    style: Type,
    rtl: bool,
    enabled: bool,
    line: ShapedLine,
    /// The dim line, with where the light on it ends.
    sung: Option<(ShapedLine, Pixels)>,
    height: Pixels,
    full_width: Pixels,
}

impl Marquee {
    fn render(
        mut self,
        text: SharedString,
        style: Type,
        rtl: bool,
        enabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let line = style.shape(text.clone(), window);
        let height = style.line_height(&text, window, cx);
        let full_width = line.width() + style.edge() * 2.;
        let sung = self.sung.take().map(|sung| {
            let mut run = style.run(&text);
            run.color = sung.unlit;
            let dim = window
                .text_system()
                .shape_line(text.clone(), style.size, &[run], None);
            let from = line.x_for_index(sung.word.start);
            let to = line.x_for_index(sung.word.end);
            (dim, from + (to - from) * sung.progress)
        });
        let now = cx.background_executor().now();
        // Kept inside another, so that what holds it is not told each time it moves.
        let running = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| {
                cx.new(|_| Running {
                    line: None,
                    text: text.clone(),
                    width: px(0.),
                    full_width,
                    elapsed: Duration::ZERO,
                    last: now,
                    running: false,
                    every_other: false,
                    asked: false,
                    wake: None,
                    hovered: false,
                    done: false,
                })
            })
            .read(cx)
            .clone();
        let (id, hovered, delay) = (self.id.clone(), self.hovered, self.initial_delay);
        running.update(cx, |this, cx| {
            if let Some(hovered) = hovered {
                this.hover(hovered, delay, cx);
            }
            this.line = Some(Rc::new(Line {
                marquee: self,
                text,
                style,
                rtl,
                enabled,
                line,
                sung,
                height,
                full_width,
            }));
        });
        let face = div()
            .id((id, "marquee"))
            .w(full_width + px(1. / window.scale_factor()))
            .max_w_full()
            .min_w_0()
            .h(height);
        // What holds the line says when the pointer is on it. Where nothing does, the line itself is asked.
        let face = if hovered.is_none() && enabled {
            let running = running.clone();
            face.on_hover(move |inside, _, cx| {
                running.update(cx, |this, cx| this.hover(*inside, delay, cx));
            })
        } else {
            face
        };
        face.child(
            running
                .cached(StyleRefinement::default().size_full())
                .stale(true)
                .island(),
        )
    }
}

impl Render for Running {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = cx.entity();
        let line = self.line.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                if let Some(line) = line {
                    line.paint(bounds, &state, window, cx);
                }
            },
        )
        .size_full()
    }
}

impl Line {
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        state: &Entity<Running>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Self {
            marquee,
            style,
            rtl,
            full_width,
            height,
            ..
        } = self;
        let (rtl, full_width, height) = (*rtl, *full_width, *height);
        let now = cx.background_executor().now();
        let width = bounds.size.width;
        let running = self.enabled
            && full_width > width + px(0.5 / window.scale_factor())
            && marquee.iterations > 0
            && window.content_mask().bounds.intersects(&bounds)
            && infinite_pacing(window, cx) != FramePacing::Paused;
        let elapsed = state.update(cx, |p, _| {
            if p.width != width
                || p.text != self.text
                || p.full_width != full_width
                || !self.enabled
            {
                p.width = width;
                p.full_width = full_width;
                p.text = self.text.clone();
                p.elapsed = Duration::ZERO;
                p.done = false;
            } else if p.running && running {
                let since = now.saturating_duration_since(p.last);
                p.elapsed += since;
                match since.as_millis() {
                    0..12 => p.every_other = true,
                    28.. => p.every_other = false,
                    _ => {}
                }
            }
            p.running = running;
            p.last = now;
            p.elapsed
        });
        // BasicMarquee.kt:85–100,410–426: spacing is relative to the viewport.
        let travel = full_width + width / 3.;
        let duration = f32::from(travel) / marquee.speed;
        let elapsed = elapsed.as_secs_f32() - marquee.initial_delay.as_secs_f32();
        let repeat_delay = marquee.repeat_delay.as_secs_f32();
        let cycle = duration + repeat_delay;
        let rounds = marquee.iterations.min(ROUNDS) as f32;
        let over = elapsed >= cycle * rounds - repeat_delay;
        let active = running && !over;
        if running && over {
            state.update(cx, |p, _| p.done = true);
        }
        let at = elapsed.max(0.).rem_euclid(cycle);
        let offset = if active {
            px(at.min(duration) * marquee.speed)
        } else {
            px(0.)
        };
        // Before it sets off, and between two rounds.
        let still = if elapsed < 0. {
            -elapsed
        } else if at > duration {
            cycle - at
        } else {
            0.
        };
        if active && !cx.is_test() {
            if still > 0.05 {
                state.update(cx, |p, cx| p.rest(still, cx));
            } else if marquee.iterations == u32::MAX
                && infinite_pacing(window, cx) != FramePacing::Display
            {
                infinite_redraw(window, cx);
            } else if state.read(cx).every_other {
                // It goes less than half a point in 1/60 s: more frames than that cost as much and show nothing.
                // Once: what holds the line may draw it in between, and either would go on asking.
                if !state.update(cx, |p, _| std::mem::replace(&mut p.asked, true)) {
                    let line = state.downgrade();
                    window.on_next_frame(move |window, _| {
                        window.on_next_frame(move |_, cx| {
                            let _ = line.update(cx, |p, cx| {
                                p.asked = false;
                                cx.notify();
                            });
                        });
                    });
                }
            } else {
                window.request_animation_frame();
            }
        }
        // The box is as wide as text that fits; the rest shows its start, whatever its alignment.
        let x = if rtl { width - full_width } else { px(0.) };
        let origin = bounds.origin
            + point(
                x + style.edge() + if rtl { offset } else { -offset },
                px(0.),
            );
        let paint = |origin: Point<Pixels>, window: &mut Window, cx: &mut App| {
            let Some((dim, end)) = &self.sung else {
                return style.paint_line(&self.line, origin, height, window, cx);
            };
            style.paint_line(dim, origin, height, window, cx);
            let mut lit = Bounds::new(origin, size(self.line.width(), height));
            if rtl {
                lit.origin.x += *end;
                lit.size.width -= *end;
            } else {
                lit.size.width = *end;
            }
            window.with_content_mask(Some(ContentMask { bounds: lit }), |window| {
                style.paint_line(&self.line, origin, height, window, cx);
            });
        };
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            paint(origin, window, cx);
            if active && offset > travel - full_width {
                let copy = origin + point(if rtl { -travel } else { travel }, px(0.));
                paint(copy, window, cx);
            }
        });
    }
}

impl Running {
    fn hover(&mut self, hovered: bool, delay: Duration, cx: &mut Context<Self>) {
        if hovered && !self.hovered && self.done {
            self.elapsed = delay;
            self.done = false;
            // Not the time since it came to rest.
            self.running = false;
            cx.notify();
        }
        self.hovered = hovered;
    }

    /// Has it drawn again in this many seconds.
    fn rest(&mut self, seconds: f32, cx: &mut Context<Self>) {
        if self.wake.is_some() {
            return;
        }
        let pause = cx
            .background_executor()
            .timer(Duration::from_secs_f32(seconds));
        self.wake = Some(cx.spawn(async move |this, cx| {
            pause.await;
            let _ = this.update(cx, |this, cx| {
                this.wake = None;
                cx.notify();
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::reads_from_right;

    #[::core::prelude::v1::test]
    fn a_text_reads_the_way_its_first_letter_does() {
        assert!(!reads_from_right("Mắt nhắm mắt mở"));
        assert!(reads_from_right("שלום world"));
        assert!(reads_from_right("«مرحبا» 2024"));
        assert!(!reads_from_right("1. world שלום"));
        assert!(!reads_from_right("♪ 123"));
        assert!(!reads_from_right("夜に駆ける"));
    }
}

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

//! The coach mark over a control: a scrim with the control cut out of it, and a white bubble with a caret that
//! points at it (FeatureTipPopup.kt). What it stands over tells of itself through [`Tipped`] and [`TipLayer`].

use super::{
    overlay::{Anchor, Overlay, Timing},
    text::Text,
};
use crate::theme::{self, Theme, motion::fast_out_slow_in, typography::Role};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

// FeatureTipPopup.kt:106. It goes at once.
const APPEAR: Timing = Timing::new(200, |t| fast_out_slow_in((t.as_secs_f32() / 0.2).min(1.)));
const VANISH: Timing = Timing::new(0, |_| 1.);
const GAP: f32 = 8.;
const MARGIN: f32 = 14.;
const CORNER: f32 = 16.;
/// A radius, as Compose states it.
const SHADOW: f32 = 16.;
const WIDTH: f32 = 320.;
const CARET: (f32, f32) = (14., 7.);

/// A page is on layer 0; the player and every sheet have one of their own.
pub type Layer = u64;

/// Something on screen a tip can point at has come, moved out of sight or gone.
#[derive(Clone)]
pub enum TipEvent {
    LayerOpened {
        layer: Layer,
        modal: bool,
    },
    LayerClosed(Layer),
    Placed {
        mark: u64,
        id: &'static str,
        layer: Layer,
        anchor: Anchor,
    },
    /// Whether four fifths of the control can be seen.
    Visible {
        mark: u64,
        visible: bool,
        /// Whether what it stands on is dark, which under a light theme the player and some pages are.
        dark: bool,
    },
    Gone(u64),
}

/// Hears from the controls and the surfaces as they come and go.
pub struct TipStage;
impl EventEmitter<TipEvent> for TipStage {}
struct Stage(Entity<TipStage>);
impl Global for Stage {}

/// Until it is there, nothing on screen tells anybody anything.
pub fn stage(cx: &mut App) -> Entity<TipStage> {
    let stage = cx.new(|_| TipStage);
    cx.set_global(Stage(stage.clone()));
    stage
}

/// Told once the window is drawn: whoever hears of it may draw again.
fn tell(event: TipEvent, cx: &mut App) {
    if let Some(stage) = cx.try_global::<Stage>().map(|stage| stage.0.clone()) {
        cx.defer(move |cx| stage.update(cx, |_, cx| cx.emit(event)));
    }
}

fn next() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

/// The layer a surface has for as long as it is drawn under this id. A modal one goes before all others.
pub(super) fn open_layer(
    id: impl Into<ElementId>,
    modal: bool,
    window: &mut Window,
    cx: &mut App,
) -> Layer {
    struct Open(Layer);
    window
        .use_keyed_state(id, cx, |_, cx| {
            let layer = next();
            tell(TipEvent::LayerOpened { layer, modal }, cx);
            cx.on_release(|open: &mut Open, cx| tell(TipEvent::LayerClosed(open.0), cx))
                .detach();
            Open(layer)
        })
        .read(cx)
        .0
}

/// A surface whose tips are its own.
#[derive(IntoElement)]
pub struct TipLayer {
    id: ElementId,
    modal: bool,
    child: AnyElement,
}

impl TipLayer {
    pub fn new(id: impl Into<ElementId>, modal: bool, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            modal,
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for TipLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut theme = Theme::current(cx);
        theme.tip_layer = open_layer(self.id, self.modal, window, cx);
        theme::scoped(theme, self.child)
    }
}

struct Mark {
    key: u64,
    anchor: Anchor,
    visible: Rc<Cell<bool>>,
}

/// A control with the tip of this id. It is as large as the control unless it is styled otherwise.
#[derive(IntoElement)]
pub struct Tipped {
    id: &'static str,
    enabled: bool,
    base: Div,
}

impl Tipped {
    pub fn new(id: &'static str, control: impl IntoElement) -> Self {
        Self {
            id,
            enabled: true,
            base: div().relative().flex_shrink_0().child(control),
        }
    }
    /// One among those that have a tip, without one of its own.
    pub fn plain(control: impl IntoElement) -> Self {
        Self::new("", control).enabled(false)
    }
    /// Without it there is only the control, as while that does nothing.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Styled for Tipped {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Tipped {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.enabled {
            return self.base;
        }
        let theme = Theme::current(cx);
        let (id, layer, dark) = (self.id, theme.tip_layer, theme.dark);
        let mark = window.use_keyed_state((ElementId::from("tip"), id), cx, |_, cx| {
            let (key, anchor) = (next(), Anchor::default());
            let placed = TipEvent::Placed {
                mark: key,
                id,
                layer,
                anchor: anchor.clone(),
            };
            tell(placed, cx);
            cx.on_release(|mark: &mut Mark, cx| tell(TipEvent::Gone(mark.key), cx))
                .detach();
            Mark {
                key,
                anchor,
                visible: Rc::default(),
            }
        });
        let mark = mark.read(cx);
        let (key, visible) = (mark.key, mark.visible.clone());
        self.base.child(mark.anchor.measure()).child(
            canvas(
                move |bounds, window, cx| {
                    let whole = Bounds::new(Point::default(), window.viewport_size());
                    let clip = window.content_mask().bounds.intersect(&whole);
                    let seen = shows(bounds.size, bounds.intersect(&clip).size);
                    if visible.replace(seen) != seen {
                        tell(
                            TipEvent::Visible {
                                mark: key,
                                visible: seen,
                                dark,
                            },
                            cx,
                        );
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

fn shows(whole: Size<Pixels>, seen: Size<Pixels>) -> bool {
    let area = |size: Size<Pixels>| f32::from(size.width) * f32::from(size.height);
    area(seen) > 0. && area(seen) >= area(whole) * 0.8
}

#[derive(IntoElement)]
pub struct FeatureTip {
    layer: Overlay,
    anchor: Anchor,
    dark: bool,
    title: SharedString,
    body: SharedString,
}
impl FeatureTip {
    pub fn new(
        id: impl Into<ElementId>,
        anchor: Anchor,
        dark: bool,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            layer: Overlay::new(id),
            anchor,
            dark,
            title: title.into(),
            body: body.into(),
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.layer.open = open;
        self
    }
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.dismiss = Some(Rc::new(dismiss));
        self
    }
}

/// Where the bubble and its caret stand in a window of this size, in the window's own coordinates whichever way
/// the language reads.
#[derive(Debug, PartialEq)]
struct Place {
    bubble: Point<f32>,
    caret: Point<f32>,
    below: bool,
    max_height: f32,
}

impl Place {
    /// `overlap` is how far the caret reaches into the bubble, so that no seam shows between them.
    fn of(control: Bounds<f32>, window: Size<f32>, bubble: Size<f32>, overlap: f32) -> Self {
        let margin = MARGIN.min(window.width / 2.);
        let under = (control.origin.y + control.size.height + GAP).clamp(0., window.height);
        let over = (control.origin.y - GAP).clamp(0., window.height);
        let centre = control.origin.x + control.size.width / 2.;
        let x = (centre - bubble.width / 2.)
            .min(window.width - margin - bubble.width)
            .max(margin);
        let max_height = (window.height - under).max(over);
        let height = bubble.height.min(max_height);
        let below = height <= window.height - under;
        let y = if below { under } else { over - height };
        let caret_width = CARET.0.min(bubble.width);
        let inset = CORNER.min((bubble.width - caret_width) / 2.);
        Self {
            bubble: point(x, y),
            caret: point(
                (centre - caret_width / 2.)
                    .clamp(x + inset, x + bubble.width - caret_width - inset),
                if below {
                    y - CARET.1 + overlap
                } else {
                    y + height - overlap
                },
            ),
            below,
            max_height,
        }
    }
}

impl RenderOnce for FeatureTip {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(anchor) = self
            .anchor
            .bounds()
            .filter(|bounds| bounds.size.width > px(0.) && bounds.size.height > px(0.))
        else {
            return div().absolute().into_any_element();
        };
        let Some((frame, text)) = self.layer.frame(
            (APPEAR, VANISH),
            Theme::current(cx),
            (self.title, self.body),
            w,
            cx,
        ) else {
            return div().absolute().into_any_element();
        };
        let viewport = w.viewport_size().map(f32::from);
        let widest = (viewport.width - 2. * MARGIN.min(viewport.width / 2.)).min(WIDTH);
        let measured = w
            .use_keyed_state((frame.id.clone(), "tip-size"), cx, |_, _| {
                Rc::new(Cell::new(size(px(0.), px(0.))))
            })
            .read(cx)
            .clone();
        let place = Place::of(
            anchor.map(f32::from),
            viewport,
            measured.get().map(f32::from),
            1. / w.scale_factor(),
        );
        let (alpha, below, tip) = (frame.progress, place.below, place.caret);
        let card = Bounds::new(place.bubble.map(px), measured.get());
        let caret_width = CARET.0.min(f32::from(measured.get().width));
        let scrim = black().opacity(alpha * if self.dark { 0.6 } else { 0.4 });
        let ink = rgb(0x3c3c3c);
        let card_dismiss = frame.dismiss();
        let title = text.0.clone();
        let line = |words: SharedString| {
            Text::new(words)
                .role(Role::BodyMedium)
                .size(12.)
                .line_height(16.8)
                .color(ink)
                .align(TextAlign::Center)
        };
        let contents = div()
            .absolute()
            .inset_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), w, _| {
                        let mut mask = PathBuilder::fill();
                        rounded(&mut mask, bounds, px(0.));
                        rounded(&mut mask, anchor, cut_out(anchor.size));
                        if let Ok(path) = mask.build() {
                            w.paint_path(path, scrim);
                        }
                        // The bubble's shadow, which stays off the control as well.
                        let shadow =
                            [
                                BoxShadow::new(px(0.), px(4.), black().opacity(0.18 * alpha))
                                    .blur_radius(px(SHADOW * 0.577_35 + 0.5)),
                            ];
                        for bounds in around(bounds, anchor) {
                            w.with_content_mask(Some(ContentMask { bounds }), |w| {
                                w.paint_drop_shadows(card, Corners::all(px(CORNER)), 0., &shadow);
                            });
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(place.bubble.x))
                    .top(px(place.bubble.y))
                    .w(px(widest))
                    .flex()
                    .items_start()
                    .child(
                        div()
                            .id("tip-bubble")
                            .test_support()
                            .relative()
                            .min_w_0()
                            .max_h(px(place.max_height))
                            .occlude()
                            .rounded(px(CORNER))
                            .bg(white())
                            .layer_opacity(alpha)
                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                cx.stop_propagation();
                                card_dismiss(w, cx);
                            })
                            .child(
                                div()
                                    .id("tip-text")
                                    .max_h(px(place.max_height))
                                    .overflow_y_scroll()
                                    .px(px(14.))
                                    .py(px(12.))
                                    .child(line(title.clone()).bold())
                                    .child(line(text.1.clone())),
                            )
                            .child(
                                canvas(
                                    move |b, w, _| {
                                        if measured.replace(b.size) != b.size {
                                            w.on_next_frame(|w, _| w.refresh());
                                        }
                                    },
                                    |_, (), _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            ),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), w, _| {
                        let (top, foot) = (tip.y, tip.y + CARET.1);
                        let (peak, base) = if below { (top, foot) } else { (foot, top) };
                        let at = |x: f32, y: f32| point(px(x), px(y));
                        let mut caret = PathBuilder::fill();
                        caret.move_to(at(tip.x + caret_width / 2., peak));
                        caret.line_to(at(tip.x + caret_width, base));
                        caret.line_to(at(tip.x, base));
                        caret.close();
                        if let Ok(path) = caret.build() {
                            w.paint_path(path, white().opacity(alpha));
                        }
                    },
                )
                .absolute()
                .inset_0(),
            );
        frame.modal(
            gpui_kit::Role::Dialog,
            Some(title),
            transparent_black(),
            contents,
            w,
        )
    }
}

/// A square control, an icon button, is round on screen, and so is the hole over it.
fn cut_out(control: Size<Pixels>) -> Pixels {
    let half = control.width.min(control.height) / 2.;
    if (control.width - control.height).abs() <= px(2.) {
        half
    } else {
        half.min(px(10.))
    }
}

/// The window without `hole`, in four parts.
fn around(window: Bounds<Pixels>, hole: Bounds<Pixels>) -> [Bounds<Pixels>; 4] {
    let part =
        |left, top, right, bottom| Bounds::from_corners(point(left, top), point(right, bottom));
    let (left, right) = (hole.left(), hole.right());
    [
        part(window.left(), window.top(), left, window.bottom()),
        part(right, window.top(), window.right(), window.bottom()),
        part(left, window.top(), right, hole.top()),
        part(left, hole.bottom(), right, window.bottom()),
    ]
}

fn rounded(path: &mut PathBuilder, b: Bounds<Pixels>, r: Pixels) {
    let (l, t, e, d) = (b.left(), b.top(), b.right(), b.bottom());
    path.move_to(point(l + r, t));
    for (side, corner) in [
        (point(e - r, t), point(e, t + r)),
        (point(e, d - r), point(e - r, d)),
        (point(l + r, d), point(l, d - r)),
        (point(l, t + r), point(l + r, t)),
    ] {
        path.line_to(side);
        path.arc_to(point(r, r), px(0.), false, true, corner);
    }
    path.close();
}

#[cfg(test)]
mod tests {
    use super::{Place, around, cut_out, shows};
    use gpui_kit::{Bounds, bounds, point, px, size};

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<f32> {
        bounds(point(x, y), size(width, height))
    }

    #[test]
    fn the_bubble_stands_under_its_control_and_over_it_where_there_is_no_room() {
        let window = size(1000., 700.);
        let bubble = size(200., 80.);
        let under = Place::of(at(400., 100., 40., 40.), window, bubble, 1.);
        assert_eq!((under.bubble, under.below), (point(320., 148.), true));
        assert_eq!(under.caret, point(413., 142.));
        let over = Place::of(at(400., 640., 40., 40.), window, bubble, 1.);
        assert_eq!((over.bubble, over.below), (point(320., 552.), false));
        assert_eq!(over.caret, point(413., 631.));
    }

    #[test]
    fn the_shadow_falls_everywhere_but_on_the_control() {
        let control = at(400., 100., 40., 30.).map(px);
        let parts = around(at(0., 0., 1000., 700.).map(px), control);
        let covered = |x: f32, y: f32| {
            let at = point(px(x), px(y));
            parts.iter().filter(|part| part.contains(&at)).count()
        };
        assert_eq!(covered(420., 115.), 0);
        for (x, y) in [
            (399., 115.),
            (441., 115.),
            (420., 99.),
            (420., 131.),
            (5., 5.),
            (999., 699.),
        ] {
            assert_eq!(covered(x, y), 1, "{x}, {y}");
        }
    }

    #[test]
    fn it_keeps_clear_of_the_edges_and_its_caret_of_its_corners() {
        let window = size(1000., 700.);
        let bubble = size(320., 80.);
        let left = Place::of(at(0., 10., 20., 20.), window, bubble, 1.);
        assert_eq!((left.bubble.x, left.caret.x), (14., 30.));
        let right = Place::of(at(980., 10., 20., 20.), window, bubble, 1.);
        assert_eq!((right.bubble.x, right.caret.x), (666., 956.));
        // Longer than there is room for on either side, it takes the larger one and scrolls.
        let long = Place::of(at(400., 300., 40., 40.), window, size(320., 900.), 1.);
        assert_eq!((long.max_height, long.below), (352., true));
    }

    #[test]
    fn a_square_control_shows_through_a_round_hole() {
        assert_eq!(cut_out(size(px(48.), px(46.))), px(23.));
        assert_eq!(cut_out(size(px(200.), px(48.))), px(10.));
        assert_eq!(cut_out(size(px(200.), px(12.))), px(6.));
    }

    #[test]
    fn a_control_counts_as_seen_from_four_fifths_of_it() {
        let whole = size(px(100.), px(50.));
        assert!(shows(whole, whole));
        assert!(shows(whole, size(px(100.), px(40.))));
        assert!(!shows(whole, size(px(100.), px(39.))));
        assert!(!shows(size(px(0.), px(0.)), size(px(0.), px(0.))));
    }
}

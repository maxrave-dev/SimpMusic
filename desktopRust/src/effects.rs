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
    color::lerp,
    metrics::{MEDIA_CARD_RADIUS, SHEET_RADIUS},
    motion::{Motion, smoothstep, tween},
};
use gpui_kit::{
    base::motion::{spring, transition},
    prelude::FluentBuilder as _,
    *,
};
use image::{
    Frame, Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use std::sync::{Arc, LazyLock};

pub fn bar_fade(away_from_top: bool, window: &mut Window, cx: &mut App) -> f32 {
    transition(
        "bar-fade",
        if away_from_top { 1. } else { 0. },
        tween(300, smoothstep),
        window,
        cx,
    )
}

/// A blur of Compose's, which goes by its radius. The engine's goes by how far a point spreads, its deviation; taken for
/// one another they leave a pane nothing to show but fog.
pub fn blur(radius: f32) -> Pixels {
    px((radius * 0.577_35).max(0.01))
}

pub fn bar_ultra_thin(surface: Hsla, dark: bool, opacity: f32) -> Div {
    bar_tinted(surface, if dark { 0.55 } else { 0.35 }, opacity)
}

pub fn bar_tinted(tint: Hsla, alpha: f32, opacity: f32) -> Div {
    div()
        .backdrop_blur(blur(24.))
        .backdrop_tint(tint, alpha)
        .opacity(opacity)
}

#[derive(Clone, Copy, Debug)]
pub enum Glass {
    Control,
    /// A pill with several controls on it, whose rim is half as wide.
    Pill,
    Capsule,
    Sheet,
}

/// The light along the rim of a pane. None if the renderer cannot take the shader.
static RIM: LazyLock<Option<Shader>> = LazyLock::new(|| {
    Shader::new(ShaderSource::new(
        "glass-rim",
        include_str!("glass_rim.wgsl"),
    ))
    .ok()
});

#[derive(Clone, Copy, Default)]
struct Press {
    progress: f32,
    point: Option<Point<Pixels>>,
}

pub fn glass(surface: Div, kind: Glass, theme: &Theme, radius: f32) -> Div {
    draw_glass(surface, kind, theme, radius, Press::default(), 1.)
}

fn draw_glass(
    surface: Div,
    kind: Glass,
    theme: &Theme,
    radius: f32,
    press: Press,
    rim: f32,
) -> Div {
    let sheet = matches!(kind, Glass::Sheet);
    let capsule = matches!(kind, Glass::Capsule);
    let surface = surface.rounded(px(radius)).relative();
    if !theme.appearance.liquid_glass {
        let fill = if sheet {
            theme.sheet_colors().container
        } else if capsule {
            theme.scheme.surface_container
        } else {
            theme.scheme.surface_container_highest.opacity(0.8)
        };
        return surface.bg(fill);
    }
    let lum: f32 = if capsule {
        if theme.dark { 0.3 } else { 0.8 }
    } else {
        0.5
    };
    let base = if sheet {
        if !theme.dark && theme.sheet_over_dark {
            0.75
        } else {
            0.38
        }
    } else {
        mix(0.12, 0.5, ((lum - 0.3) / 0.5).clamp(0., 1.))
    };
    let l = (lum * 2. - 1.).abs() * (lum * 2. - 1.);
    let clear = ((0.5 - theme.appearance.tint) * 2.).clamp(0., 1.);
    let frost = ((theme.appearance.tint - 0.5) * 2.).clamp(0., 1.);
    let soft = (8. + l * if l > 0. { 8. } else { 6. })
        * if sheet {
            3.
        } else if capsule {
            1.2
        } else {
            1.
        };
    let soft = soft * mix(1., 0.25, clear) * mix(1., 4., frost) + 2. * press.progress;
    let veil = base * mix(1., 0.3, clear);
    let white: Hsla = rgb(0xffffff).into();
    // LiquidGlassContainer.kt:394 and, for a sheet, ModalBottomSheet.kt:2149.
    let lens = if sheet {
        BackdropLens {
            height: (0., px(12.)),
            amount: (0., px(24.)),
        }
    } else {
        BackdropLens {
            height: (0.25, px(2. * press.progress)),
            amount: (0.5, px(0.)),
        }
    };
    let surface = surface
        .backdrop_blur(blur(soft))
        // vibrancy() and colorControls() each saturate by 1.5.
        .backdrop_saturate(1.5 * 1.5)
        .backdrop_tint(white, 0.05)
        .backdrop_lens(lens)
        .bg(if theme.dark {
            dark_veil(veil, frost)
        } else {
            white.opacity(mix(veil, base.max(0.85), frost))
        });
    let width = if capsule || matches!(kind, Glass::Pill) {
        0.5
    } else {
        1.
    };
    let inner_shadow = sheet.then(|| sheet_edge(radius, if theme.dark { 0.35 } else { 0.12 }));
    let glow = (press.progress > 0.).then(|| press_glow(radius, press));
    let surface = surface
        .children(inner_shadow)
        .children(glow)
        .child(rim_light(radius, width, rim));
    if press.progress == 0. {
        surface
    } else {
        surface.layer_scale(1. + press.progress * if capsule { 0.04 } else { 0.12 })
    }
}

/// Black giving way to `#666666` at 0.3, the second drawn over the first.
fn dark_veil(veil: f32, frost: f32) -> Hsla {
    let grey = 0.3 * frost;
    let alpha = grey + veil * (1. - frost) * (1. - grey);
    hsla(0., 0., 0.4 * grey / alpha.max(f32::EPSILON), alpha)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Light from the top left on the rim of a pane, which comes through at the bottom right too: `Highlight(width)` of
/// Kyant's Backdrop.
fn rim_light(radius: f32, width: f32, strength: f32) -> Div {
    overlay().child(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                if let Some(shader) = RIM.as_ref() {
                    let light = ShaderInstance::default().param(0, width).param(1, strength);
                    window.paint_shader(bounds, Corners::all(px(radius)), shader, light);
                }
            },
        )
        .size_full(),
    )
}

fn overlay() -> Div {
    div().absolute().inset_0().size_full()
}

fn sheet_edge(radius: f32, alpha: f32) -> Div {
    overlay().child(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                for i in 0..12 {
                    let inset = px(i as f32);
                    let edge = Bounds::new(
                        bounds.origin + point(inset, inset),
                        bounds.size - size(inset * 2., inset * 2.),
                    );
                    if edge.size.width <= px(0.) || edge.size.height <= px(0.) {
                        break;
                    }
                    window.paint_quad(quad(
                        edge,
                        px((radius - i as f32).max(0.)),
                        rgba(0),
                        px(1.),
                        Hsla::from(rgb(0)).opacity(alpha * (1. - i as f32 / 12.) / 6.),
                        BorderStyle::Solid,
                    ));
                }
            },
        )
        .size_full(),
    )
}

thread_local! {
    static GLOW: Arc<RenderImage> = Arc::new(RenderImage::new([Frame::new(RgbaImage::from_fn(96, 96, |x, y| {
        let distance = ((x as f32 - 47.5).hypot(y as f32 - 47.5) / 47.5).min(1.);
        Rgba([255,255,255, ((1. - distance) * 255.) as u8])
    }))]));
}

fn press_glow(radius: f32, press: Press) -> Div {
    overlay().opacity(0.18 * press.progress.min(1.)).child(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let radius_of_glow = bounds.size.width.min(bounds.size.height) * 1.2;
                let center = press.point.unwrap_or(bounds.center());
                let spread = Bounds::new(
                    center - point(radius_of_glow, radius_of_glow),
                    size(radius_of_glow * 2., radius_of_glow * 2.),
                );
                GLOW.with(|image| {
                    let _ = window.paint_image(
                        bounds,
                        spread,
                        px(radius).into(),
                        image.clone(),
                        0,
                        false,
                    );
                });
            },
        )
        .size_full(),
    )
}

#[derive(IntoElement)]
pub struct GlassControl {
    id: ElementId,
    surface: Div,
    kind: Glass,
    radius: f32,
}

pub fn glass_control(
    id: impl Into<ElementId>,
    surface: Div,
    kind: Glass,
    radius: f32,
) -> GlassControl {
    GlassControl {
        id: id.into(),
        surface,
        kind,
        radius,
    }
}

impl RenderOnce for GlassControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let element = interaction.glass(self.surface, self.kind, self.radius, true, 1., window, cx);
        interaction.bind(element.id(self.id))
    }
}

struct Pointer {
    focus: FocusHandle,
    hover: bool,
    pressed: bool,
    at: Option<Point<Pixels>>,
    focused: bool,
    // Material shows the latest of hover and focus.
    focused_last: bool,
}

fn pointer_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Pointer> {
    window.use_keyed_state(id.clone(), cx, |_, cx| Pointer {
        focus: cx.focus_handle(),
        hover: false,
        pressed: false,
        at: None,
        focused: false,
        focused_last: false,
    })
}

fn bind_pointer<E: StatefulInteractiveElement>(el: E, state: Entity<Pointer>) -> E {
    let hover = state.clone();
    let down = state.clone();
    let movement = state.clone();
    let outside = state.clone();
    el.on_hover(move |inside, _, cx| {
        hover.update(cx, |state, cx| {
            state.hover = *inside;
            state.focused_last &= !inside;
            cx.notify();
        })
    })
    .on_mouse_down(MouseButton::Left, move |e, _, cx| {
        down.update(cx, |state, cx| {
            state.pressed = true;
            state.at = Some(e.position);
            cx.notify();
        })
    })
    .on_mouse_move(move |e, _, cx| {
        movement.update(cx, |state, cx| {
            if state.pressed {
                state.at = Some(e.position);
                cx.notify();
            }
        })
    })
    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
        state.update(cx, |state, cx| {
            state.pressed = false;
            cx.notify();
        })
    })
    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
        outside.update(cx, |state, cx| {
            state.pressed = false;
            cx.notify();
        })
    })
}

pub(crate) struct ControlInteraction {
    id: ElementId,
    state: Entity<Pointer>,
}

impl ControlInteraction {
    pub(crate) fn new(id: ElementId, window: &mut Window, cx: &mut App) -> Self {
        let state = pointer_state(&id, window, cx);
        Self { id, state }
    }

    pub(crate) fn focus(&self, cx: &App) -> FocusHandle {
        self.state.read(cx).focus.clone()
    }

    /// Focus shows only to someone who moves it with the keyboard: a click leaves it behind as well.
    pub(crate) fn focus_shows(&self, window: &Window, cx: &App) -> bool {
        self.state.read(cx).focus.is_focused(window) && window.last_input_was_keyboard()
    }

    pub(crate) fn hovered(&self, cx: &App) -> bool {
        self.state.read(cx).hover
    }

    pub(crate) fn pressed(&self, cx: &App) -> bool {
        self.state.read(cx).pressed
    }

    pub(crate) fn bind<E: StatefulInteractiveElement + Styled>(&self, target: E) -> E {
        bind_pointer(target.cursor_pointer(), self.state.clone())
    }

    /// Glass that swells while this control is held, unless `swell` is off; `rim` fades its edge.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glass(
        &self,
        surface: Div,
        kind: Glass,
        radius: f32,
        swell: bool,
        rim: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let theme = Theme::current(cx);
        let point = self.state.read(cx).at;
        let progress = if theme.appearance.liquid_glass {
            spring(
                (self.id.clone(), "glass-press"),
                if swell && self.pressed(cx) { 1_f32 } else { 0. },
                Motion::GlassPress.spring().with_epsilon(0.001),
                window,
                cx,
            )
        } else {
            0.
        };
        draw_glass(
            surface,
            kind,
            &theme,
            radius,
            Press { progress, point },
            rim,
        )
    }

    pub(crate) fn layer(&self, shape: Div, color: Hsla, window: &mut Window, cx: &mut App) -> Div {
        let focused = self.focus_shows(window, cx);
        let (hover, pressed, focused_last) = self.state.update(cx, |p, _| {
            if p.focused != focused {
                p.focused = focused;
                p.focused_last = focused;
            }
            (p.hover, p.pressed, p.focused_last)
        });
        let (layer, fade) = if focused && (focused_last || !hover) {
            (0.04, 45)
        } else {
            (if hover { 0.03 } else { 0. }, 15)
        };
        let layer = transition(
            (self.id.clone(), "state-layer"),
            layer,
            tween(fade, |t| t),
            window,
            cx,
        );
        let press = transition(
            (self.id.clone(), "press"),
            if pressed { 0.04 } else { 0. },
            tween(if pressed { 75 } else { 150 }, |t| t),
            window,
            cx,
        );
        shape.bg(color.opacity(layer + press - layer * press))
    }
}

#[derive(IntoElement)]
pub struct Interactive {
    id: ElementId,
    color: Hsla,
    radius: f32,
    card: Option<Hsla>,
    content: AnyElement,
}

/// Material's state layer over `content`, in its content colour and at the app's softer alphas (Theme.kt:272).
pub fn interactive(
    id: impl Into<ElementId>,
    color: Hsla,
    radius: f32,
    content: impl IntoElement,
) -> Interactive {
    Interactive {
        id: id.into(),
        color,
        radius,
        card: None,
        content: content.into_any_element(),
    }
}

impl Interactive {
    /// A Home card: `tint` also comes up under it (AdapterItems.kt:504).
    pub fn card(mut self, tint: Hsla) -> Self {
        self.card = Some(tint);
        self.radius = MEDIA_CARD_RADIUS;
        self
    }
}

impl RenderOnce for Interactive {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let focus = interaction.focus(cx);
        let under = self.card.map(|tint| {
            let alpha = spring(
                (self.id.clone(), "card"),
                if interaction.hovered(cx) || interaction.focus_shows(window, cx) {
                    0.07_f32
                } else {
                    0.
                },
                Motion::Default.spring(),
                window,
                cx,
            );
            overlay().rounded(px(self.radius)).bg(tint.opacity(alpha))
        });
        let layer = interaction.layer(overlay().rounded(px(self.radius)), self.color, window, cx);
        interaction.bind(
            div()
                .id(self.id)
                .relative()
                .track_focus(&focus)
                .children(under)
                .child(self.content)
                .child(layer),
        )
    }
}

pub fn content_mask(el: Div, top: f32, right: f32, bottom: f32, left: f32) -> Div {
    el.fade_edges(px(top), px(bottom))
        .fade_sides(px(left), px(right))
}

/// Fades what it lies over into a `ground` of one colour, away from the middle: what `fade_sides` shows there, without
/// drawing the row into a picture as large as the window first.
pub(crate) fn side_fade(ground: Hsla, to_left: bool) -> impl IntoElement {
    const BANDS: usize = 12;
    let color = move |i: usize| ground.opacity(smoothstep(i as f32 / BANDS as f32));
    div()
        .size_full()
        .flex()
        .when(to_left, |row| row.flex_row_reverse())
        .children((0..BANDS).map(|i| {
            div().flex_1().h_full().bg(linear_gradient(
                if to_left { 270. } else { 90. },
                linear_color_stop(color(i), 0.),
                linear_color_stop(color(i + 1), 1.),
            ))
        }))
}

pub fn scrim(from: Hsla, to: Hsla) -> impl IntoElement {
    held_scrim(from, to, 0., 1.)
}

/// The same with `from` held down to one share of the height, and `to` from another one on.
pub fn held_scrim(from: Hsla, to: Hsla, start: f32, end: f32) -> impl IntoElement {
    const BANDS: usize = 24;
    let color = move |i: usize| lerp(from, to, smoothstep(i as f32 / BANDS as f32));
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            // Bands that meet between two device pixels show a line where they overlap.
            let scale = window.scale_factor();
            let at = |share: f32| {
                let y = f32::from(bounds.top()) + f32::from(bounds.size.height) * share;
                px((y * scale).round() / scale)
            };
            let edge = |i: usize| at(start + (end - start) * i as f32 / BANDS as f32);
            let mut band = |top: Pixels, bottom: Pixels, from: Hsla, to: Hsla| {
                if bottom > top {
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            point(bounds.left(), top),
                            point(bounds.right(), bottom),
                        ),
                        linear_gradient(
                            180.,
                            linear_color_stop(from, 0.),
                            linear_color_stop(to, 1.),
                        ),
                    ));
                }
            };
            band(at(0.), edge(0), from, from);
            for i in 0..BANDS {
                band(edge(i), edge(i + 1), color(i), color(i + 1));
            }
            band(edge(BANDS), at(1.), to, to);
        },
    )
    .size_full()
}

/// `held_scrim` from nothing to `to` for a picture with corners as round as `radius`: its last band is as tall as they
/// are and round itself, which spares it `clip_corners`.
pub fn foot_scrim(to: Hsla, radius: f32) -> impl IntoElement {
    const BANDS: usize = 20;
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let scale = window.scale_factor();
            let (top, tall) = (f32::from(bounds.top()), f32::from(bounds.size.height));
            let foot = 1. - radius / tall.max(radius);
            let color = |share: f32| to.opacity(smoothstep(share));
            let at = |share: f32| px(((top + tall * share) * scale).round() / scale);
            let mut band = |from: f32, until: f32, corners: Corners<Pixels>| {
                window.paint_quad(
                    fill(
                        Bounds::from_corners(
                            point(bounds.left(), at(from)),
                            point(bounds.right(), at(until)),
                        ),
                        linear_gradient(
                            180.,
                            linear_color_stop(color(from), 0.),
                            linear_color_stop(color(until), 1.),
                        ),
                    )
                    .corner_radii(corners),
                );
            };
            let edge = |i: usize| foot * i as f32 / BANDS as f32;
            for i in 0..BANDS {
                band(edge(i), edge(i + 1), Corners::default());
            }
            let round = Corners {
                bottom_left: px(radius),
                bottom_right: px(radius),
                ..Corners::default()
            };
            band(foot, 1., round);
        },
    )
    .size_full()
}

/// `from` turning into `to` along a line at `degrees` below the horizontal, eased with smoothstep
/// like angledGradientBackground (UIExt.kt:220). Exact while both are opaque or share one colour.
pub fn angled_tint(from: Hsla, to: Hsla, degrees: f32) -> impl IntoElement {
    // A gradient here has two stops, so each layer brings the ones under it one step along the curve.
    const PIECES: usize = 8;
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            if width <= 0. || height <= 0. {
                return;
            }
            let (sin, cos) = degrees.to_radians().sin_cos();
            // The engine squeezes the angle by the element's shape and measures its stops along the side the
            // line runs nearest to; Compose keeps the angle and ends the line at the element's edge.
            let angle = (sin * width).atan2(cos * height).to_degrees() + 90.;
            let side = if cos.abs() > sin.abs() { width } else { height };
            let length = (width / cos.abs()).min(height / sin.abs());
            let stop = |t: f32| 0.5 + (t - 0.5) * length / side;
            window.paint_quad(fill(bounds, from));
            for i in 0..PIECES {
                let (start, end) = (i as f32 / PIECES as f32, (i + 1) as f32 / PIECES as f32);
                let next = lerp(from, to, smoothstep(end));
                let bare = 1. - mix(from.a, to.a, smoothstep(start));
                let cover = if bare > 0. {
                    1. - (1. - next.a) / bare
                } else {
                    1.
                };
                window.paint_quad(fill(
                    bounds,
                    linear_gradient(
                        angle,
                        linear_color_stop(next.alpha(0.), stop(start)),
                        linear_color_stop(next.alpha(cover), stop(end)),
                    ),
                ));
            }
        },
    )
    .size_full()
}

/// `from` in the top right corner turning into `to` in the bottom left one, along the straight line between them
/// (Compose's linearGradient from (∞, 0) to (0, ∞)).
pub fn corner_tint(from: Hsla, to: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            if width <= 0. || height <= 0. {
                return;
            }
            let length = width.hypot(height);
            let (cos, sin) = (-width / length, height / length);
            // As in `angled_tint`: the engine squeezes the angle and measures stops along the nearer side.
            let angle = (sin * width).atan2(cos * height).to_degrees() + 90.;
            let side = width.max(height);
            let stop = |t: f32| 0.5 + (t - 0.5) * length / side;
            window.paint_quad(fill(
                bounds,
                linear_gradient(
                    angle,
                    linear_color_stop(from, stop(0.)),
                    linear_color_stop(to, stop(1.)),
                ),
            ));
        },
    )
    .size_full()
}

pub fn blurred_picture(
    image: &RgbaImage,
    width: u32,
    height: u32,
    radius: f32,
) -> Arc<RenderImage> {
    let longer = width.max(height).max(1) as f32;
    let factor = (256. / longer).min(1.);
    let (w, h) = (
        (width as f32 * factor).round().max(1.) as u32,
        (height as f32 * factor).round().max(1.) as u32,
    );
    let (src_w, src_h) = image.dimensions();
    let aspect = w as f32 / h as f32;
    let crop_w = src_w.min((src_h as f32 * aspect).round().max(1.) as u32);
    let crop_h = src_h.min((src_w as f32 / aspect).round().max(1.) as u32);
    let crop = imageops::crop_imm(
        image,
        (src_w - crop_w) / 2,
        (src_h - crop_h) / 2,
        crop_w,
        crop_h,
    );
    let small = imageops::resize(&*crop, w, h, FilterType::Triangle);
    let mut pixels = imageops::blur(&small, (radius * 0.57735 + 0.5) * factor);
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(pixels)]))
}

/// `content` is as round as this by itself: it is cut only while it is larger than its box.
pub fn hover_zoom(content: impl IntoElement, radius: f32, progress: f32) -> Div {
    if progress <= 0. {
        return div().size_full().child(content);
    }
    div().size_full().rounded(px(radius)).clip_corners().child(
        div()
            .size_full()
            .layer_scale(1. + 0.06 * progress.clamp(0., 1.))
            .child(content),
    )
}

/// Rounds the box it lies over by painting its corners in the colour `around` it. What `clip_corners` rounds is drawn
/// into a picture as large as the window first.
pub(crate) fn round_over(radius: f32, around: Hsla) -> Div {
    // The point of a corner is 0.42 of the radius away from its arc.
    let edge = (radius * 0.42).ceil();
    div()
        .absolute()
        .inset(px(-edge))
        .rounded(px(radius + edge))
        .border(px(edge))
        .border_color(around)
}

pub(crate) fn clip_corners(element: Div, radius: f32) -> Div {
    element.rounded(px(radius)).clip_corners()
}

pub fn group_opacity(content: impl IntoElement, opacity: f32) -> Div {
    div().layer_opacity(opacity).child(content)
}

pub fn sheet_preview(theme: &Theme) -> Div {
    glass(
        div(),
        Glass::Sheet,
        theme,
        if theme.appearance.liquid_glass {
            SHEET_RADIUS
        } else {
            8.
        },
    )
}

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

//! What stands round and beside the window under run.sh --hot, after the dev tools of Compose Hot Reload:
//! github.com/JetBrains/compose-hot-reload, whose sizes, colours and pictures (assets/hot) these are.

use super::{
    Act, Click, overlay::floating, progress::Progress, scrollbar::Scrollbar, text::MONOSPACE,
};
use crate::theme::motion::{fast_out_slow_in, tween};
use gpui_kit::{
    base::{SelectableText, TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

// DtColors.kt, ReloadColors.kt
const GROUND: u32 = 0x2b2d30;
const SURFACE: u32 = 0x3c3f41;
const LIVELY: u32 = 0x4e5254;
const LINE: u32 = 0x5e6060;
const SECOND: u32 = 0xbbbbbb;
const GREEN: u32 = 0x21d789;
const YELLOW: u32 = 0xffcb6b;
const ORANGE: u32 = 0xfc801d;
const RED: u32 = 0xfe2857;
/// On orange.
const INK: u32 = 0x1e1f22;
// ReloadAnimationSpec.kt, in seconds
const CHANGE: f32 = 0.512;
const STAND: f32 = 0.512;
const FADE: f32 = 1.024;

/// The window's own corners, or near them.
const RADIUS: f32 = if cfg!(target_os = "macos") { 16. } else { 12. };

#[derive(Clone, Copy)]
pub enum Picture {
    Sync,
    Delete,
    Log,
    Restart,
    Close,
    Copy,
    File,
    Error,
    Expand,
}

/// All of `Picture`, by what the assets are asked for.
const PICTURES: [(&str, &[u8]); 9] = [
    ("hot/sync", include_bytes!("../../assets/hot/sync.svg")),
    ("hot/delete", include_bytes!("../../assets/hot/delete.svg")),
    ("hot/log", include_bytes!("../../assets/hot/log.svg")),
    (
        "hot/restart",
        include_bytes!("../../assets/hot/restart.svg"),
    ),
    ("hot/close", include_bytes!("../../assets/hot/close.svg")),
    ("hot/copy", include_bytes!("../../assets/hot/copy.svg")),
    ("hot/file", include_bytes!("../../assets/hot/file.svg")),
    ("hot/error", include_bytes!("../../assets/hot/error.svg")),
    ("hot/expand", include_bytes!("../../assets/hot/expand.svg")),
];

pub(crate) fn picture(path: &str) -> Option<&'static [u8]> {
    let mut all = PICTURES.iter();
    all.find_map(|&(name, bytes)| (name == path).then_some(bytes))
}

fn drawn(picture: Picture, size: f32, tint: Hsla) -> Svg {
    svg()
        .path(PICTURES[picture as usize].0)
        .size(px(size))
        .flex_shrink_0()
        .text_color(tint)
}

/// The one with colours of its own.
fn error(size: f32) -> Img {
    img(PICTURES[Picture::Error as usize].0)
        .size(px(size))
        .flex_shrink_0()
}

/// How the last change stands, and since when.
#[derive(Clone, Copy, PartialEq)]
pub enum ReloadState {
    Idle,
    Building(Duration),
    Done(Duration),
    Failed(Duration),
}

impl ReloadState {
    /// `idle` tinted with how it stands, and whether that goes on changing: DtStatusColor.kt.
    fn tint(self, idle: Hsla) -> (Hsla, bool) {
        let share = |run: Duration| (run.as_secs_f32() / CHANGE).min(1.);
        let color = |hex: u32| Hsla::from(rgb(hex));
        match self {
            Self::Idle => (idle, false),
            Self::Building(run) => (mixed(idle, color(ORANGE), share(run)), true),
            Self::Failed(run) => (
                mixed(color(ORANGE), color(RED), share(run)),
                share(run) < 1.,
            ),
            Self::Done(run) if share(run) < 1. => {
                (mixed(color(ORANGE), color(GREEN), share(run)), true)
            }
            Self::Done(run) => {
                let gone = ((run.as_secs_f32() - CHANGE - STAND) / FADE).clamp(0., 1.);
                (mixed(color(GREEN), idle, gone), gone < 1.)
            }
        }
    }
}

fn mixed(from: Hsla, to: Hsla, share: f32) -> Hsla {
    let (from, to) = (Rgba::from(from), Rgba::from(to));
    let mix = |from: f32, to: f32| from + (to - from) * share;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: mix(from.a, to.a),
    }
    .into()
}

/// A line round `bounds` whose colour depends on the place.
fn ring(
    bounds: Bounds<Pixels>,
    radius: f32,
    width: f32,
    window: &mut Window,
    color: impl Fn(Point<Pixels>) -> Hsla,
) {
    const STEP: f32 = 6.;
    const BENDS: usize = 8;
    let half = width / 2.;
    let (w, h) = (
        f32::from(bounds.size.width) - width,
        f32::from(bounds.size.height) - width,
    );
    let r = (radius - half).min(w / 2.).min(h / 2.);
    let at = |x: f32, y: f32| bounds.origin + point(px(half + x), px(half + y));
    // Each side from where the corner before it ends, and the middle of the corner after it.
    let sides = [
        ((r, 0.), (1., 0.), w - 2. * r, (w - r, r)),
        ((w, r), (0., 1.), h - 2. * r, (w - r, h - r)),
        ((w - r, h), (-1., 0.), w - 2. * r, (r, h - r)),
        ((0., h - r), (0., -1.), h - 2. * r, (r, r)),
    ];
    for (side, ((x, y), (dx, dy), long, (cx, cy))) in sides.into_iter().enumerate() {
        let steps = (long / STEP).ceil().max(1.) as usize;
        let step = long / steps as f32;
        for index in 0..steps {
            let (from, to) = (index as f32 * step, (index + 1) as f32 * step);
            let (a, b) = (
                at(x + dx * from, y + dy * from),
                at(x + dx * to, y + dy * to),
            );
            let across = point(px(half * dy.abs()), px(half * dx.abs()));
            let place = Bounds::from_corners(a.min(&b) - across, a.max(&b) + across);
            window.paint_quad(fill(place, color(place.center())));
        }
        let bend = |index: usize| {
            let turn = (side as f32 - 1. + index as f32 / BENDS as f32) * TAU / 4.;
            at(cx + r * turn.cos(), cy + r * turn.sin())
        };
        for index in 0..BENDS {
            let mut path = PathBuilder::stroke(px(width));
            path.move_to(bend(index));
            path.line_to(bend(index + 1));
            if let Ok(path) = path.build() {
                window.paint_path(path, color(bend(index)));
            }
        }
    }
}

fn ring_of(
    radius: f32,
    width: f32,
    color: impl Fn(Bounds<Pixels>, Point<Pixels>) -> Hsla + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            ring(bounds, radius, width, window, |place| color(bounds, place));
        },
    )
    .absolute()
    .inset_0()
}

/// The frame round the window, over everything in it. MagicBorderEffect.kt while it builds, then green once the change
/// is in, or red.
#[derive(IntoElement)]
pub struct ReloadEdge(pub ReloadState);

impl RenderOnce for ReloadEdge {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        const WIDTH: f32 = 3.;
        const TURN: f32 = 4.;
        let (color, changes) = self.0.tint(transparent_black());
        if changes {
            window.request_animation_frame();
        }
        let frame = match self.0 {
            ReloadState::Idle => return Empty.into_any_element(),
            ReloadState::Building(run) => {
                let run = run.as_secs_f32();
                let turned = fast_out_slow_in((run / TURN).fract());
                let there = (run / CHANGE).min(1.);
                ring_of(RADIUS, WIDTH, move |bounds, place| {
                    let from = place - bounds.center();
                    let angle = f32::from(from.y).atan2(f32::from(from.x)) / TAU;
                    hsla((angle + turned).rem_euclid(1.), 1., 0.55, there)
                })
                .into_any_element()
            }
            _ if color.a == 0. => return Empty.into_any_element(),
            _ => div()
                .absolute()
                .inset_0()
                .rounded(px(RADIUS))
                .border(px(WIDTH))
                .border_color(color)
                .into_any_element(),
        };
        let room = window.viewport_size();
        floating(
            div()
                .id("reload-edge")
                .test_support()
                .relative()
                .w(room.width)
                .h(room.height)
                .child(frame),
            usize::MAX,
        )
    }
}

fn words(text: impl Into<SharedString>, size: f32, color: impl Into<Hsla>) -> Div {
    div()
        .font_family(".SystemUIFont")
        .text_size(px(size))
        .line_height(px((size * 1.35).round()))
        .text_color(color.into())
        .child(text.into())
}

fn code(text: impl Into<SharedString>, size: f32) -> Div {
    code_style(div(), size).child(text.into())
}

fn code_style(place: Div, size: f32) -> Div {
    place
        .font_family(MONOSPACE)
        .text_size(px(size))
        .line_height(px((size * 1.35).round()))
        .text_color(rgb(SECOND))
}

/// DtIconButton.kt
fn tool(id: impl Into<ElementId>, picture: Picture, size: f32, click: Click) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|button| button.bg(rgb(SURFACE)))
        .active(|button| button.bg(rgb(LIVELY)))
        .on_click(click)
        .child(drawn(picture, 16., white()))
}

/// DtTextButton.kt
fn labelled(picture: Picture, label: &'static str, act: Act) -> impl IntoElement {
    div()
        .id(label)
        .test_support()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.))
        .px(px(16.))
        .py(px(8.))
        .rounded(px(6.))
        .border(px(0.5))
        .border_color(rgb(LINE))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .hover(|button| button.bg(rgb(LIVELY)))
        .on_click(move |_, window, cx| act(window, cx))
        .child(drawn(picture, 16., white()))
        .child(words(label, 13., white()))
}

fn copy(id: impl Into<ElementId>, text: SharedString) -> Stateful<Div> {
    tool(
        id,
        Picture::Copy,
        24.,
        Box::new(move |_, _, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
        }),
    )
}

type Hover = Rc<dyn Fn(Option<(&'static str, Point<Pixels>)>, &mut App)>;
type Expand = Rc<dyn Fn(usize, &mut App)>;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Plain,
    /// Orange: there is something to it that was put away.
    Lit,
    /// Not there. It leaves the room that the big button takes over the bar.
    Under,
}

pub struct DevButton {
    pub picture: Picture,
    pub label: &'static str,
    pub act: Act,
    pub look: Look,
}

/// The buttons beside the window: DtSidecar.kt.
#[derive(IntoElement)]
pub struct DevBar {
    pub state: ReloadState,
    pub buttons: Vec<DevButton>,
    /// Something went wrong, which a window of its own tells of.
    pub errors: Option<Act>,
    /// How many changes came through.
    pub reloads: u32,
    /// Told what the pointer is over, with where the lower right corner of that is, and that it left.
    pub hovered: Hover,
}

impl DevBar {
    pub const WIDTH: f32 = 36.;
    const PAD: f32 = 4.;
    const GAP: f32 = 4.;
    const BUTTON: f32 = 24.;
    const COUNT: f32 = 20.;
    /// How much more than a button of its own the big one takes.
    const MORE: f32 = BigButton::HEIGHT - Self::BUTTON;

    fn height(buttons: usize, count: bool) -> f32 {
        let count = if count { Self::GAP + Self::COUNT } else { 0. };
        let all = buttons as f32 * (Self::BUTTON + Self::GAP) - Self::GAP;
        2. * Self::PAD + all + count
    }

    /// With all that can be on it.
    pub fn most(buttons: usize) -> f32 {
        Self::height(buttons + 1, true) + Self::MORE
    }

    /// Where a button begins, with none but plain ones over it.
    pub fn top(button: usize) -> f32 {
        Self::PAD + button as f32 * (Self::BUTTON + Self::GAP)
    }
}

impl RenderOnce for DevBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ground, changes) = self.state.tint(rgb(GROUND).into());
        if changes {
            window.request_animation_frame();
        }
        let building = match self.state {
            ReloadState::Building(run) => Some(run.as_secs_f32()),
            _ => None,
        };
        let line = match self.state {
            ReloadState::Done(run) if run.as_secs_f32() < 1. => GREEN,
            ReloadState::Failed(_) => RED,
            _ => LINE,
        };
        let counts = building.is_some() || self.reloads > 0;
        let mut buttons = self.buttons;
        let shown = buttons.len() + usize::from(self.errors.is_some());
        let under = buttons.iter().position(|button| button.look == Look::Under);
        // What stands from there on stands that much lower.
        let more = move |index: usize| match under {
            Some(under) if index >= under => Self::MORE,
            _ => 0.,
        };
        let height = transition(
            "dev-bar-height",
            Self::height(shown, counts) + more(shown),
            tween(200, |t| t * (2. - t)),
            window,
            cx,
        );
        let hovered = self.hovered;
        let hovers = move |label: &'static str, bottom: f32, wide: f32| {
            let hovered = hovered.clone();
            let corner = point(px((Self::WIDTH + wide) / 2.), px(bottom));
            move |over: &bool, _: &mut Window, cx: &mut App| {
                hovered(over.then_some((label, corner)), cx);
            }
        };
        let below = |index: usize| Self::height(index + 1, false) - Self::PAD + more(index);
        let mut items: Vec<AnyElement> = Vec::new();
        for (index, button) in buttons.drain(..).enumerate() {
            let act = button.act;
            let click = Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                act(window, cx);
            });
            let tool = match button.look {
                Look::Under => {
                    let room = div().h(px(BigButton::HEIGHT)).flex_shrink_0();
                    items.push(room.into_any_element());
                    continue;
                }
                Look::Lit => div()
                    .id(button.label)
                    .size(px(Self::BUTTON))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .bg(rgb(ORANGE))
                    .hover(|button| button.bg(rgb(YELLOW)))
                    .on_click(click)
                    .child(drawn(button.picture, 16., rgb(INK).into())),
                Look::Plain => tool(button.label, button.picture, Self::BUTTON, click),
            };
            items.push(
                tool.on_hover(hovers(button.label, below(index), Self::BUTTON))
                    .into_any_element(),
            );
        }
        if let Some(act) = self.errors {
            const LABEL: &str = "Show notifications";
            items.push(
                div()
                    .id(LABEL)
                    .test_support()
                    .size(px(Self::BUTTON))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|button| button.bg(rgb(SURFACE)))
                    .on_click(move |_, window, cx| act(window, cx))
                    .on_hover(hovers(LABEL, below(shown - 1), Self::BUTTON))
                    .child(error(18.))
                    .into_any_element(),
            );
        }
        if counts {
            let count = match building {
                Some(_) => Progress::circular("reloading", "Reloading")
                    .extent(14.)
                    .stroke(2.)
                    .color(rgb(ORANGE))
                    .into_any_element(),
                None => words(
                    self.reloads.to_string(),
                    if self.reloads < 10 { 12. } else { 10.8 },
                    white(),
                )
                .font_weight(FontWeight::BOLD)
                .into_any_element(),
            };
            items.push(
                div()
                    .id("reloads")
                    .test_support()
                    .size(px(Self::COUNT))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_hover(hovers(
                        "Number of successful reloads",
                        Self::height(shown, true) - Self::PAD + more(shown),
                        Self::COUNT,
                    ))
                    .child(count)
                    .into_any_element(),
            );
        }
        div()
            .id("dev-bar")
            .test_support()
            .relative()
            .w(px(Self::WIDTH))
            .h(px(height))
            .overflow_hidden()
            .rounded(px(8.))
            .bg(rgb(GROUND))
            .child(
                div()
                    .size_full()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(line))
                    .bg(ground.opacity(0.1))
                    .pt(px(Self::PAD - 1.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(Self::GAP))
                    .children(items),
            )
            .when_some(building, |bar, run| {
                bar.child(ring_of(8., 1., move |bounds, place| {
                    // Two colours, 200 apart, going down past the bar.
                    let far = f32::from(place.y - bounds.top()) / 200. - run * 2.;
                    let share = 1. - (far.rem_euclid(2.) - 1.).abs();
                    mixed(rgb(YELLOW).into(), rgb(ORANGE).into(), share)
                }))
            })
    }
}

/// What the big button is about.
pub enum Says {
    /// So many files of the server have changed since it was built.
    Changed(usize),
    Building,
    /// In a word.
    Failed(SharedString),
}

/// What becomes of the button that restarts, once the server is not of the code there is.
#[derive(IntoElement)]
pub struct BigButton {
    pub says: Says,
    pub act: Act,
    pub put_away: Act,
}

impl BigButton {
    pub const WIDTH: f32 = 224.;
    pub const HEIGHT: f32 = 44.;
    /// How far it stands out over the bar's outer edge.
    pub const OVER: f32 = 4.;
}

impl RenderOnce for BigButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let paper = white();
        let (ground, over, line, ink) = match self.says {
            Says::Changed(_) => (ORANGE, YELLOW, ORANGE, rgb(INK).into()),
            Says::Building => (GROUND, GROUND, ORANGE, paper),
            Says::Failed(_) => (GROUND, SURFACE, RED, paper),
        };
        let busy = matches!(self.says, Says::Building);
        let (mark, title, about): (AnyElement, SharedString, SharedString) = match self.says {
            Says::Changed(files) => (
                drawn(Picture::Restart, 20., ink).into_any_element(),
                "Restart server".into(),
                match files {
                    1 => "1 Kotlin file changed".into(),
                    files => format!("{files} Kotlin files changed").into(),
                },
            ),
            Says::Building => (
                Progress::circular("building-server", "Building server")
                    .extent(20.)
                    .stroke(2.5)
                    .color(rgb(ORANGE))
                    .into_any_element(),
                "Building server…".into(),
                "Music keeps playing".into(),
            ),
            Says::Failed(what) => (
                error(20.).into_any_element(),
                what,
                "Click to see the error".into(),
            ),
        };
        let (act, put_away) = (self.act, self.put_away);
        div()
            .id("server-button")
            .test_support()
            .w(px(Self::WIDTH))
            .h(px(Self::HEIGHT))
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(10.5))
            .pr(px(8.5))
            .rounded(px(10.))
            .border(px(1.5))
            .border_color(rgb(line))
            .bg(rgb(ground))
            .shadow(vec![BoxShadow {
                color: black().opacity(0.35),
                offset: point(px(0.), px(2.)),
                blur_radius: px(8.),
                spread_radius: px(0.),
                inset: false,
            }])
            .when(!busy, |button| {
                button
                    .cursor_pointer()
                    .hover(move |button| button.bg(rgb(over)).border_color(rgb(line)))
                    .on_click(move |_, window, cx| act(window, cx))
            })
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        words(title, 14., ink)
                            .font_weight(FontWeight::BOLD)
                            .line_height(px(18.))
                            .truncate(),
                    )
                    .child(
                        words(about, 11., ink.opacity(0.8))
                            .line_height(px(14.))
                            .truncate(),
                    ),
            )
            .when(!busy, |button| {
                button.child(
                    div()
                        .id("server-later")
                        .test_support()
                        .size(px(24.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .hover(move |cross| cross.bg(ink.opacity(0.15)))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            put_away(window, cx);
                        })
                        .child(drawn(Picture::Close, 12., ink)),
                )
            })
    }
}

/// What a button is for, in a window of its own: DtTooltip.kt.
#[derive(IntoElement)]
pub struct DevTip(pub &'static str);

impl RenderOnce for DevTip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().flex().child(
            words(self.0, 13., white())
                .p(px(8.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(LINE))
                .bg(rgb(GROUND))
                .whitespace_nowrap(),
        )
    }
}

/// Lines to scroll, both ways, and to select: DtConsole.kt.
fn console(id: &'static str, text: SharedString, scroll: &ScrollHandle, line: u32) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .relative()
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(line))
        .overflow_hidden()
        .child(
            div()
                .id(id)
                .test_support()
                .size_full()
                .overflow_scroll()
                .track_scroll(scroll)
                .child(
                    code_style(div(), 12.).p(px(8.)).whitespace_nowrap().child(
                        SelectableText::new((id, 0_usize), text)
                            .selection_color(hsla(0.6, 0.8, 0.6, 0.4)),
                    ),
                ),
        )
        .child(Scrollbar::vertical((id, 1_usize), scroll.clone()))
        .child(Scrollbar::horizontal((id, 2_usize), scroll.clone()))
}

/// What the window for it holds: DtLogWindow.kt.
#[derive(IntoElement)]
pub struct DevLog {
    pub text: SharedString,
    pub scroll: ScrollHandle,
}

impl RenderOnce for DevLog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(GROUND))
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(words("Console", 14., white()).font_weight(FontWeight::MEDIUM))
                    .child(copy("copy-log", self.text.clone())),
            )
            .child(console("dev-log", self.text, &self.scroll, 0x888888))
    }
}

/// Something that went wrong. The bar's window for them has a card for each: DtNotificationCard.kt.
#[derive(Clone)]
pub struct Trouble {
    pub title: &'static str,
    pub message: SharedString,
    pub details: SharedString,
}

impl Trouble {
    fn whole(&self) -> SharedString {
        format!("{}\n{}", self.message, self.details).into()
    }
}

#[derive(IntoElement)]
pub struct DevNotes {
    /// Each with how far its details are scrolled, once they are shown.
    pub notes: Vec<(Trouble, Option<ScrollHandle>)>,
    pub expand: Expand,
}

impl RenderOnce for DevNotes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let expand = self.expand;
        let card = move |(index, (note, shown)): (usize, (Trouble, Option<ScrollHandle>))| {
            let expand = expand.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(0x888888))
                .when(shown.is_some(), |card| card.flex_1().min_h_0())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(error(16.))
                        .child(
                            words(note.title, 14., white())
                                .flex_1()
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(copy(("copy-note", index), note.whole()))
                        .when(!note.details.is_empty(), |row| {
                            row.child(tool(
                                ("expand-note", index),
                                Picture::Expand,
                                24.,
                                Box::new(move |_, _, cx| expand(index, cx)),
                            ))
                        }),
                )
                .child(code(note.message, 12.))
                .children(shown.map(|scroll| {
                    let id = ["note-0", "note-1", "note-2"][index.min(2)];
                    console(id, note.details, &scroll, 0x888888)
                }))
        };
        div()
            .size_full()
            .bg(rgb(GROUND))
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(self.notes.into_iter().enumerate().map(card))
    }
}

/// Over the top of the window when a change does not come through: ErrorNotificationOverlayEffect.kt, but with all
/// that was said, to scroll.
#[derive(IntoElement)]
pub struct ReloadError {
    pub trouble: Trouble,
    /// The file it is about.
    pub file: Option<SharedString>,
    pub run: Duration,
    pub scroll: ScrollHandle,
    pub dismiss: Act,
}

impl RenderOnce for ReloadError {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let room = window.viewport_size();
        let share = (self.run.as_secs_f32() / CHANGE).min(1.);
        if share < 1. {
            window.request_animation_frame();
        }
        let whole = self.trouble.whole();
        let since = match self.run.as_secs() {
            0..10 => "just now".to_owned(),
            seconds @ 10..60 => format!("{seconds} seconds ago"),
            seconds => format!("{} min ago", seconds / 60),
        };
        let red = Hsla::from(rgb(RED));
        let dismiss = self.dismiss;
        let small = |text: SharedString| words(text, 10., white());
        floating(
            div()
                .w(room.width)
                .flex()
                .justify_center()
                .p(px(12.))
                .top(px((share - 1.) * 40.))
                .opacity(share)
                .child(
                    div()
                        .id("reload-error")
                        .test_support()
                        .occlude()
                        .max_w(px(860.))
                        .min_w(px(360.))
                        .max_h(room.height * 0.6)
                        .p(px(12.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .rounded(px(12.))
                        .border(px(0.75))
                        .border_color(red)
                        .bg(rgb(SURFACE))
                        .shadow(vec![BoxShadow {
                            color: red.opacity(0.5),
                            offset: point(px(0.), px(4.)),
                            blur_radius: px(16.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                        .cursor_pointer()
                        .on_click(move |_, window, cx| dismiss(window, cx))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(error(12.))
                                .child(
                                    words("Hot Reload Failed", 12., white())
                                        .flex_1()
                                        .font_weight(FontWeight::BOLD),
                                )
                                .children(self.file.map(|file| {
                                    tool(
                                        "copy-path",
                                        Picture::File,
                                        24.,
                                        Box::new(move |_, _, cx| {
                                            cx.stop_propagation();
                                            let file = file.to_string();
                                            cx.write_to_clipboard(ClipboardItem::new_string(file));
                                        }),
                                    )
                                }))
                                .child(copy("copy-error", whole)),
                        )
                        .child(code(self.trouble.message, 12.).text_color(white()))
                        .child(
                            div()
                                .id("reload-reason")
                                .min_h_0()
                                .overflow_scroll()
                                .track_scroll(&self.scroll)
                                .child(
                                    code(self.trouble.details, 11.)
                                        .text_color(white())
                                        .whitespace_nowrap(),
                                ),
                        )
                        .child(div().my(px(8.)).h(px(0.5)).flex_shrink_0().bg(white()))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .gap(px(8.))
                                .child(small(since.into()))
                                .child(small("Click to dismiss...".into())),
                        ),
                ),
            usize::MAX,
        )
    }
}

/// Over the window that came back after the one before it went down: DevToolingErrorOverlay.kt.
#[derive(IntoElement)]
pub struct Crash {
    pub trouble: Trouble,
    pub scroll: ScrollHandle,
    pub restart: Act,
    pub shut_down: Act,
    pub close: Act,
}

impl RenderOnce for Crash {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let room = window.viewport_size();
        let ground = mixed(rgb(GROUND).into(), rgb(RED).into(), 0.1);
        let whole = self.trouble.whole();
        floating(
            div()
                .id("crash")
                .test_support()
                .occlude()
                .w(room.width)
                .h(room.height)
                .bg(black().opacity(0.4))
                .px(px(8.))
                .pb(px(8.))
                .pt(room.height * 0.4)
                .child(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .p(px(20.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(rgb(RED))
                        .bg(ground)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    words(self.trouble.title, 16., white())
                                        .flex_1()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(labelled(Picture::Restart, "Restart", self.restart))
                                .child(labelled(Picture::Close, "Shutdown", self.shut_down))
                                .child(labelled(Picture::Close, "Close", self.close)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.))
                                .child(
                                    code(self.trouble.message, 12.)
                                        .underline()
                                        .truncate()
                                        .max_w(room.width * 0.7),
                                )
                                .child(copy("copy-crash", whole)),
                        )
                        .child(console(
                            "crash-trace",
                            self.trouble.details,
                            &self.scroll,
                            RED,
                        )),
                ),
            usize::MAX,
        )
    }
}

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

use super::{Click, button::Clickable, media_card::explicit_badge, text::Text};
use crate::{
    artwork::{Artwork, Lean, Picture, tilted_holder},
    effects,
    icons::{Icon, icon},
    t,
    theme::{Theme, color::SEED, metrics::ARTWORK_RADIUS, motion::tween, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, motion::transition},
    prelude::*,
    *,
};
use std::time::Duration;

const RADIUS: f32 = 20.;

/// Covers fanned out from the middle, each `spread` further out and `tilt` degrees further over than the last.
struct Fan {
    slots: usize,
    side: f32,
    spread: f32,
    tilt: f32,
    width: f32,
    height: f32,
}

const WIDE: Fan = Fan {
    slots: 3,
    side: 74.,
    spread: 40.,
    tilt: 11.,
    width: 150.,
    height: 110.,
};
const SMALL: Fan = Fan {
    slots: 2,
    side: 40.,
    spread: 20.,
    tilt: 9.,
    width: 62.,
    height: 46.,
};
const SESSION: Fan = Fan {
    slots: 3,
    side: 40.,
    spread: 13.,
    tilt: 7.,
    width: 76.,
    height: 52.,
};
const RING: f32 = 2.;

/// `side` across about `center`, its corners round and the whole of it leaning.
fn leaning(mut path: PathBuilder, center: Point<Pixels>, side: f32, lean: Lean) -> Option<Path> {
    let (sin, cos) = lean.degrees.to_radians().sin_cos();
    let (half, r) = (side / 2., lean.radius);
    let at = |x: f32, y: f32| center + point(px(x * cos - y * sin), px(x * sin + y * cos));
    path.move_to(at(r - half, -half));
    for (line, corner) in [
        ((half - r, -half), (half, r - half)),
        ((half, half - r), (half - r, half)),
        ((r - half, half), (-half, half - r)),
        ((-half, r - half), (r - half, -half)),
    ] {
        path.line_to(at(line.0, line.1));
        path.arc_to(
            point(px(r), px(r)),
            px(0.),
            false,
            true,
            at(corner.0, corner.1),
        );
    }
    path.close();
    path.build().ok()
}

/// LibraryTilingBox.kt's SleeveFan. No covers at all draws every slot as an empty dashed sleeve; not knowing yet
/// draws nothing, so a library that has some never looks empty.
#[derive(IntoElement)]
struct Sleeves {
    fan: Fan,
    covers: Option<Vec<SharedString>>,
    round: bool,
    ring: Hsla,
    artwork: Entity<Artwork>,
}

type Holder = ((bool, f32, Lean), std::sync::Arc<RenderImage>);

impl Sleeves {
    fn empty(side: f32, lean: Lean, theme: &Theme) -> impl IntoElement {
        let fill = theme.scheme.on_surface.opacity(0.02);
        let line = theme.scheme.on_surface_variant.opacity(0.35);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if let Some(path) = leaning(PathBuilder::fill(), bounds.center(), side, lean) {
                    window.paint_path(path, fill);
                }
                let dashed = PathBuilder::stroke(px(1.5)).dash_array(&[px(4.), px(3.5)]);
                if let Some(path) = leaning(dashed, bounds.center(), side, lean) {
                    window.paint_path(path, line);
                }
            },
        )
        .size_full()
    }

    /// The ring lies on the edge of the cover, so what is seen of the picture is that much smaller.
    fn cover(
        &self,
        index: usize,
        url: &SharedString,
        lean: Lean,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let (side, ring) = (self.fan.side, self.ring);
        let inner = Lean {
            radius: (lean.radius - RING).max(0.),
            ..lean
        };
        let picture = side - 2. * RING;
        let cover = self
            .artwork
            .update(cx, |art, cx| art.tilted(url, picture, inner, window, cx));
        let shown = transition(
            ("sleeve", url.clone()),
            if cover.is_some() { 1_f32 } else { 0. },
            tween(200, |t| t),
            window,
            cx,
        );
        let key = (Theme::current(cx).dark, window.scale_factor(), inner);
        let holder = (shown < 1.).then(|| {
            let make = move || -> Holder { (key, tilted_holder(key.0, picture, inner, key.1)) };
            let kept = window.use_keyed_state(("sleeve-holder", index), cx, |_, _| make());
            if kept.read(cx).0 != key {
                kept.update(cx, |kept, _| *kept = make());
            }
            kept.read(cx).1.clone()
        });
        let layer = |name: &'static str, image, opacity: f32| {
            div()
                .absolute()
                .inset(px(RING * lean.extent()))
                .opacity(opacity)
                .child(Picture::Image(image).paint((name, index), 0.))
        };
        div()
            .size_full()
            .relative()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let edge = leaning(PathBuilder::fill(), bounds.center(), side, lean);
                        if let Some(path) = edge {
                            window.paint_path(path, ring);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(holder.map(|holder| layer("holder", holder, 1.)))
            .children(cover.map(|cover| layer("cover", cover, shown)))
    }
}

impl RenderOnce for Sleeves {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fan = &self.fan;
        let frame = div()
            .relative()
            .w(px(fan.width))
            .h(px(fan.height))
            .flex_shrink_0();
        let Some(covers) = &self.covers else {
            return frame;
        };
        let count = if covers.is_empty() {
            fan.slots
        } else {
            covers.len().min(fan.slots)
        };
        let theme = Theme::current(cx);
        frame.children((0..count).map(|index| {
            let step = index as f32 - (count as f32 - 1.) / 2.;
            let lean = Lean {
                degrees: fan.tilt * step,
                radius: if self.round {
                    fan.side / 2.
                } else {
                    ARTWORK_RADIUS
                },
            };
            let extent = fan.side * lean.extent();
            let sleeve = if covers.is_empty() {
                Self::empty(fan.side, lean, &theme).into_any_element()
            } else {
                // Oldest first, so the newest lands on top.
                let url = &covers[count - 1 - index];
                self.cover(index, url, lean, window, cx).into_any_element()
            };
            div()
                .absolute()
                .left(px((fan.width - extent) / 2. + fan.spread * step))
                .top(px((fan.height - extent) / 2.))
                .size(px(extent))
                .child(sleeve)
        }))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum CollectionKind {
    Wide,
    Small,
    /// Small, its covers round.
    Artists,
}

/// One of the collections on top of the Your library tab. Until something is known of it, `covers` is None.
#[derive(IntoElement)]
pub struct CollectionCard {
    id: ElementId,
    kind: CollectionKind,
    title: SharedString,
    detail: Option<SharedString>,
    covers: Option<Vec<SharedString>>,
    artwork: Entity<Artwork>,
    click: Click,
}

impl CollectionCard {
    pub fn new(
        id: impl Into<ElementId>,
        kind: CollectionKind,
        title: impl Into<SharedString>,
        artwork: Entity<Artwork>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            title: title.into(),
            detail: None,
            covers: None,
            artwork,
            click: Box::new(click),
        }
    }
    /// What it holds, in words and with its newest covers, newest first.
    pub fn holding(mut self, detail: impl Into<SharedString>, covers: Vec<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self.covers = Some(covers);
        self
    }
}

/// What the library's cards lie on (TasteCard.kt libraryCardColor).
pub fn library_card_color(theme: &Theme) -> Hsla {
    if theme.dark {
        theme.scheme.surface_container_high
    } else {
        theme.scheme.surface_container_lowest
    }
}

impl RenderOnce for CollectionCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let fill = library_card_color(&theme);
        let wide = self.kind == CollectionKind::Wide;
        let title = Text::new(self.title.clone()).color(c.on_surface);
        let detail = self
            .detail
            .map(|detail| Text::new(detail).color(c.on_surface_variant));
        let sleeves = Sleeves {
            fan: if wide { WIDE } else { SMALL },
            covers: self.covers,
            round: self.kind == CollectionKind::Artists,
            ring: fill,
            artwork: self.artwork,
        };
        let face = div().relative().w_full().rounded(px(RADIUS)).bg(fill);
        let face =
            if wide {
                face.h(px(132.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        super::pad_inline(div(), 0., 14., rtl)
                            .flex_1()
                            .min_w_0()
                            .child(title.role(Role::TitleMedium).lines(1))
                            .children(detail.map(|detail| {
                                div().pt(px(2.)).child(detail.role(Role::BodyMedium))
                            })),
                    )
                    .child(sleeves)
            } else {
                face.h(px(118.))
                    .child(
                        div()
                            .absolute()
                            .top(px(12.))
                            .when(rtl, |d| d.left(px(10.)))
                            .when(!rtl, |d| d.right(px(10.)))
                            .child(sleeves),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .p(px(12.))
                            .child(title.role(Role::LabelSmall).lines(2))
                            .children(detail.map(|detail| detail.role(Role::BodySmall).lines(1))),
                    )
            };
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: c.on_surface,
            radius: RADIUS,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full()
    }
}

/// A listening session by some of its covers, when it was and how much was heard in it.
#[derive(IntoElement)]
pub struct SessionRow {
    pub id: ElementId,
    pub title: SharedString,
    pub detail: SharedString,
    pub covers: Vec<SharedString>,
    pub artwork: Entity<Artwork>,
    pub open: Click,
}

impl RenderOnce for SessionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let sleeves = Sleeves {
            fan: SESSION,
            covers: Some(self.covers),
            round: false,
            ring: theme.panel_bg(),
            artwork: self.artwork,
        };
        let face = div()
            .relative()
            .w_full()
            .px(px(24.))
            .py(px(8.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(sleeves)
            .child(
                super::pad_inline(div(), 12., 10., rtl)
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.title.clone())
                            .role(Role::TitleSmall)
                            .color(c.on_surface)
                            .lines(1),
                    )
                    .child(
                        Text::new(self.detail)
                            .role(Role::BodySmall)
                            .color(c.on_surface_variant)
                            .lines(1),
                    ),
            );
        Clickable {
            id: self.id,
            label: self.title,
            face,
            ink: c.on_surface,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.open),
        }
        .render(window, cx)
        .w_full()
    }
}

/// The first tile of the user's own playlists, `width` across.
#[derive(IntoElement)]
pub struct CreateTile {
    width: f32,
    click: Click,
}

impl CreateTile {
    pub fn new(width: f32, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self {
            width,
            click: Box::new(click),
        }
    }
}

impl RenderOnce for CreateTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let label = t!(create);
        let square =
            effects::clip_corners(div().relative().size(px((self.width - 20.).max(1.))), 10.)
                .flex()
                .items_center()
                .justify_center()
                .child(div().absolute().inset_0().child(effects::angled_tint(
                    rgb(SEED).into(),
                    white().opacity(0.8),
                    45.,
                )))
                .child(icon(Icon::Add, 84., white()));
        Clickable {
            id: "create-tile".into(),
            label: label.into(),
            face: div()
                .relative()
                .w(px(self.width))
                .p(px(10.))
                .child(square)
                .child(
                    div().w_full().pt(px(8.)).child(
                        Text::new(label)
                            .role(Role::TitleSmall)
                            .color(c.on_background)
                            .marquee("create-label", u32::MAX, Duration::from_millis(1200)),
                    ),
                ),
            ink: c.on_surface,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
    }
}

/// A song under a still of its canvas, 170 by 300.
#[derive(IntoElement)]
pub struct CanvasCard {
    id: ElementId,
    title: SharedString,
    artists: SharedString,
    explicit: bool,
    picture: Picture,
    click: Click,
}

impl CanvasCard {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        artists: impl Into<SharedString>,
        explicit: bool,
        picture: Picture,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            artists: artists.into(),
            explicit,
            picture,
            click: Box::new(click),
        }
    }
}

impl RenderOnce for CanvasCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let line = |text: SharedString, role, name: &'static str| {
            Text::new(text)
                .role(role)
                .marquee(name, u32::MAX, Duration::from_millis(1200))
        };
        let face = div()
            .relative()
            .w(px(170.))
            .h(px(300.))
            .child(self.picture.paint("canvas-picture", ARTWORK_RADIUS))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .px(px(12.))
                    .pb(px(8.))
                    .child(line(self.title.clone(), Role::LabelSmall, "title").color(white()))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .when(rtl, |d| d.flex_row_reverse())
                            .when(self.explicit, |d| d.child(explicit_badge(0., rtl)))
                            .child(div().flex_1().min_w_0().child(line(
                                self.artists,
                                Role::BodySmall,
                                "artists",
                            ))),
                    ),
            );
        div().flex_shrink_0().px(px(10.)).child(
            Clickable {
                id: self.id,
                label: self.title,
                face,
                ink: Theme::current(cx).scheme.on_surface,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(self.click),
            }
            .render(window, cx),
        )
    }
}

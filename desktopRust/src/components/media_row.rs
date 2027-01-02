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

use super::{
    Click,
    badge::Badge,
    follow_drag,
    icon_button::IconButton,
    media_card::{MenuAction, explicit_badge, item_button},
    progress::{AudioPlayingIndicator, Sound, SoundBars},
    take_click,
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::ControlInteraction,
    icons::{Icon, icon},
    theme::{
        Theme,
        color::{SEED, lerp},
        motion::{Motion, smoothstep, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection,
        motion::{spring, transition},
    },
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Song,
    Playlist,
    Artist,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Selection {
    #[default]
    None,
    Selecting,
    Selected,
}

#[derive(Default)]
struct Swipe {
    start: Option<Point<Pixels>>,
    amount: f32,
    /// How far it goes, and has to go to count.
    full: f32,
    dragged: bool,
    /// Swiped away: it goes out at the side while its list is told.
    leaves: bool,
}

impl Swipe {
    const REMOVE: f32 = 110.;

    fn full(window: &Window) -> f32 {
        360. / window.scale_factor() // FullWidthItems.kt:157,242: device pixels, not dp.
    }
    fn begin(&mut self, at: Point<Pixels>, full: f32) {
        *self = Self {
            start: Some(at),
            full,
            ..Self::default()
        };
    }
    /// `way` is 1, or -1 where rows start on the right.
    fn move_to(&mut self, at: Point<Pixels>, way: f32, add: bool, remove: bool) {
        if let Some(start) = self.start {
            let dx = f32::from(at.x - start.x);
            let dy = f32::from(at.y - start.y);
            if self.dragged || dx.abs() > 8. && dx.abs() > dy.abs() {
                self.amount = (dx * way).clamp(
                    if remove { -Self::REMOVE } else { 0. },
                    if add { self.full } else { 0. },
                );
                self.dragged = true;
            }
        }
    }
    fn cancel(&mut self) {
        self.start = None;
        if !self.leaves {
            self.amount = 0.;
        }
    }
    /// Direction if it went all the way.
    fn release(&mut self) -> Option<bool> {
        let amount = std::mem::take(&mut self.amount);
        (self.start.take().is_some() && (amount == self.full || amount == -Self::REMOVE))
            .then_some(amount > 0.)
    }
}

type SwipeAction = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct MediaRow {
    id: ElementId,
    kind: RowKind,
    title: SharedString,
    subtitle: SharedString,
    detail: Option<SharedString>,
    picture: Picture,
    position: Option<usize>,
    playing: bool,
    sounding: Option<Sound>,
    selection: Selection,
    drag: bool,
    handle: Option<SwipeAction>,
    queued: bool,
    downloaded: bool,
    explicit: bool,
    live: bool,
    pinned: bool,
    open: Option<Click>,
    toggle: Option<Click>,
    menu: Option<MenuAction>,
    hold: Option<MenuAction>,
    add: Option<SwipeAction>,
    remove: Option<SwipeAction>,
    trailing: Option<AnyElement>,
}

impl MediaRow {
    pub fn new(id: impl Into<ElementId>, kind: RowKind, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind,
            title: title.into(),
            subtitle: if kind == RowKind::Artist {
                crate::t!(artists).into()
            } else {
                SharedString::default()
            },
            detail: None,
            picture: Picture::None,
            position: None,
            playing: false,
            sounding: None,
            selection: Selection::None,
            drag: false,
            handle: None,
            queued: false,
            downloaded: false,
            explicit: false,
            live: false,
            pinned: false,
            open: None,
            toggle: None,
            menu: None,
            hold: None,
            add: None,
            remove: None,
            trailing: None,
        }
    }
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn artwork(mut self, picture: Picture) -> Self {
        self.picture = picture;
        self
    }
    pub fn position(mut self, index: usize) -> Self {
        self.position = Some(index);
        self
    }
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }
    pub fn selection(
        mut self,
        selection: Selection,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selection = selection;
        self.toggle = Some(Box::new(action));
        self
    }
    pub fn draggable(mut self, show_handle: bool) -> Self {
        self.drag = show_handle;
        self
    }
    pub fn drag_handle(mut self, lift: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.drag = true;
        self.handle = Some(Rc::new(lift));
        self
    }
    /// The song the player is on, marked beside its title: whether it sounds right now.
    pub fn sounding(mut self, sound: Sound) -> Self {
        self.sounding = Some(sound);
        self
    }
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }
    pub fn downloaded(mut self, downloaded: bool) -> Self {
        self.downloaded = downloaded;
        self
    }
    pub fn explicit(mut self, explicit: bool) -> Self {
        self.explicit = explicit;
        self
    }
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }
    pub fn on_open(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Box::new(click));
        self
    }
    pub fn on_menu(
        mut self,
        menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(menu));
        self
    }
    /// What a long press does.
    pub fn on_hold(
        mut self,
        hold: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.hold = Some(Rc::new(hold));
        self
    }
    pub fn on_swipe(mut self, add: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.add = Some(Rc::new(add));
        self
    }
    pub fn on_swipe_away(mut self, remove: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.remove = Some(Rc::new(remove));
        self
    }
    pub fn trailing(mut self, child: impl IntoElement) -> Self {
        self.trailing = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for MediaRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let way = if rtl { -1. } else { 1. };
        let ink = theme.item_title();
        let secondary = if theme.force_dark_text {
            Hsla::from(rgb(0xffffff)).opacity(0.77)
        } else {
            c.on_surface_variant
        };
        let seed: Hsla = rgb(SEED).into();
        let selecting = self.selection != Selection::None;
        let selected = self.selection == Selection::Selected;
        let slot = spring(
            (self.id.clone(), "selection-slot"),
            if selecting { 1_f32 } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let drag = spring(
            (self.id.clone(), "drag-slot"),
            if self.drag { 1_f32 } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let playing = transition(
            (self.id.clone(), "playing-picture"),
            if self.playing { 1_f32 } else { 0. },
            tween(300, smoothstep),
            window,
            cx,
        );
        let (adds, removes) = (self.add.is_some(), self.remove.is_some());
        let swipes = (adds || removes) && !selecting && !self.playing;
        let swipe = window.use_keyed_state((self.id.clone(), "swipe"), cx, |_, _| Swipe::default());
        if !swipes {
            swipe.update(cx, |swipe, _| swipe.cancel());
        }
        let amount = swipe.read(cx).amount;
        let recovering = spring(
            (self.id.clone(), "swipe-return"),
            amount,
            Motion::Default
                .spring()
                .with_travel(swipe.read(cx).start.is_none()),
            window,
            cx,
        );
        let offset = if swipe.read(cx).start.is_some() {
            amount
        } else {
            recovering
        };
        let queue = transition(
            (self.id.clone(), "swipe-icon"),
            f32::from(offset >= Swipe::full(window) / 2. || offset <= -Swipe::REMOVE / 2.),
            tween(300, smoothstep),
            window,
            cx,
        );
        let art_radius = if self.kind == RowKind::Artist {
            24.
        } else {
            4.
        };
        let label = self.title.clone();
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let hovered = interaction.hovered(cx);
        let marquee = |value, key, role, color| {
            Text::new(value)
                .role(role)
                .color(color)
                .marquee_timing(
                    (self.id.clone(), key),
                    u32::MAX,
                    30.,
                    Duration::from_millis(1200),
                )
                .hovered(hovered)
        };
        let normal = if let Some(index) = self.position {
            div()
                .size_full()
                .flex()
                .justify_center()
                .items_center()
                .child(
                    Text::new(index.saturating_add(1).to_string())
                        .role(Role::TitleMedium)
                        .color(ink),
                )
                .into_any_element()
        } else {
            self.picture
                .paint((self.id.clone(), "art"), art_radius)
                .row(self.kind != RowKind::Artist)
                .into_any_element()
        };
        let art = div()
            .relative()
            .size(px(48.))
            .flex_shrink_0()
            .children((playing < 1.).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .layer_opacity(1. - playing)
                    .child(normal)
            }))
            .children((playing > 0. || self.playing).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .layer_opacity(playing)
                    .child(AudioPlayingIndicator::new((self.id.clone(), "audio")))
            }));
        let option = self.menu.clone().filter(|_| !selecting);
        let menu_button = self.menu.filter(|_| slot < 1.).map(|menu| {
            let button =
                IconButton::new((self.id.clone(), "more"), Icon::MoreVert, crate::t!(more))
                    .color(ink);
            // On its way out it is no button any more: a click there picks the row.
            let button = if selecting {
                button
            } else {
                button.on_click(move |_, window, cx| {
                    take_click(cx);
                    menu(window.mouse_position(), window, cx);
                })
            };
            // It makes room as the ring on the other side comes in.
            div()
                .flex_shrink_0()
                .when(slot > 0., |place| {
                    place
                        .w(px(40. * (1. - slot)))
                        .overflow_hidden()
                        .layer_opacity(1. - slot)
                })
                .child(button)
        });
        let picked = transition(
            (self.id.clone(), "picked"),
            f32::from(selected),
            tween(150, smoothstep),
            window,
            cx,
        );
        let ring = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(20.))
            .flex_shrink_0()
            .rounded_full()
            .border(px(1.5))
            .border_color(lerp(ink.opacity(0.6), seed, picked))
            .when(picked > 0., |d| {
                d.bg(seed.opacity(picked)).child(icon(
                    Icon::Check,
                    14. * (0.6 + 0.4 * picked),
                    Hsla::from(rgb(0x000000)).opacity(picked),
                ))
            });
        let layer = interaction.layer(super::state_shape(0.), ink, window, cx);
        let tint = if theme.force_dark_text {
            white()
        } else {
            c.primary
        };
        let face = div()
            .relative()
            .w_full()
            .flex()
            .items_center()
            .px(px(15.))
            .py(px(if self.kind == RowKind::Song { 6. } else { 10. }))
            .when(rtl, |d| d.flex_row_reverse())
            .when(picked > 0., |d| d.bg(seed.opacity(0.18 * picked)))
            .child(div().w(px(8.)).flex_shrink_0())
            .children((slot > 0.).then(|| {
                div()
                    .w(px(32. * slot))
                    .flex()
                    .when(rtl, |d| d.justify_end())
                    .flex_shrink_0()
                    .overflow_hidden()
                    .layer_opacity(slot)
                    .child(ring)
            }))
            .child(art)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(rtl, |d| d.pr(px(12.)).pl(px(10.)))
                    .when(!rtl, |d| d.pl(px(12.)).pr(px(10.)))
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .when(rtl, |d| d.flex_row_reverse())
                            .when_some(self.sounding.clone(), |d, sounding| {
                                let id = (self.id.clone(), "sounding");
                                let mark = div()
                                    .w(px(SoundBars::WIDTH))
                                    .h(px(SoundBars::HEIGHT))
                                    .child(SoundBars::new(id, sounding, tint));
                                d.child(
                                    super::pad_inline(div(), 0., 6., rtl)
                                        .flex_shrink_0()
                                        .child(mark),
                                )
                            })
                            .child(div().min_w_0().child(marquee(
                                self.title,
                                "title",
                                Role::TitleSmall,
                                if self.sounding.is_some() { tint } else { ink },
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .when(rtl, |d| d.flex_row_reverse())
                            .when(self.downloaded, |d| {
                                d.child(
                                    div()
                                        .w(px(20.))
                                        .px(px(2.))
                                        .flex_shrink_0()
                                        .flex()
                                        .when(rtl, |d| d.justify_end())
                                        .child(icon(Icon::DownloadForOffline, 12., ink)),
                                )
                            })
                            .when(self.explicit, |d| {
                                d.child(
                                    div()
                                        .w(px(25.))
                                        .flex_shrink_0()
                                        .flex()
                                        .when(rtl, |d| d.justify_end())
                                        .child(explicit_badge(1., rtl)),
                                )
                            })
                            .when(self.live, |d| {
                                d.child(
                                    div()
                                        .when(rtl, |d| d.ml(px(6.)))
                                        .when(!rtl, |d| d.mr(px(6.)))
                                        .flex_shrink_0()
                                        .child(Badge::Live),
                                )
                            })
                            .when(self.pinned, |d| {
                                d.child(
                                    div()
                                        .when(rtl, |d| d.ml(px(4.)))
                                        .when(!rtl, |d| d.mr(px(4.)))
                                        .flex_shrink_0()
                                        .child(
                                            icon(Icon::PushPin, 16., c.primary)
                                                .with_transformation(Transformation::rotate(
                                                    Radians(30_f32.to_radians()),
                                                )),
                                        ),
                                )
                            })
                            .when(self.queued, |d| {
                                d.child(
                                    super::pad_inline(div(), 0., 5., rtl)
                                        .flex_shrink_0()
                                        .child(icon(Icon::QueueMusic, 14., tint)),
                                )
                            })
                            .child(div().min_w_0().child(marquee(
                                self.subtitle,
                                "subtitle",
                                Role::BodySmall,
                                secondary,
                            ))),
                    )
                    .children(
                        self.detail
                            .map(|value| marquee(value, "detail", Role::BodySmall, secondary)),
                    ),
            )
            .children(self.trailing)
            .children(menu_button)
            .children((drag > 0.).then(|| {
                super::pad_inline(div(), 8., 0., rtl)
                    .w(px(40. * drag))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .layer_opacity(drag)
                    .child(icon(Icon::DragHandle, 24., ink))
                    .when_some(self.handle, |d, lift| {
                        d.cursor(CursorStyle::OpenHand).on_mouse_down(
                            MouseButton::Left,
                            move |_, window, cx| {
                                cx.stop_propagation();
                                lift(window, cx);
                            },
                        )
                    })
            }))
            .child(layer);
        let open = if selecting { self.toggle } else { self.open };
        let mut control = item_button(
            self.id,
            label,
            face,
            open,
            option,
            self.hold,
            &interaction,
            window,
            cx,
        )
        .w_full()
        .relative()
        .left(px(offset * way));
        let (add, remove) = (self.add, self.remove);
        if swipes {
            let down = swipe.clone();
            control = control.on_mouse_down(MouseButton::Left, move |e, w, cx| {
                let full = Swipe::full(w);
                down.update(cx, |state, cx| {
                    state.begin(e.position, full);
                    cx.notify();
                })
            });
        }
        let follow = (swipes || swipe.read(cx).dragged).then(|| {
            let moving = swipe.clone();
            follow_drag(
                move |at, _, cx| {
                    moving.update(cx, |state, cx| {
                        let before = state.amount;
                        match at {
                            Some(at) => state.move_to(at, way, adds, removes),
                            None => state.cancel(),
                        }
                        if state.amount != before {
                            cx.notify();
                        }
                    })
                },
                move |window, cx| {
                    if std::mem::take(&mut swipe.as_mut(cx).dragged) {
                        take_click(cx);
                    }
                    let direction = swipe.update(cx, |state, cx| {
                        cx.notify();
                        state.release()
                    });
                    if direction == Some(false) {
                        let away = f32::from(window.viewport_size().width);
                        let row = swipe.downgrade();
                        swipe.update(cx, |state, _| {
                            state.leaves = true;
                            state.amount = -away;
                        });
                        // Where the list keeps it after all, it comes back.
                        let timer = cx.background_executor().timer(Duration::from_secs(2));
                        cx.spawn(async move |cx| {
                            timer.await;
                            let _ = row.update(cx, |state, cx| {
                                state.leaves = false;
                                state.amount = 0.;
                                cx.notify();
                            });
                        })
                        .detach();
                    }
                    if let Some(action) = direction.and_then(|additive| {
                        if additive {
                            add.as_ref()
                        } else {
                            remove.as_ref()
                        }
                    }) {
                        action(window, cx);
                    }
                },
            )
        });
        div()
            .w_full()
            .relative()
            .overflow_hidden()
            .children((offset != 0. && (queue > 0. || offset < 0.)).then(|| {
                let remove = offset < 0.;
                let symbol = if remove {
                    Icon::Delete
                } else {
                    Icon::QueueMusic
                };
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .flex()
                    .when(!remove, |d| d.left_0().right_0())
                    .when(remove, |d| {
                        d.bg(c.error)
                            .w(px(offset.abs()))
                            .when(rtl, |d| d.left_0())
                            .when(!rtl, |d| d.right_0())
                    })
                    .when(rtl != remove, |d| d.justify_end())
                    .child(
                        div()
                            .h_full()
                            .aspect_ratio(1.)
                            .when(rtl != remove, |d| d.pr(px(15.)))
                            .when(rtl == remove, |d| d.pl(px(15.)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(queue)
                            .child(icon(symbol, 24., if remove { c.on_error } else { ink })),
                    )
            }))
            .child(control)
            .children(follow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn queue_swipe_requires_the_full_drag_and_resets() {
        let mut swipe = Swipe::default();
        for (length, direction) in [
            (359., None),
            (360., Some(true)),
            (720., Some(true)),
            (-360., None),
        ] {
            swipe.begin(point(px(20.), px(10.)), 360.);
            swipe.move_to(point(px(20. + length), px(11.)), 1., true, false);
            assert_eq!(swipe.release(), direction);
            assert_eq!(swipe.amount, 0.);
            assert_eq!(swipe.release(), None);
        }
        for (length, direction) in [(-109., None), (-110., Some(false)), (360., None)] {
            swipe.begin(point(px(20.), px(10.)), 360.);
            swipe.move_to(point(px(20. + length), px(11.)), 1., false, true);
            assert_eq!(swipe.release(), direction);
        }
    }
}

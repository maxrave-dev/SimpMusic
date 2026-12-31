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
    Click, badge::Badge, button::Clickable, click_taken, open_layers, take_click, text::Text,
};
use crate::{
    artwork::Picture,
    effects::{self, ControlInteraction},
    icons::{Icon, icon},
    theme::{
        Theme,
        color::BADGE_LIGHT,
        metrics::shadows,
        motion::{Motion, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        Button as Behavior, LayoutDirection,
        motion::{Easing, spring, transition},
    },
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

/// Told whether the keyboard's focus is on a card.
pub(super) type OnFocus = Box<dyn Fn(bool, &mut Window, &mut App)>;
pub(super) type MenuAction = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

#[derive(Default)]
struct Press {
    origin: Option<Point<Pixels>>,
    generation: u64,
    /// Held long enough to open the menu, so letting go is no click.
    held: bool,
}

/// `id` names the item and not its place, or a press goes on to whatever takes that place. A right click opens
/// `menu`; `hold` is what a long press does.
#[allow(clippy::too_many_arguments)]
pub(super) fn item_button(
    id: ElementId,
    label: SharedString,
    content: Div,
    action: Option<Click>,
    menu: Option<MenuAction>,
    hold: Option<MenuAction>,
    interaction: &ControlInteraction,
    window: &mut Window,
    cx: &mut App,
) -> Behavior {
    let press = window.use_keyed_state((id.clone(), "item-press"), cx, |_, _| Press::default());
    let mut control = Behavior::new(id)
        .accessibility_label(label)
        .track_focus(&interaction.focus(cx))
        // A press leaves the keyboard's focus nowhere, or the next Space would play this again, or what had it before.
        // In a sheet it stays, for Escape.
        .capture_any_mouse_down(|_, window, cx| {
            window.prevent_default();
            if open_layers(window, cx) == 0 {
                window.blur(cx);
            }
        });
    if let Some(action) = action {
        let press = press.clone();
        control = control.on_click(move |event, window, cx| {
            let held = press.read(cx).held && !matches!(event, ClickEvent::Keyboard(_));
            if !held && !click_taken(cx) {
                take_click(cx);
                action(event, window, cx);
            }
        });
    }
    if let Some(menu) = menu {
        control = control.on_mouse_down(MouseButton::Right, move |event, window, cx| {
            menu(event.position, window, cx);
            cx.stop_propagation();
        });
    }
    if let Some(hold) = hold {
        let down = press.clone();
        let movement = press.clone();
        let outside = press.clone();
        control = control
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let point = event.position;
                let generation = down.update(cx, |state, _| {
                    state.origin = Some(point);
                    state.held = false;
                    state.generation = state.generation.wrapping_add(1);
                    state.generation
                });
                let pending = down.downgrade();
                let hold = hold.clone();
                let executor = cx.background_executor().clone();
                window
                    .spawn(cx, async move |cx: &mut AsyncWindowContext| {
                        executor.timer(Duration::from_millis(500)).await;
                        let _ = cx.update(|window, cx| {
                            let Some(press) = pending.upgrade() else {
                                return;
                            };
                            let activate = press.update(cx, |state, _| {
                                let active =
                                    state.generation == generation && state.origin.take().is_some();
                                if active {
                                    state.held = true;
                                }
                                active
                            });
                            if activate {
                                hold(point, window, cx);
                            }
                        });
                    })
                    .detach();
            })
            .on_mouse_move(move |event, _, cx| {
                movement.update(cx, |state, _| {
                    if let Some(start) = state.origin {
                        let delta = event.position - start;
                        if f32::from(delta.x).hypot(f32::from(delta.y)) > 8. {
                            state.origin = None;
                        }
                    }
                })
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                outside.update(cx, |state, _| {
                    state.origin = None;
                })
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                press.update(cx, |state, _| {
                    state.origin = None;
                })
            });
    }
    interaction.bind(control).child(content)
}

/// Holds the focus of a card and of the play button on it, so tabbing from one to the other keeps the button.
pub(crate) fn card_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state((id.clone(), "card-focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

pub(super) fn card_motion(id: &ElementId, active: bool, window: &mut Window, cx: &mut App) -> f32 {
    let ease = Easing::cubic_bezier(0.4, 0., 0.2, 1.).expect("Compose tween easing");
    transition(
        (id.clone(), "card-motion"),
        if active { 1_f32 } else { 0. },
        tween(200, move |t| ease.sample(t)),
        window,
        cx,
    )
}

/// How wide the play button of a card is.
pub(super) const HOVER_PLAY: f32 = 44.;

#[allow(clippy::too_many_arguments)]
pub(super) fn hover_play(
    id: ElementId,
    side: f32,
    progress: f32,
    active: bool,
    action: Option<Click>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> Option<Div> {
    let action = action?;
    if progress <= 0. {
        return None;
    }
    let c = &theme.scheme;
    let face = div()
        .size(px(side))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(c.primary)
        .child(icon(Icon::PlayArrow, side * 24. / HOVER_PLAY, c.on_primary));
    let button = if active {
        Clickable {
            id,
            label: crate::t!(playback).into(),
            face,
            ink: c.on_primary,
            radius: side / 2.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |event, window, cx| {
                take_click(cx);
                action(event, window, cx);
            })),
        }
        .render(window, cx)
        .into_any_element()
    } else {
        face.into_any_element()
    };
    Some(
        div()
            .absolute()
            .when(LayoutDirection::global(cx).is_rtl(), |d| d.left(px(8.)))
            .when(!LayoutDirection::global(cx).is_rtl(), |d| d.right(px(8.)))
            .bottom(px(8. * progress))
            // Of what fades: a shadow from within it would be cut off square at its edges.
            .rounded_full()
            .shadow(shadows(6.))
            .layer_opacity(progress.clamp(0., 1.))
            .child(button),
    )
}

#[derive(Clone, Default)]
pub enum CardKind {
    #[default]
    Song,
    Collection,
    TitledCollection,
    Video,
    Artist,
}

impl CardKind {
    fn width(&self) -> f32 {
        if matches!(self, Self::Video) {
            284.5
        } else {
            160.
        }
    }

    pub fn slot_width(&self) -> f32 {
        self.width() + 20.
    }
}

#[derive(IntoElement)]
pub struct MediaCard {
    id: ElementId,
    kind: CardKind,
    width: f32,
    filled: bool,
    title: SharedString,
    subtitle: SharedString,
    picture: Picture,
    explicit: bool,
    live: bool,
    open: Option<Click>,
    play: Option<Click>,
    menu: Option<MenuAction>,
    on_focus: Option<OnFocus>,
}

impl MediaCard {
    pub fn new(id: impl Into<ElementId>, kind: CardKind, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            width: kind.slot_width(),
            filled: false,
            kind,
            title: title.into(),
            subtitle: SharedString::default(),
            picture: Picture::None,
            explicit: false,
            live: false,
            open: None,
            play: None,
            menu: None,
            on_focus: None,
        }
    }
    /// Takes `width` where there is less room than the card asks for.
    pub fn at_most(mut self, width: f32) -> Self {
        self.width = self.width.min(width);
        self
    }
    /// Fills a grid's cell, its cover as wide as the cell lets it.
    pub fn fill(mut self, width: f32) -> Self {
        self.width = width;
        self.filled = true;
        self
    }
    pub fn subtitle(mut self, text: impl Into<SharedString>) -> Self {
        self.subtitle = text.into();
        self
    }
    /// The side of a square cover that is not the usual 160.
    pub fn cover(mut self, side: f32) -> Self {
        self.width = side + 20.;
        self
    }
    pub fn metadata(self, first: &str, second: &str) -> Self {
        self.subtitle(join_metadata(first, second))
    }
    pub fn artwork(mut self, picture: Picture) -> Self {
        self.picture = picture;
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
    pub fn on_open(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Some(Box::new(action));
        self
    }
    pub fn on_play(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.play = Some(Box::new(action));
        self
    }
    pub fn on_menu(
        mut self,
        action: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(action));
        self
    }
    /// Hears, each time it is drawn, whether the keyboard's focus is on it.
    pub(crate) fn on_focus(mut self, hear: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_focus = Some(Box::new(hear));
        self
    }
}

fn join_metadata(first: &str, second: &str) -> SharedString {
    match (first.trim().is_empty(), second.trim().is_empty()) {
        (true, _) => second.to_owned().into(),
        (_, true) => first.to_owned().into(),
        _ => format!("{first} • {second}").into(),
    }
}

impl RenderOnce for MediaCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let artist = matches!(self.kind, CardKind::Artist);
        let video = matches!(self.kind, CardKind::Video);
        let song = matches!(self.kind, CardKind::Song);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let width = self.width;
        let across = (width - 20.).max(1.);
        let cover = if video { across * 9. / 16. } else { across };
        let radius = if artist { across / 2. } else { 4. };
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let play = (!artist).then_some(self.play).flatten();
        // A card that plays nothing stays as it is under the pointer (rememberCardHover's `enabled`).
        let focus = card_focus(&self.id, window, cx);
        let focused = focus.contains_focused(window, cx);
        if let Some(hear) = &self.on_focus {
            hear(focused, window, cx);
        }
        let active = play.is_some()
            && (interaction.hovered(cx) || focused && window.last_input_was_keyboard());
        let progress = card_motion(&self.id, active, window, cx);
        let tint = spring(
            (self.id.clone(), "card-tint"),
            if active { 0.07_f32 } else { 0. },
            Motion::Default.spring(),
            window,
            cx,
        );
        let mut picture = self.picture.paint((self.id.clone(), "art"), radius);
        if matches!(self.kind, CardKind::TitledCollection) {
            picture = picture.playlist_placeholder(self.title.clone());
        }
        let title = Text::new(self.title.clone())
            .role(Role::TitleSmall)
            .lines(2)
            .color(theme.item_title())
            .when(artist, |t| t.align(TextAlign::Center));
        let subtitle = Text::new(self.subtitle)
            .role(Role::BodySmall)
            .marquee_timing(
                (self.id.clone(), "subtitle"),
                3,
                25.,
                Duration::from_millis(2000),
            )
            .hovered(interaction.hovered(cx))
            .when(artist, |t| t.align(TextAlign::Center));
        let layer = interaction.layer(super::state_shape(8.), theme.scheme.on_surface, window, cx);
        let face = div()
            .w(px(width))
            // One that fills its place in a row has a picture of any height, and a floor would leave a gap under it.
            .when(!self.filled, |d| d.min_h(px(cover + 86.)))
            .relative()
            .rounded(px(8.))
            .bg(theme.scheme.on_surface.opacity(tint))
            .p(px(10.))
            .pb(px(6.))
            .child(
                div()
                    .w_full()
                    .h(px(cover))
                    .relative()
                    .child(effects::hover_zoom(picture, radius, progress)),
            )
            .child(div().mt(px(8.)).w_full().child(title))
            .child(if artist {
                div().flex().justify_center().child(subtitle)
            } else {
                div()
                    .flex()
                    .w_full()
                    .items_center()
                    .min_w_0()
                    .py(px(if song {
                        3.
                    } else if video {
                        2.
                    } else {
                        0.
                    }))
                    .when(rtl, |d| d.flex_row_reverse())
                    .when(song && self.explicit, |d| d.child(explicit_badge(0., rtl)))
                    .when(video && self.live, |d| {
                        d.child(
                            div()
                                .when(rtl, |d| d.ml(px(6.)))
                                .when(!rtl, |d| d.mr(px(6.)))
                                .flex_shrink_0()
                                .child(Badge::Live),
                        )
                    })
                    .child(div().min_w_0().child(subtitle))
            })
            .child(layer);
        let control = item_button(
            self.id.clone(),
            self.title,
            face,
            self.open,
            self.menu.clone(),
            self.menu,
            &interaction,
            window,
            cx,
        );
        let play_button = hover_play(
            (self.id.clone(), "play").into(),
            HOVER_PLAY,
            progress,
            active,
            play,
            &theme,
            window,
            cx,
        );
        div()
            .track_focus(&focus)
            .relative()
            .w(px(width))
            .flex_shrink_0()
            .child(control)
            .children(play_button.map(|play| {
                div()
                    .absolute()
                    .left(px(10.))
                    .top(px(10.))
                    .w(px(across))
                    .h(px(cover))
                    .child(play)
            }))
    }
}

/// The badge in its 20dp box: 16 wide beside its gap, or 18 with `inset` all round.
pub(super) fn explicit_badge(inset: f32, rtl: bool) -> Div {
    let side = if inset > 0. { 20. - 2. * inset } else { 16. };
    div()
        .size(px(20.))
        .flex()
        .items_center()
        .px(px(inset))
        .when(rtl, |d| d.justify_end())
        .flex_shrink_0()
        .child(icon(Icon::Explicit, side, rgb(BADGE_LIGHT)))
}

#[derive(IntoElement)]
pub struct MoodTile {
    id: ElementId,
    title: SharedString,
    stripe: Hsla,
    filled: bool,
    height: f32,
    action: Click,
}
impl MoodTile {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        stripe: Hsla,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            stripe,
            filled: false,
            height: 50.,
            action: Box::new(action),
        }
    }
    /// As wide as the cell it stands in.
    pub fn fill(mut self) -> Self {
        self.filled = true;
        self
    }
    /// What a grid's rows make of it, its own 8 all round among that.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}
impl RenderOnce for MoodTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let face = effects::clip_corners(
            div()
                .w_full()
                .h(px(self.height - 16.))
                .relative()
                .flex()
                .items_center()
                .bg(c.surface_container_low),
            5.,
        )
        .when(LayoutDirection::global(cx).is_rtl(), |d| {
            d.flex_row_reverse()
        })
        .child(div().w(px(10.)).h_full().flex_shrink_0().bg(self.stripe))
        .child(
            div().flex_1().min_w_0().child(
                Text::new(self.title.clone())
                    .role(Role::TitleSmall)
                    .color(c.on_surface)
                    .align(TextAlign::Center),
            ),
        );
        let width: Length = if self.filled {
            relative(1.).into()
        } else {
            px(160.).into()
        };
        div().w(width).h(px(self.height)).p(px(8.)).child(
            div().rounded(px(5.)).shadow(shadows(6.)).child(
                Clickable {
                    id: self.id,
                    label: self.title,
                    face,
                    ink: c.on_surface,
                    radius: 5.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(self.action),
                }
                .render(window, cx)
                .w_full(),
            ),
        )
    }
}

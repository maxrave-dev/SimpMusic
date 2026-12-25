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

//! What the window of the mini player is made of (ui/mini_player/MiniPlayerRoot.kt and MiniPlayerLayout.kt). It is dark
//! whatever the app's theme is, and nothing in it turns round for a language that reads from the right.

use super::{
    Act, On, icon_button::IconButton, lyrics::SungLine, over_picture, slider::Slider, text::Text,
};
use crate::{
    artwork::Picture,
    icons::Icon,
    t,
    theme::{
        Theme,
        color::{FAVORITE_COLOR, NEUTRAL_GRAY},
        metrics::ARTWORK_RADIUS,
        motion::{Motion, compose_tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{cell::Cell, rc::Rc, time::Duration};

const GROUND: u32 = 0x1c1c1e;
const RADIUS: f32 = 12.;
const SEEK: f32 = 24.;
const BESIDE_SEEK: f32 = 12.;
/// How far a press goes before it moves the window.
const SLOP: f64 = 4.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiniLayout {
    /// The transport alone.
    Compact,
    Medium,
    Expanded,
    /// For a window about as high as it is wide, or higher.
    Square,
}

impl MiniLayout {
    pub fn for_size(width: f32, height: f32) -> Self {
        if width / height <= 1.3 && height >= 200. {
            Self::Square
        } else if width < 260. {
            Self::Compact
        } else if width < 360. {
            Self::Medium
        } else {
            Self::Expanded
        }
    }
}

/// The window itself: its ground, the button that closes it and the place it is dragged by, over `content`.
#[derive(IntoElement)]
pub struct MiniFrame {
    pub content: AnyElement,
    pub close: Act,
}

impl RenderOnce for MiniFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = window.use_keyed_state("mini-held", cx, |_, _| Rc::new(Cell::new(None)));
        let held: Rc<Cell<Option<Point<Pixels>>>> = held.read(cx).clone();
        let (down, moved, close) = (held.clone(), held, self.close);
        // In the middle of the top edge, clear of the corners the window is resized by. In a low window it reaches over
        // the buttons, so it lies under them and waits for more than a press.
        let drag = div()
            .id("mini-drag")
            .test_support()
            .absolute()
            .top_0()
            .left(relative(0.25))
            .w(relative(0.5))
            .h(px(28.))
            .cursor(CursorStyle::OpenHand)
            .on_mouse_down(MouseButton::Left, move |event, _, _| {
                down.set(Some(event.position));
            })
            .on_mouse_move(move |event, window, _| {
                let Some(from) = moved.get() else { return };
                if event.pressed_button != Some(MouseButton::Left) {
                    moved.set(None);
                } else if (event.position - from).magnitude() > SLOP {
                    moved.set(None);
                    window.start_window_move();
                }
            });
        div()
            .id("mini-player-window")
            .test_support()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(RADIUS))
            .bg(rgb(GROUND))
            .child(drag)
            .child(div().absolute().inset_0().child(self.content))
            .when(cfg!(target_os = "linux"), |frame| {
                // In a lower window the buttons reach up to its top.
                frame.children(edges("mini-edge", window.viewport_size().height >= px(72.)))
            })
            .child(
                // In a low window it covers part of the speaker, whose presses it must not pass on.
                over_picture(
                    IconButton::new("mini-close", Icon::Close, "Close")
                        .dense()
                        .size(24.)
                        .icon_size(16.)
                        .color(white().opacity(0.7))
                        .on_click(move |_, window, cx| close(window, cx)),
                )
                .absolute()
                .top(px(4.))
                .right(px(4.)),
            )
    }
}

/// What a window is resized by, where the system puts nothing around it for that.
pub fn edges(id: &'static str, at_top: bool) -> impl Iterator<Item = Stateful<Div>> {
    const THICK: f32 = 6.;
    use {CursorStyle as C, ResizeEdge as E};
    // The corners last, over the sides.
    [
        (E::Top, C::ResizeUpDown),
        (E::Bottom, C::ResizeUpDown),
        (E::Left, C::ResizeLeftRight),
        (E::Right, C::ResizeLeftRight),
        (E::TopLeft, C::ResizeUpLeftDownRight),
        (E::BottomRight, C::ResizeUpLeftDownRight),
        (E::TopRight, C::ResizeUpRightDownLeft),
        (E::BottomLeft, C::ResizeUpRightDownLeft),
    ]
    .into_iter()
    .enumerate()
    .filter(move |(_, (edge, _))| at_top || *edge != E::Top)
    .map(move |(index, (edge, cursor))| {
        let edge_of = |sides: [ResizeEdge; 3]| sides.contains(&edge);
        let top = edge_of([E::Top, E::TopLeft, E::TopRight]);
        let bottom = edge_of([E::Bottom, E::BottomLeft, E::BottomRight]);
        let left = edge_of([E::Left, E::TopLeft, E::BottomLeft]);
        let right = edge_of([E::Right, E::TopRight, E::BottomRight]);
        let thick = px(THICK);
        div()
            .id((id, index))
            .absolute()
            .cursor(cursor)
            .when(!bottom, |d| d.top_0())
            .when(!top, |d| d.bottom_0())
            .when(!right, |d| d.left_0())
            .when(!left, |d| d.right_0())
            .when(top || bottom, |d| d.h(thick))
            .when(left || right, |d| d.w(thick))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.start_window_resize(edge);
                cx.stop_propagation();
            })
    })
}

/// While no song is in the player.
#[derive(IntoElement)]
pub struct NothingPlays;

impl RenderOnce for NothingPlays {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("mini-empty")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .child(
                Text::new("No track playing")
                    .role(Role::BodyMedium)
                    .color(white().opacity(0.6)),
            )
            .child(
                Text::new("Play something to see controls")
                    .role(Role::BodySmall)
                    .color(white().opacity(0.4)),
            )
    }
}

/// The line being sung, as each layout sets it.
#[derive(IntoElement)]
pub struct MiniLyric {
    pub layout: MiniLayout,
    /// Changes with the line, which then scrolls from its start again.
    pub index: usize,
    pub line: SharedString,
    /// The words of a line that has a time for each, and the moment it is at.
    pub sung: Option<(Rc<[super::lyrics::SungWord]>, i64, i64)>,
}

impl RenderOnce for MiniLyric {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let expanded = self.layout == MiniLayout::Expanded;
        let square = self.layout == MiniLayout::Square;
        let line = div()
            .id("mini-lyric")
            .test_support()
            .w_full()
            .px(px(if expanded { 12. } else { 8. }));
        if let Some((words, since, now)) = self.sung {
            let room = if expanded { 4. } else { 12. };
            return line.child(SungLine {
                words,
                since,
                now,
                size: 11.,
                room,
            });
        }
        line.flex()
            .justify_center()
            .when(expanded, |line| line.pb(px(4.)))
            .when(square, |line| line.pb(px(8.)))
            .child(
                Text::new(self.line)
                    .role(Role::BodySmall)
                    .size(if square { 12. } else { 11. })
                    .color(white().opacity(0.9))
                    .lines(1)
                    .marquee(("mini-lyric", self.index), u32::MAX, Duration::ZERO),
            )
    }
}

/// The song in one of the four layouts. Whatever does not fit the height of the window is pressed flat, as the app does.
#[derive(IntoElement)]
pub struct MiniPlayer {
    pub layout: MiniLayout,
    pub width: f32,
    pub height: f32,
    pub picture: Picture,
    pub title: SharedString,
    pub artists: SharedString,
    pub playing: bool,
    pub liked: bool,
    pub audible: bool,
    pub has_previous: bool,
    pub has_next: bool,
    /// How far the song is, once its length is known.
    pub progress: Option<f32>,
    pub lyric: Option<AnyElement>,
    /// How high the lyric came out last, for what stands over it.
    pub lyric_height: Rc<Cell<f32>>,
    /// Gets the name of the player's command, or "mute".
    pub act: On<&'static str>,
    pub on_seek: On<f32>,
}

impl MiniPlayer {
    /// A button in its `size`, or in as much of it as `room` leaves.
    fn button(
        &self,
        command: &'static str,
        (symbol, label): (Icon, &'static str),
        (size, glyph): (f32, f32),
        ink: Hsla,
        room: f32,
    ) -> Div {
        let act = self.act.clone();
        let high = size.min(room);
        let button = IconButton::new((ElementId::from("mini"), command), symbol, label)
            .dense()
            .size(high)
            .width(size)
            .icon_size(glyph.min(room))
            .color(ink)
            .on_click(move |_, window, cx| act(command, window, cx));
        div()
            .w(px(size))
            .h(px(high))
            .flex_shrink_0()
            .when(high > 0., |place| place.child(button))
    }

    fn transport(&self, small: f32, large: f32, room: f32) -> [Div; 3] {
        let ink = |on: bool| {
            if on {
                white()
            } else {
                rgb(NEUTRAL_GRAY).into()
            }
        };
        let play = if self.playing {
            Icon::Pause
        } else {
            Icon::PlayArrow
        };
        [
            self.button(
                "previous",
                (Icon::SkipPrevious, t!(playback)),
                (small, 24.),
                ink(self.has_previous),
                room,
            ),
            self.button(
                "play-pause",
                (play, t!(playback)),
                (large, 24.),
                white(),
                room,
            ),
            self.button(
                "next",
                (Icon::SkipNext, t!(play_next)),
                (small, 24.),
                ink(self.has_next),
                room,
            ),
        ]
    }

    fn like(&self, size: f32, glyph: f32, room: f32) -> Div {
        let (symbol, ink) = if self.liked {
            (Icon::Favorite, rgb(FAVORITE_COLOR).into())
        } else {
            (Icon::FavoriteBorder, white().opacity(0.7))
        };
        self.button("like", (symbol, "Like"), (size, glyph), ink, room)
    }

    fn mute(&self, size: f32, glyph: f32, room: f32) -> Div {
        let face = if self.audible {
            (Icon::VolumeUp, "Mute")
        } else {
            (Icon::VolumeOff, "Unmute")
        };
        self.button("mute", face, (size, glyph), white().opacity(0.7), room)
    }

    /// The cover, as large as `side` allows and always square, growing by `more` under the pointer.
    fn cover(
        &self,
        side: f32,
        (more, milliseconds): (f32, u64),
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let hovered = window.use_keyed_state("mini-cover-hovered", cx, |_, _| false);
        let over = f32::from(*hovered.read(cx));
        let over = transition(
            "mini-cover-grows",
            over,
            compose_tween(milliseconds),
            window,
            cx,
        );
        let picture = self.picture.clone().paint("mini-cover", ARTWORK_RADIUS);
        div()
            .id("mini-artwork")
            .test_support()
            .size(px(side.max(0.)))
            .flex_shrink_0()
            .when(over > 0., |cover| cover.layer_scale(1. + more * over))
            .on_hover(move |over, _, cx| {
                let over = *over;
                hovered.update(cx, |hovered, cx| {
                    *hovered = over;
                    cx.notify();
                });
            })
            .child(picture.fade(0.2))
    }

    fn words(
        &self,
        (title, artists): ((Role, f32), (Role, f32)),
        room: f32,
        centred: bool,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let theme = Theme::current(cx);
        let gray: Hsla = rgb(NEUTRAL_GRAY).into();
        let mut left = room;
        let mut take = |height: f32| {
            let taken = height.min(left);
            left -= taken;
            px(taken)
        };
        let mut line = |text: &SharedString, (role, size): (Role, f32), ink: Hsla, over: f32| {
            let high = role
                .resolve(&theme, Some(size), None)
                .line_height(text, window, cx);
            let over = take(over);
            let high = take(high.into());
            div()
                .mt(over)
                .h(high)
                .w_full()
                .overflow_hidden()
                .when(centred, |line| line.flex().justify_center())
                .child(
                    Text::new(text.clone())
                        .role(role)
                        .size(size)
                        .color(ink)
                        .lines(1),
                )
        };
        let title = line(&self.title, title, white(), 0.);
        let artists = line(&self.artists, artists, gray, 4.);
        div()
            .id("mini-title")
            .test_support()
            .min_w_0()
            .child(title)
            .child(artists)
    }

    fn seek_bar(&self, width: f32) -> Option<impl IntoElement + use<>> {
        let progress = self.progress?;
        let seek = self.on_seek.clone();
        let bar = Slider::new("mini-seek", t!(playback), progress)
            .length((width - 2. * BESIDE_SEEK).max(0.))
            .dense()
            .touch_height(SEEK)
            .track(4., white(), white().opacity(0.25), 2.)
            .thumb(Some(6.))
            .on_change(move |value, window, cx| seek(value, window, cx));
        Some(
            div()
                .h(px(SEEK))
                .flex_shrink_0()
                .px(px(BESIDE_SEEK))
                .child(bar),
        )
    }

    /// The lyric, and something that notes how high it is.
    fn lyric(&mut self) -> Option<impl IntoElement + use<>> {
        let lyric = self.lyric.take();
        if lyric.is_none() {
            self.lyric_height.set(0.);
        }
        let height = self.lyric_height.clone();
        lyric.map(|lyric| {
            let measure = canvas(
                move |bounds, window, _| {
                    let high = f32::from(bounds.size.height);
                    if height.replace(high) != high {
                        window.on_next_frame(|window, _| window.refresh());
                    }
                },
                |_, (), _, _| {},
            );
            div()
                .relative()
                .w_full()
                .flex_shrink_0()
                .child(lyric)
                .child(measure.absolute().inset_0())
        })
    }

    /// What the row over the lyric and the seek bar has for itself.
    fn room(&self, padding: f32) -> f32 {
        let seek = if self.progress.is_some() { SEEK } else { 0. };
        let lyric = if self.lyric.is_some() {
            self.lyric_height.get()
        } else {
            0.
        };
        (self.height - seek - lyric - 2. * padding).max(0.)
    }

    fn square(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        const PADDING: f32 = 16.;
        let theme = Theme::current(cx);
        let width = self.width - 2. * PADDING;
        let line = |role: Role, size: f32, text: &SharedString| {
            let style = role.resolve(&theme, Some(size), None);
            f32::from(style.line_height(text, window, cx))
        };
        let (title, artists) = ((Role::BodyLarge, 16.), (Role::BodyMedium, 13.));
        let words =
            line(title.0, title.1, &self.title) + 4. + line(artists.0, artists.1, &self.artists);
        // Over the artwork and under it, down to the buttons, which get what is left.
        let rest = self.room(PADDING) - 24. - 16. - words - 8. - 12.;
        let buttons = 52_f32.min(rest).max(0.);
        let cover = (rest - buttons - 8.).max(0.);
        let art = self.cover(cover.min(width * 0.85), (0.03, 300), window, cx);
        let words = self.words((title, artists), words, true, window, cx);
        let [previous, play, next] = self.transport(36., 52., buttons);
        let row = div()
            .id("mini-transport")
            .test_support()
            .w_full()
            .h(px(buttons))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_evenly()
            .child(self.like(32., 24., buttons))
            .child(previous)
            .child(play)
            .child(next)
            .child(self.mute(32., 24., buttons));
        let seek = self.seek_bar(width);
        div()
            .size_full()
            .p(px(PADDING))
            .flex()
            .flex_col()
            .items_center()
            .child(div().h(px(24.)).flex_shrink_0())
            .child(
                div()
                    .h(px(cover))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .child(art),
            )
            .child(div().mt(px(16.)).w_full().flex_shrink_0().child(words))
            .child(div().h(px(8.)).flex_shrink_0())
            .children(self.lyric())
            .children(seek)
            .child(div().h(px(12.)).flex_shrink_0())
            .child(row)
            .into_any_element()
    }

    fn compact(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let hovered = window.use_keyed_state("mini-hovered", cx, |_, _| false);
        let over = f32::from(*hovered.read(cx));
        let over = transition("mini-brightens", over, compose_tween(200), window, cx);
        let room = self.room(0.);
        let buttons = div()
            .id("mini-transport")
            .test_support()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(self.transport(28., 36., room));
        div()
            .id("mini-compact")
            .size_full()
            .flex()
            .flex_col()
            .on_hover(move |over, _, cx| {
                let over = *over;
                hovered.update(cx, |hovered, cx| {
                    *hovered = over;
                    cx.notify();
                });
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(0.9 + 0.1 * over)
                    .child(buttons),
            )
            .children(self.seek_bar(self.width))
            .into_any_element()
    }

    /// The song, its words where there is room for them, and the buttons, in one row.
    fn row(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let expanded = self.layout == MiniLayout::Expanded;
        let room = self.room(8.);
        let (cover, grows, gap, small, large, glyph) = if expanded {
            (64_f32, (0.08, 250), 12., 32., 40., 20.)
        } else {
            (48., (0.05, 200), 8., 28., 36., 18.)
        };
        let art = self.cover(cover.min(room), grows, window, cx);
        let words = expanded.then(|| {
            let roles = ((Role::BodyMedium, 14.), (Role::BodySmall, 12.));
            self.words(roles, room, false, window, cx)
        });
        // The heart and the speaker grow in once the window is wide enough for them.
        let extra = f32::from(self.width >= 300.);
        let extra = spring("mini-extra", extra, Motion::Visibility.spring(), window, cx);
        let extra = extra.clamp(0., 1.);
        let grown = |button: Div| {
            (extra > 0.).then(|| {
                button.when(extra < 1., |button| {
                    button.layer_opacity(extra).layer_scale(extra.max(0.01))
                })
            })
        };
        let buttons = div()
            .id("mini-transport")
            .test_support()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(4.))
            .children(grown(self.like(28., glyph, room)))
            .children(self.transport(small, large, room))
            .children(grown(self.mute(28., glyph, room)));
        let row = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .px(px(gap))
            .flex()
            .items_center()
            .gap(px(gap))
            .child(art)
            .child(div().flex_1().min_w_0().children(words))
            .child(buttons);
        let seek = self.seek_bar(self.width);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(row)
            .children(self.lyric())
            .children(seek)
            .into_any_element()
    }
}

impl RenderOnce for MiniPlayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.layout {
            MiniLayout::Square => self.square(window, cx),
            MiniLayout::Compact => self.compact(window, cx),
            MiniLayout::Medium | MiniLayout::Expanded => self.row(window, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MiniLayout;

    #[::core::prelude::v1::test]
    fn a_window_changes_its_layout_where_the_app_does() {
        let layout = MiniLayout::for_size;
        assert_eq!(layout(259., 56.), MiniLayout::Compact);
        assert_eq!(layout(260., 56.), MiniLayout::Medium);
        assert_eq!(layout(359., 56.), MiniLayout::Medium);
        assert_eq!(layout(360., 56.), MiniLayout::Expanded);
        assert_eq!(layout(259., 200.), MiniLayout::Square);
        assert_eq!(layout(261., 200.), MiniLayout::Medium);
        // Not high enough for the large artwork, however narrow.
        assert_eq!(layout(200., 199.), MiniLayout::Compact);
    }
}

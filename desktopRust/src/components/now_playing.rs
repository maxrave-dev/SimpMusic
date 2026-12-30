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

pub use super::youtube_like::YouTubeLike;

use super::{
    Act, Click,
    badge::explicit_icon,
    button::Clickable,
    crossfade::{crossfade, stacked},
    heart::HeartCheckBox,
    icon_button::IconButton,
    over_picture,
    queue::{Beside, Pill, pill_ground},
    text::Text,
    tip::Tipped,
    top_bar::TopBar,
};
use crate::{
    artwork::Picture,
    components::agent_mark::AgentMark,
    effects,
    icons::Icon,
    t,
    theme::{
        Theme, color::DESKTOP_PANEL_DARK, metrics::ARTWORK_RADIUS, motion::Motion, typography::Role,
    },
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::{rc::Rc, time::Duration};

const GUTTER: f32 = 20.;
const BADGE: f32 = 20.;
const HEART: f32 = 32.;

/// What the player of the Classic style stands on under its first screen.
pub fn backdrop_color() -> Hsla {
    rgb(DESKTOP_PANEL_DARK).into() // PlayerBackdropColor
}

/// The page under the Classic style: the cover's colour out of the top right corner, gone into the backdrop before
/// one window's height is over (NowPlayingContentSpotify.kt:305–347).
pub fn backdrop(accent: Hsla, height: f32) -> Div {
    let back = backdrop_color();
    div()
        .size_full()
        .relative()
        .bg(back)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(height))
                .child(effects::corner_tint(accent, back)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(height * 0.95))
                .child(effects::scrim(back.opacity(0.), back)),
        )
        .child(
            div()
                .absolute()
                .top(px(height * 0.95))
                .left_0()
                .w_full()
                .bottom_0()
                .bg(back),
        )
}

/// Behind the cover of a song beside the one playing, so that turning to it never shows a bare page.
pub fn neighbor_backdrop(accent: Hsla) -> impl IntoElement {
    effects::corner_tint(accent, black())
}

/// How a cover stands in its square: whole, as a video's still, or gone but for the shadow of the video that plays in
/// its place, which has this shape.
#[derive(Clone, Copy, PartialEq)]
pub enum Sleeve {
    Square,
    Wide,
    Hidden(f32),
}

/// A cover in the middle of its square `side`, in the shadow it throws.
pub fn cover(
    id: impl Into<ElementId>,
    picture: Picture,
    side: f32,
    sleeve: Sleeve,
    glow: Hsla,
) -> Div {
    const EDGE: f32 = 3.;
    let width = (side - 2. * EDGE).max(0.);
    let (width, height) = match sleeve {
        Sleeve::Square => (width, width),
        Sleeve::Wide => (width, width * 9. / 16.),
        Sleeve::Hidden(shape) => (width.min(width * shape), width.min(width / shape)),
    };
    let shown = !matches!(sleeve, Sleeve::Hidden(_));
    div()
        .size(px(side))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .p(px(EDGE))
                .rounded(px(ARTWORK_RADIUS))
                .shadow(vec![
                    BoxShadow::new(px(0.), px(1.5), glow.opacity(0.6 * glow.a)).blur_radius(px(4.)),
                ])
                .child(
                    div()
                        .w(px(width))
                        .h(px(height))
                        .children(shown.then(|| picture.paint(id, ARTWORK_RADIUS))),
                ),
        )
}

pub fn still_glow() -> Hsla {
    black().opacity(0.67)
}

/// The bar over the player: the way out, where the song comes from and the song's own menu.
#[derive(IntoElement)]
pub struct PlayerTopBar {
    queue: SharedString,
    radio: bool,
    leave: Act,
    more: Act,
}

impl PlayerTopBar {
    pub fn new(
        queue: impl Into<SharedString>,
        radio: bool,
        leave: impl Fn(&mut Window, &mut App) + 'static,
        more: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            queue: queue.into(),
            radio,
            leave: Rc::new(leave),
            more: Rc::new(more),
        }
    }
}

impl RenderOnce for PlayerTopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let button = |id: &'static str, symbol, label, act: Act| {
            let button = IconButton::new(id, symbol, label).color(white());
            over_picture(button.on_click(move |_, window, cx| act(window, cx)))
        };
        let from = if self.radio {
            t!(radio_mix_upper)
        } else {
            t!(now_playing_upper)
        };
        TopBar::new("player-bar", self.queue)
            .centered()
            .overline(from, white())
            .navigation(button(
                "player-dismiss",
                Icon::ArrowForwardIos,
                t!(customactivityoncrash_error_activity_error_details_close),
                self.leave,
            ))
            .action(button("player-more", Icon::MoreVert, t!(more), self.more))
    }
}

/// The bar over the Info and Queue pages: down again, and what the page is of.
#[derive(IntoElement)]
pub struct PageTopBar {
    id: ElementId,
    title: SharedString,
    /// What the button on the left is answered with on the right.
    end: f32,
    leave: Act,
}

impl PageTopBar {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        end: f32,
        leave: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            end,
            leave: Rc::new(leave),
        }
    }
}

impl RenderOnce for PageTopBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).sheet_colors().content;
        let leave = self.leave;
        TopBar::new(self.id.clone(), self.title)
            .of_sheet()
            .overline(t!(now_playing_upper), ink)
            .navigation(
                IconButton::new(
                    (self.id, "down"),
                    Icon::KeyboardArrowDown,
                    t!(customactivityoncrash_error_activity_error_details_close),
                )
                .color(ink)
                .on_click(move |_, window, cx| leave(window, cx)),
            )
            .action(div().size(px(self.end)))
    }
}

/// The queue title and its actions, in the full queue and the Apple Music tab.
#[derive(IntoElement)]
pub struct QueueHeading {
    pub title: &'static str,
    pub source: SharedString,
    pub editing: bool,
    pub count: usize,
    pub compact: bool,
    pub clear: Option<Act>,
    pub edit: Act,
}
impl RenderOnce for QueueHeading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let theme = Theme::current(cx);
        let ink = theme.item_title();
        let (role, height) = if self.compact {
            (Role::TitleSmall, 32.)
        } else {
            (Role::TitleMedium, 36.)
        };
        // Its number stays on the badge while that goes.
        let count = window.use_keyed_state("queue-picked", cx, |_, _| 0);
        let picked = count.update(cx, |last, _| {
            if self.count > 0 {
                *last = self.count;
            }
            *last
        });
        let mut badge = Some(Beside::new(
            "queue-picked-badge",
            self.count > 0,
            super::pad_inline(div(), 4., 0., rtl).child(
                div()
                    .rounded_full()
                    .bg(pill_ground(&theme))
                    .px(px(6.))
                    .child(
                        Text::new(picked.to_string())
                            .role(Role::BodySmall)
                            .color(ink),
                    ),
            ),
        ));
        let words = (self.title, self.source, self.editing);
        let words = crossfade("queue-heading-words", words, SWAP, window, cx);
        let newest = words.len() - 1;
        let mut layer = 0;
        let words = stacked(words, |(title, source, editing)| {
            let badge = badge.take_if(|_| layer == newest);
            layer += 1;
            div()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .when(rtl, |row| row.flex_row_reverse())
                        .child(
                            Text::new(if editing { t!(edit_queue) } else { title })
                                .role(role)
                                .color(ink)
                                .lines(1),
                        )
                        .children(badge),
                )
                .children((!editing && !source.is_empty()).then(|| {
                    Text::new(source)
                        .role(Role::BodySmall)
                        .color(ink.opacity(0.75))
                        .lines(1)
                }))
        });
        let (clears, clear) = (
            self.clear.is_some(),
            self.clear.unwrap_or_else(|| Rc::new(|_, _| {})),
        );
        let edit = self.edit;
        let buttons = crossfade("queue-heading-buttons", self.editing, SWAP, window, cx);
        let newest = buttons.len() - 1;
        let buttons = buttons
            .into_iter()
            .enumerate()
            .map(|(index, (editing, shown))| {
                let (clear, edit) = (clear.clone(), edit.clone());
                let buttons = if editing {
                    div().flex().child(
                        Pill::new("queue-edit-done", t!(done_editing_queue), edit)
                            .icon(Icon::Close)
                            .height(height),
                    )
                } else {
                    let clear = Pill::new("queue-clear", t!(clear), clear).height(height);
                    div()
                        .flex()
                        .when(rtl, |row| row.flex_row_reverse())
                        .child(Beside::new(
                            "queue-clear-open",
                            clears,
                            super::pad_inline(div(), 0., 8., rtl).child(clear),
                        ))
                        .child(Pill::new("queue-edit", t!(edit), edit).height(height))
                };
                buttons
                    .when(shown < 1., |el| el.layer_opacity(shown))
                    .when(index < newest, |el| {
                        let el = el.absolute().top_0();
                        if rtl { el.left_0() } else { el.right_0() }
                    })
            })
            .collect::<Vec<_>>();
        div()
            .id("queue-heading")
            .test_support()
            .w_full()
            // As high with one line in it as with two.
            .min_h(px(if self.compact { 48. } else { 54. }))
            .px(px(20.))
            .pb(px(6.))
            .gap(px(8.))
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .child(div().flex_1().min_w_0().child(words))
            .child(div().relative().flex_shrink_0().children(buttons))
    }
}

/// How long one state of the queue's heading takes into the other.
const SWAP: u64 = 220;

/// The song's line in every player: its title, who it is by, the YouTube button and the app's own heart.
#[derive(IntoElement)]
pub struct TrackInfo {
    title: SharedString,
    artists: SharedString,
    explicit: bool,
    liked: bool,
    tonal: bool,
    pale: bool,
    thumbnail: Option<(Picture, bool)>,
    youtube: Option<YouTubeLike>,
    on_artist: Option<Click>,
    on_like: Option<Click>,
}

impl TrackInfo {
    /// The circles its buttons stand on in the Material 3 Expressive style.
    pub const CIRCLE: f32 = 48.;

    /// How tall it comes out, for a page that is laid out around it.
    pub fn height(title: &str, artists: &str, window: &Window, cx: &App) -> f32 {
        let theme = Theme::current(cx);
        let line = |role: Role, text: &str| {
            f32::from(
                role.resolve(&theme, None, None)
                    .line_height(text, window, cx),
            )
        };
        let words =
            line(Role::TitleMedium, title) + 3. + line(Role::BodyMedium, artists).max(BADGE);
        words.max(HEART)
    }
    pub fn new(title: impl Into<SharedString>, artists: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            artists: artists.into(),
            explicit: false,
            liked: false,
            tonal: false,
            pale: false,
            thumbnail: None,
            youtube: None,
            on_artist: None,
            on_like: None,
        }
    }
    /// With its buttons on the tonal circles of the Material 3 Expressive style.
    pub fn tonal(mut self) -> Self {
        self.tonal = true;
        self
    }
    /// Over animated artwork, whose page may be bright: the grey of the artists would read as a smudge there.
    pub fn pale(mut self, pale: bool) -> Self {
        self.pale = pale;
        self
    }
    /// The small cover that joins the row while something else has the place of the large one.
    pub fn thumbnail(mut self, picture: Picture, shown: bool) -> Self {
        self.thumbnail = Some((picture, shown));
        self
    }
    pub fn explicit(mut self, explicit: bool) -> Self {
        self.explicit = explicit;
        self
    }
    /// The button for YouTube's own Liked music, shown to a signed-in listener.
    pub fn youtube(mut self, button: YouTubeLike) -> Self {
        self.youtube = Some(button);
        self
    }
    pub fn on_artist(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_artist = Some(Box::new(click));
        self
    }
    pub fn on_like(
        mut self,
        liked: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.liked = liked;
        self.on_like = Some(Box::new(click));
        self
    }
}

impl RenderOnce for TrackInfo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let pause = Duration::from_millis(1200);
        // What stands before the YouTube button, and before the heart.
        let (before_youtube, before_heart) = if self.tonal { (12., 8.) } else { (16., 12.) };
        let artists = Text::new(self.artists.clone())
            .role(Role::BodyMedium)
            .lines(1)
            .marquee("player-artists", u32::MAX, pause);
        let artists = if self.pale {
            artists.color(white().opacity(0.7))
        } else {
            artists
        };
        let thumbnail = self.thumbnail.and_then(|(picture, shown)| {
            let shown = spring(
                "player-thumbnail-shown",
                f32::from(shown),
                Motion::Visibility.spring(),
                window,
                cx,
            )
            .clamp(0., 1.);
            // 55 with the 10 at its end taken out of it.
            let place = div().w(px(55. * shown)).overflow_hidden();
            (shown > 0.).then(|| {
                place.flex_shrink_0().opacity(shown).child(
                    super::pad_inline(div().w(px(55.)), 0., 10., rtl).child(
                        div()
                            .id("player-thumbnail")
                            .test_support()
                            .size(px(45.))
                            .child(picture.paint("player-thumbnail", ARTWORK_RADIUS).fade(0.2)),
                    ),
                )
            })
        });
        let artists = Clickable {
            id: "player-artist".into(),
            label: self.artists,
            face: div().relative().min_w_0().child(artists),
            ink: white(),
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: self.on_artist,
        }
        .render(window, cx)
        .min_w_0();
        div()
            .w_full()
            .px(px(GUTTER))
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .children(thumbnail)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div().flex().when(rtl, |row| row.justify_end()).child(
                            Text::new(self.title)
                                .role(Role::TitleMedium)
                                .color(white())
                                .lines(1)
                                .marquee("player-title", u32::MAX, pause),
                        ),
                    )
                    .child(
                        div()
                            .mt(px(3.))
                            .min_h(px(BADGE))
                            .flex()
                            .items_center()
                            .min_w_0()
                            .when(rtl, |row| row.flex_row_reverse())
                            .children(self.explicit.then(|| {
                                // 20 with the 4 at its end taken out of it.
                                super::pad_inline(div(), 0., 4., rtl).child(explicit_icon(16.))
                            }))
                            .child(over_picture(artists).min_w_0()),
                    ),
            )
            .children(self.youtube.map(|button| {
                super::pad_inline(div(), before_youtube, 0., rtl)
                    .flex_shrink_0()
                    .child(over_picture(if self.tonal {
                        button.tonal()
                    } else {
                        button
                    }))
            }))
            .child(
                super::pad_inline(div(), before_heart, 0., rtl)
                    .flex_shrink_0()
                    .child({
                        let heart = HeartCheckBox::new("player-like", self.liked);
                        let heart = if self.tonal {
                            heart.size(Self::CIRCLE).tonal()
                        } else {
                            heart.size(HEART).tint(white())
                        };
                        over_picture(match self.on_like {
                            Some(click) => heart.on_click(click),
                            None => heart,
                        })
                    }),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerAction {
    Info,
    Output,
    Comments,
    Agent,
    AddToPlaylist,
    Queue,
}

type Press = Rc<dyn Fn(PlayerAction, &mut Window, &mut App)>;

/// The Classic style's row of buttons. It keeps time's direction, like the transport it stands under elsewhere.
#[derive(IntoElement)]
pub struct ActionRow {
    /// The device the song plays on instead of this one.
    remote: Option<SharedString>,
    /// None while the agent is switched off.
    agent: Option<AgentMark>,
    act: Press,
}

impl ActionRow {
    /// Its own, and the room over it.
    pub const HEIGHT: f32 = 16. + 32.;
    pub fn new(
        remote: Option<SharedString>,
        act: impl Fn(PlayerAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            remote,
            agent: None,
            act: Rc::new(act),
        }
    }
    pub fn agent(mut self, mark: Option<AgentMark>) -> Self {
        self.agent = mark;
        self
    }
}

impl RenderOnce for ActionRow {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        // The panel of a narrow window has room for six of them only this close, and for no name beside them.
        let is_narrow = window.viewport_size().width < px(824.);
        let gap = px(if is_narrow { 8. } else { 12. });
        let act = self.act;
        let button = |id: &'static str, symbol, label, size: f32, color: Hsla, action| {
            let act = act.clone();
            IconButton::new(id, symbol, label)
                .size(size)
                .dense()
                .color(color)
                .on_click(move |_, window, cx| act(action, window, cx))
        };
        let slot = |button: Tipped| {
            div()
                .size(px(24.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(over_picture(button))
        };
        let remote: Hsla = if self.remote.is_some() {
            rgb(0x00ffff).into()
        } else {
            white()
        };
        div()
            .w_full()
            .h(px(32.))
            .px(px(GUTTER))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(gap)
                    .child(slot(Tipped::plain(button(
                        "player-info",
                        Icon::Info,
                        t!(description),
                        24.,
                        white(),
                        PlayerAction::Info,
                    ))))
                    .child(slot(Tipped::new(
                        "player_output",
                        button(
                            "player-output",
                            Icon::Headphones,
                            t!(audio_output),
                            24.,
                            remote,
                            PlayerAction::Output,
                        ),
                    )))
                    .children(self.remote.filter(|_| !is_narrow).map(|name| {
                        div().min_w_0().child(
                            Text::new(t!(playing_on_device, name))
                                .role(Role::BodySmall)
                                .color(remote)
                                .lines(1),
                        )
                    }))
                    // It fills its live area, and a circle of 24 would cut its corners.
                    .child(slot(Tipped::new(
                        "player_comments",
                        button(
                            "player-comments",
                            Icon::CommentOutline,
                            t!(comments),
                            28.,
                            white(),
                            PlayerAction::Comments,
                        ),
                    )))
                    .children(self.agent.map(|mark| {
                        let button = button(
                            "player-agent",
                            Icon::Send,
                            t!(agent),
                            24.,
                            white(),
                            PlayerAction::Agent,
                        );
                        slot(Tipped::plain(button.glyph(mark.ink(white()))))
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(gap)
                    .child(slot(Tipped::plain(button(
                        "player-playlist",
                        Icon::PlaylistAdd,
                        t!(add_to_a_playlist),
                        24.,
                        white(),
                        PlayerAction::AddToPlaylist,
                    ))))
                    .child(slot(Tipped::new(
                        "player_queue",
                        button(
                            "player-queue",
                            Icon::QueueMusic,
                            t!(queue),
                            24.,
                            white(),
                            PlayerAction::Queue,
                        ),
                    ))),
            )
    }
}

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

//! An artist's page: the banner with the name on it, what is this listener's own, and the sections' names
//! (ArtistScreen.kt, its landscape side).

use super::{
    Anchor, Click,
    button::{Button, ButtonKind, Clickable},
    collection::{back_button, white},
    description::DescriptionView,
    icon_button::IconButton,
    media_card::item_button,
    pad_inline,
    reveal::Reveal,
    state_shape,
    surface::Surface,
    text::Text,
    tip::Tipped,
};
use crate::{
    artwork::Picture,
    effects::{self, ControlInteraction, Glass},
    i18n,
    icons::{Icon, icon},
    t,
    theme::{Theme, motion::compose_tween, typography::Role},
    tn,
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};

/// What YouTube's banners measure, until this one is here to say.
const BANNER: f32 = 2.4;
/// How far the buttons come up over the banner, and the name with them.
const OVERLAP: f32 = 36.;
const MELT: f32 = 200.;

/// The colour of the artist's logo (UIExt.kt hexToColorOrNull), or white where that would not show on `page`.
pub fn accent(logo: Option<&str>, page: Hsla) -> Hsla {
    // Compose's Color.luminance.
    let luminance = |color: Hsla| {
        let color = Rgba::from(color);
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    };
    logo.map(|hex| hex.trim_start_matches('#'))
        .and_then(|hex| match hex.len() {
            6 => Some(rgb(u32::from_str_radix(hex, 16).ok()?)),
            8 => Some(rgba(u32::from_str_radix(hex, 16).ok()?.rotate_left(8))),
            _ => None,
        })
        .map(Hsla::from)
        .filter(|color| {
            let (logo, page) = (luminance(*color), luminance(page));
            (logo.max(page) + 0.05) / (logo.min(page) + 0.05) >= 3.
        })
        .unwrap_or_else(white)
}

#[derive(IntoElement)]
pub struct ArtistHeader {
    pub name: SharedString,
    /// Subscribers and views.
    pub facts: SharedString,
    pub banner: Picture,
    /// The artist's clip under the banner, and whether it plays yet: the banner goes once it does.
    pub clip: Option<(AnyElement, bool)>,
    /// For an artist who has one: whether it is shown instead of the banner, and what changes that.
    pub moving: Option<(bool, Click)>,
    /// Of the banner, once it is here.
    pub aspect: Option<f32>,
    /// The artist's name as a picture, with its shape, once that is here.
    pub logo: Option<(Picture, f32)>,
    /// Of the page.
    pub width: f32,
    pub page: Hsla,
    pub accent: Hsla,
    pub followed: bool,
    /// Where the menu under Share opens.
    pub sharing: Anchor,
    pub back: Click,
    pub share: Click,
    pub radio: Click,
    pub shuffle: Click,
    pub follow: Click,
}

impl ArtistHeader {
    fn picture(&mut self, window: &mut Window, cx: &mut App) -> Div {
        let height = self.height();
        let gone = matches!(self.clip, Some((_, true)));
        let still = transition(
            "artist-banner-shown",
            f32::from(!gone),
            compose_tween(500),
            window,
            cx,
        );
        let clip = self.clip.take().map(|(clip, _)| {
            let clip = div().id("artist-clip").absolute().inset_0().child(clip);
            clip.test_support()
        });
        let banner = |id: &'static str| self.banner.clone().paint(id, 0.);
        // The bottom melts into the page through a blurred copy. It is painted past the frame, or its own
        // edges would be blurred away.
        let melted = div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(MELT.min(height)))
            .overflow_hidden()
            .fade_edges(px(MELT.min(height)), px(0.))
            .child(
                div()
                    .absolute()
                    .left(px(-MELT / 4.))
                    .right(px(-MELT / 4.))
                    .bottom(px(-MELT / 4.))
                    .h(px(height + MELT / 2.))
                    .blur(effects::blur(32.))
                    .child(banner("artist-banner-melted")),
            );
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .children(clip)
            .children((still > 0.).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .when(still < 1., |d| d.layer_opacity(still))
                    .child(banner("artist-banner"))
                    .child(melted)
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(Hsla::from(rgb(0x000000)).opacity(0.05)),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(relative(0.7))
                    .child(effects::scrim(self.page.opacity(0.), self.page)),
            )
    }

    fn height(&self) -> f32 {
        self.width / self.aspect.filter(|aspect| *aspect > 1.).unwrap_or(BANNER)
    }

    fn words(&self, window: &mut Window, cx: &mut App) -> Div {
        let shown = transition(
            "artist-logo-shown",
            f32::from(self.logo.is_some()),
            compose_tween(500),
            window,
            cx,
        );
        let logo = self.logo.clone().map(|(picture, aspect)| {
            let scale = (self.width / f32::from(window.viewport_size().width)).clamp(0., 1.);
            let (widest, tallest) = (0.7 * (self.width - 40.), 84. * scale);
            let width = widest.min(tallest * aspect);
            div()
                .w(px(width))
                .h(px(width / aspect))
                .layer_opacity(shown)
                .child(picture.paint("artist-logo", 0.).bare())
        });
        let over = logo.is_some();
        let name = (shown < 1.).then(|| {
            div()
                .when(over, |d| d.absolute().left_0().right_0())
                .layer_opacity(1. - shown)
                .child(
                    Text::new(self.name.clone())
                        .role(Role::TitleLarge)
                        .color(white())
                        .clipped(2)
                        .align(TextAlign::Center),
                )
        });
        div()
            .absolute()
            .bottom(px(OVERLAP + 16.))
            .left(px(20.))
            .right(px(20.))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .id("artist-name")
                    .test_support()
                    .relative()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(name)
                    .children(logo),
            )
            .when(!self.facts.is_empty(), |d| {
                d.child(
                    div().pt(px(4.)).child(
                        Text::new(self.facts.clone())
                            .role(Role::BodyMedium)
                            .color(white().opacity(0.77))
                            .align(TextAlign::Center),
                    ),
                )
            })
    }
}

impl RenderOnce for ArtistHeader {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let ink = Theme::current(cx).content;
        let words = self.words(window, cx);
        let banner = div()
            .relative()
            .w_full()
            .h(px(self.height()))
            .child(self.picture(window, cx))
            .child(words);
        let (accent, page) = (self.accent, self.page);
        let mut round =
            |id: &'static str, label: &'static str, symbol, size: f32, filled, click| {
                let color = if filled { page } else { accent };
                let face = div()
                    .relative()
                    .size(px(size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(filled, |d| d.bg(accent))
                    .when(!filled, |d| d.border(px(1.5)).border_color(accent))
                    .child(icon(symbol, if size > 48. { 28. } else { 22. }, color));
                Clickable {
                    id: id.into(),
                    label: label.into(),
                    face,
                    ink,
                    radius: size / 2.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(click),
                }
                .render(window, cx)
            };
        let (mark, word) = if self.followed {
            (Icon::Check, "Followed")
        } else {
            (Icon::PersonAdd, "Follow")
        };
        let radio = round(
            "artist-radio",
            "Radio",
            Icon::Sensors,
            48.,
            false,
            self.radio,
        );
        let shuffle = round(
            "artist-shuffle",
            "Shuffle",
            Icon::Shuffle,
            64.,
            true,
            self.shuffle,
        );
        let follow = round("artist-follow", word, mark, 48., self.followed, self.follow);
        let (back, share) = (self.back, self.share);
        // The app has no string for it.
        let moving = self.moving.map(|(shown, toggle)| {
            let symbol = if shown { Icon::MovieOff } else { Icon::Movie };
            IconButton::new("artist-moving", symbol, "Animated picture")
                .color(white())
                .on_click(toggle)
        });
        let corner = |d: Div, start: bool| {
            d.absolute()
                .top(px(12.))
                .when(start != rtl, |d| d.left(px(12.)))
                .when(start == rtl, |d| d.right(px(12.)))
        };
        div()
            .id("artist-header")
            .test_support()
            .relative()
            .w_full()
            .child(banner)
            .child(
                div()
                    .relative()
                    .mt(px(-OVERLAP))
                    .px(px(32.))
                    .py(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(radio)
                    .child(shuffle)
                    .child(follow),
            )
            .child(
                corner(div(), true).child(back_button(move |event, window, cx| {
                    back(event, window, cx);
                })),
            )
            .child(
                corner(div(), false).child(effects::glass_control(
                    "header-actions",
                    div()
                        .h(px(48.))
                        .flex()
                        .items_center()
                        .when(rtl, |row| row.flex_row_reverse())
                        .children(moving)
                        .child(
                            div().relative().child(self.sharing.measure()).child(
                                IconButton::new("artist-share", Icon::IosShare, t!(share))
                                    .color(white())
                                    .on_click(move |event, window, cx| share(event, window, cx)),
                            ),
                        ),
                    Glass::Control,
                    24.,
                )),
            )
    }
}

/// The name of a section, with the button to all of it or with room of its own above and below.
#[derive(IntoElement)]
pub struct ArtistSection {
    title: SharedString,
    space: f32,
    more: Option<(ElementId, Click)>,
}
impl ArtistSection {
    pub fn new(title: impl Into<SharedString>, space: f32) -> Self {
        Self {
            title: title.into(),
            space,
            more: None,
        }
    }
    pub fn with_more(
        title: impl Into<SharedString>,
        id: impl Into<ElementId>,
        more: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            space: 0.,
            more: Some((id.into(), Box::new(more))),
        }
    }
}
impl RenderOnce for ArtistSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .px(px(20.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                div().flex_1().min_w_0().py(px(self.space)).child(
                    Text::new(self.title)
                        .role(Role::LabelMedium)
                        .color(white())
                        .lines(1),
                ),
            )
            .children(self.more.map(|(id, more)| {
                Button::new(id, t!(more))
                    .kind(ButtonKind::Text)
                    .role(Role::BodySmall)
                    .color(white())
                    .on_click(move |event, window, cx| more(event, window, cx))
            }))
    }
}

/// A row that opens or plays something, as wide as the page.
fn wide_row(
    id: &'static str,
    label: SharedString,
    row: Div,
    click: Click,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let interaction = ControlInteraction::new(id.into(), window, cx);
    let ripple = interaction.layer(state_shape(0.), Theme::current(cx).content, window, cx);
    let row = row
        .relative()
        .w_full()
        .px(px(20.))
        .py(px(8.))
        .flex()
        .items_center()
        .when(LayoutDirection::global(cx).is_rtl(), |d| {
            d.flex_row_reverse()
        })
        .child(ripple);
    item_button(
        id.into(),
        label,
        row,
        Some(click),
        None,
        None,
        &interaction,
        window,
        cx,
    )
    .w_full()
    .into_any_element()
}

/// The songs of this artist the listener likes, under a heading of their own.
#[derive(IntoElement)]
pub struct LikedSongs {
    pub count: u32,
    pub artist: SharedString,
    pub picture: Picture,
    pub open: Click,
}
impl RenderOnce for LikedSongs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let heart = div()
            .absolute()
            .bottom_0()
            .when(rtl, |d| d.left_0())
            .when(!rtl, |d| d.right_0())
            .size(px(20.))
            .rounded_full()
            .bg(rgb(0x000000))
            .p(px(3.))
            .child(icon(Icon::BaselineFavorite24, 14., white()));
        let count = SharedString::from(tn!(liked_songs_count, self.count, self.count));
        let row = div()
            .child(
                div()
                    .relative()
                    .size(px(48.))
                    .flex_shrink_0()
                    .child(self.picture.paint("liked-artist", 24.).bare())
                    .child(heart),
            )
            .child(
                pad_inline(div(), 12., 0., rtl)
                    .min_w_0()
                    .child(
                        Text::new(count.clone())
                            .role(Role::TitleSmall)
                            .color(white())
                            .lines(1),
                    )
                    .child(
                        Text::new(t!(liked_songs_by, self.artist))
                            .role(Role::BodySmall)
                            .color(white().opacity(0.77))
                            .lines(1),
                    ),
            );
        div()
            .child(ArtistSection::new(t!(liked_songs), 12.))
            .child(wide_row("artist-liked", count, row, self.open, window, cx))
    }
}

/// What this listener has of the artist, each opening once it is known.
#[derive(IntoElement)]
pub struct ListenersOwn {
    pub liked: Option<LikedSongs>,
    pub yours: Option<YouAndArtist>,
}
impl RenderOnce for ListenersOwn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .child(Reveal::new(
                "artist-liked-open",
                self.liked.is_some(),
                div().children(self.liked.map(|liked| Tipped::new("artist_liked", liked))),
            ))
            .child(Reveal::new(
                "artist-yours-open",
                self.yours.is_some(),
                div().children(self.yours.map(|yours| Tipped::new("artist_you_and", yours))),
            ))
    }
}

/// "You and <artist>": what this listener has played of them.
#[derive(IntoElement)]
pub struct YouAndArtist {
    artist: SharedString,
    plays: SharedString,
    time: SharedString,
    first: Option<SharedString>,
    top: Option<(Picture, SharedString, Click)>,
}
impl YouAndArtist {
    pub fn new(
        artist: impl Into<SharedString>,
        plays: impl Into<SharedString>,
        time: impl Into<SharedString>,
        first: Option<SharedString>,
    ) -> Self {
        Self {
            artist: artist.into(),
            plays: plays.into(),
            time: time.into(),
            first,
            top: None,
        }
    }
    /// The song played most, and how often.
    pub fn top_song(
        mut self,
        cover: Picture,
        song: impl Into<SharedString>,
        play: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.top = Some((cover, song.into(), Box::new(play)));
        self
    }
}
impl RenderOnce for YouAndArtist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let fact = |title: &str, value: SharedString| {
            div()
                .min_w_0()
                .child(
                    Text::new(i18n::uppercase(title))
                        .role(Role::BodySmall)
                        .color(white().opacity(0.77))
                        .lines(1),
                )
                .child(
                    Text::new(value)
                        .role(Role::TitleSmall)
                        .color(white())
                        .lines(1),
                )
        };
        let top = self.top.map(|(cover, song, play)| {
            let row = div()
                .child(
                    div()
                        .size(px(40.))
                        .flex_shrink_0()
                        .child(cover.paint("artist-top-song-cover", 4.).bare()),
                )
                .child(pad_inline(
                    fact(t!(artist_you_top_song), song.clone()),
                    12.,
                    0.,
                    rtl,
                ));
            div()
                .pt(px(6.))
                .child(wide_row("artist-top-song", song, row, play, window, cx))
        });
        div()
            .id("artist-yours")
            .test_support()
            .child(ArtistSection::new(t!(you_and_artist, self.artist), 12.))
            .child(
                div()
                    .px(px(20.))
                    .flex()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(fact(t!(artist_you_plays), self.plays).flex_1())
                    .child(fact(t!(artist_you_time), self.time).flex_1()),
            )
            .children(self.first.map(|day| {
                div()
                    .px(px(20.))
                    .pt(px(12.))
                    .child(fact(t!(artist_you_first), day))
            }))
            .children(top)
    }
}

/// What YouTube says about the artist, on a card in the banner's colour.
#[derive(IntoElement)]
pub struct ArtistDescription {
    pub text: Option<SharedString>,
    pub tint: Hsla,
    /// Of the page.
    pub width: f32,
}
impl RenderOnce for ArtistDescription {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let tint = Rgba::from(self.tint);
        // UIExt.kt rgbFactor.
        let fill = Rgba {
            r: tint.r * 0.5,
            g: tint.g * 0.5,
            b: tint.b * 0.5,
            a: tint.a,
        };
        let text = self.text.unwrap_or_else(|| t!(no_description).into());
        div().child(ArtistSection::new(t!(description), 12.)).child(
            div().px(px(20.)).child(
                Surface::new().fill(fill).radius(8.).elevation(1.).child(
                    div().p(px(16.)).child(
                        DescriptionView::new("description", text, self.width - 72.)
                            .collapsed_lines(5)
                            .on_url(|url, _, cx| cx.open_url(url)),
                    ),
                ),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::accent;
    use gpui_kit::{Hsla, Rgba, black, rgb};

    #[test]
    fn a_logo_lends_its_colour_only_where_it_shows() {
        let red = Rgba::from(accent(Some("#ff5a5a"), black()));
        assert!(red.r > 0.99 && red.g < 0.4);
        // The same colour with its opacity in front.
        assert_eq!(
            accent(Some("ffff5a5a"), black()),
            accent(Some("ff5a5a"), black())
        );
        let white: Hsla = rgb(0xffffff).into();
        for (logo, page) in [
            (Some("101010"), black()),
            (Some("ffb0b0"), white),
            (Some("not a colour"), black()),
            (None, black()),
        ] {
            assert_eq!(accent(logo, page), white, "{logo:?}");
        }
    }
}

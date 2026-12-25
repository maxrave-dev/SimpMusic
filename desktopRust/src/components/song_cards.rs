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

//! Under the player of the styles that scroll: who the song is by, and what its uploader says of it.

use super::{Click, button::Clickable, description::DescriptionView, reveal::Reveal, text::Text};
use crate::{
    artwork::Picture,
    effects, t,
    theme::{Theme, metrics::shadows, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// How a card stands on the page: raised over it in a colour of its own, as the Classic style's do, or flat in a tone of
/// the page's own scheme, as the Material 3 Expressive style's do.
#[derive(Clone, Copy)]
pub enum CardLook {
    Raised(Hsla),
    Tonal,
}

impl CardLook {
    pub(super) fn radius(self) -> f32 {
        match self {
            Self::Raised(_) => 8.,
            Self::Tonal => 20.,
        }
    }

    fn ink(self, cx: &App) -> Hsla {
        match self {
            Self::Raised(_) => white(),
            Self::Tonal => Theme::current(cx).scheme.on_surface,
        }
    }

    pub(super) fn card(self, cx: &App) -> Div {
        let (fill, elevation) = match self {
            Self::Raised(fill) => (fill, 1.),
            Self::Tonal => (Theme::current(cx).scheme.surface_container, 0.),
        };
        div()
            .w_full()
            .rounded(px(self.radius()))
            .shadow(shadows(elevation))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(self.radius()))
                    .bg(fill),
            )
            .relative()
    }
}

/// The artist's picture with their name and how many follow them, there once that is known.
#[derive(IntoElement)]
pub struct ArtistCard {
    look: CardLook,
    shown: bool,
    picture: Picture,
    name: SharedString,
    followers: SharedString,
    click: Click,
}

impl ArtistCard {
    pub fn new(
        shown: bool,
        picture: Picture,
        name: impl Into<SharedString>,
        followers: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            look: CardLook::Raised(rgb(0x212121).into()),
            shown,
            picture,
            name: name.into(),
            followers: followers.into(),
            click: Box::new(click),
        }
    }
    pub fn tonal(mut self) -> Self {
        self.look = CardLook::Tonal;
        self
    }
}

impl RenderOnce for ArtistCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let photo = div()
            .relative()
            .w_full()
            .h(px(250.))
            .child(self.picture.paint("artist-photo", 0.))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(100.))
                    .child(effects::scrim(black().opacity(0.6), black().opacity(0.))),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .p(px(15.))
                    .child(
                        Text::new(t!(artists))
                            .role(Role::LabelMedium)
                            .color(white()),
                    ),
            );
        let words = div()
            .px(px(15.))
            .py(px(12.))
            .child(
                Text::new(self.name.clone())
                    .role(Role::TitleMedium)
                    .color(white()),
            )
            .child(
                div().mt(px(4.)).child(
                    Text::new(self.followers)
                        .role(Role::BodySmall)
                        .color(white().opacity(0.7)),
                ),
            );
        let radius = self.look.radius();
        let face = self.look.card(cx).child(
            effects::clip_corners(div().relative().w_full(), radius)
                .child(photo)
                .child(words),
        );
        let control = Clickable {
            id: "artist-card".into(),
            label: self.name,
            face,
            ink: self.look.ink(cx),
            radius,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full();
        Reveal::new("artist-card-shown", self.shown, control)
    }
}

type Link = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// When the song came out, how often it was watched and what its uploader wrote about it.
#[derive(IntoElement)]
pub struct AboutCard {
    pub shown: bool,
    pub look: CardLook,
    pub width: f32,
    pub published: SharedString,
    pub views: SharedString,
    pub ratings: SharedString,
    pub description: SharedString,
    pub on_time: Link,
    pub on_url: Link,
}

impl RenderOnce for AboutCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        const PADDING: f32 = 15.;
        let line = |text: SharedString, role: Role| Text::new(text).role(role).color(white());
        let (time, url) = (self.on_time, self.on_url);
        let words = div()
            .relative()
            .w_full()
            .p(px(PADDING))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .pt(px(5.))
                    .child(line(self.published, Role::LabelSmall)),
            )
            .child(line(self.views, Role::LabelMedium))
            .child(Text::new(self.ratings).role(Role::BodyMedium))
            .child(line(t!(description).into(), Role::LabelSmall))
            .child(
                DescriptionView::new(
                    "player-description",
                    self.description,
                    self.width - 2. * PADDING,
                )
                .on_time(move |text, window, cx| time(text, window, cx))
                .on_url(move |text, window, cx| url(text, window, cx)),
            );
        Reveal::new(
            "about-card-shown",
            self.shown,
            div()
                .w_full()
                .when(matches!(self.look, CardLook::Raised(_)), |el| el.pb(px(5.)))
                .child(
                    self.look
                        .card(cx)
                        .id("about-card")
                        .test_support()
                        .child(words),
                ),
        )
    }
}

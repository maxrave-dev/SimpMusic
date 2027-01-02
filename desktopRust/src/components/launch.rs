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
//! What Home's dialogs at a start of the app hold (ReviewDialog.kt, FootgunsStarDialog.kt, PromoBanner.kt,
//! WhatsNewDialog.kt).

use super::{
    Click, button::Clickable, checkbox::Checkbox, icon_button::IconButton, over_picture,
    state_shape, states::LoadingIndicator, take_click, text::Text, text_field::OutlinedTextField,
};
use crate::{
    artwork::{Artwork, Picture},
    effects,
    icons::{Icon, icon},
    t,
    theme::{self, Theme, color::SEED, metrics::DIALOG_RADIUS, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::*,
    *,
};
use std::rc::Rc;

pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;
use super::Follow;

/// The message of a dialog in its small print, centred.
pub fn small_print(text: impl Into<SharedString>) -> Text {
    Text::new(text)
        .role(Role::BodySmall)
        .align(TextAlign::Center)
}

/// Three lines with a link in each. `follow` gets the address of the one that was clicked.
#[derive(IntoElement)]
pub struct ReviewText {
    pub follow: Follow,
}

impl RenderOnce for ReviewText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        const REVIEWS: &str = "ProductHunt";
        // Every language keeps this one between quotes, for the space at its end.
        let consider = t!(if_you_love_my_work_consider)
            .trim_matches('"')
            .trim_end();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let lines = [
            (
                t!(if_you_enjoy_using_simpmusic_star_simpmusic_on_github_or_leave_a_review_on),
                REVIEWS,
                "https://www.producthunt.com/products/simpmusic",
            ),
            (
                consider,
                t!(buying_me_a_coffee),
                "https://buymeacoffee.com/maxrave",
            ),
            ("", t!(follow_me_on_x), "https://x.com/maxrave_dev"),
        ];
        div()
            .flex()
            .flex_col()
            .children(lines.map(|(words, link, address)| {
                let follow = self.follow.clone();
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap_x(px(3.))
                    .when(rtl, |d| d.flex_row_reverse())
                    .children(words.split_whitespace().map(small_print))
                    .child(
                        Behavior::new(address)
                            .role(gpui_kit::Role::Link)
                            .accessibility_label(link)
                            .cursor_pointer()
                            .on_click(move |_, window, cx| follow(address, window, cx))
                            .child(div().underline().child(small_print(link).color(rgb(SEED)))),
                    )
            }))
    }
}

/// A box to tick and what it means, the whole row taking the click.
#[derive(IntoElement)]
pub struct TickRow {
    pub id: &'static str,
    pub label: &'static str,
    pub role: Role,
    pub ticked: bool,
    /// Close together and no larger than it is; else as wide as the dialog.
    pub small: bool,
    pub turn: Act,
}

impl RenderOnce for TickRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, small, turn) = (self.id, self.small, self.turn.clone());
        let mut mark = Checkbox::new(id, self.label)
            .checked(self.ticked)
            .on_change(move |_, window, cx| {
                take_click(cx);
                turn(window, cx);
            });
        if small {
            mark = mark.dense();
        }
        let face = div()
            .relative()
            .when(!small, |face| face.w_full())
            .flex()
            .items_center()
            .gap(px(if small { 8. } else { 5. }))
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(mark)
            .child(Text::new(self.label).role(self.role));
        let turn = self.turn;
        let row = Clickable {
            id: (ElementId::from(id), "row").into(),
            label: self.label.into(),
            face,
            ink: Theme::current(cx).scheme.on_surface,
            radius: if small { 0. } else { 8. },
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| turn(window, cx))),
        }
        .render(window, cx);
        if small { row } else { row.w_full() }
    }
}

type Changed = Rc<dyn Fn(LyricsConsent, &mut Window, &mut App)>;

/// Whether to share the lyrics found, and under which name (ShareSavedLyricsDialog.kt).
#[derive(Clone, IntoElement)]
pub struct LyricsConsent {
    anonymous: bool,
    name: SharedString,
    email: SharedString,
    changed: Option<Changed>,
}

impl Default for LyricsConsent {
    fn default() -> Self {
        Self {
            anonymous: true,
            name: SharedString::default(),
            email: SharedString::default(),
            changed: None,
        }
    }
}

impl LyricsConsent {
    pub fn on_change(mut self, changed: impl Fn(Self, &mut Window, &mut App) + 'static) -> Self {
        self.changed = Some(Rc::new(changed));
        self
    }

    /// The name and the address to share them under; None for nobody's.
    pub fn contributor(&self) -> Option<(SharedString, SharedString)> {
        (!self.anonymous).then(|| (self.name.clone(), self.email.clone()))
    }
}

impl RenderOnce for LyricsConsent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = spring(
            "lyrics-contributor",
            if self.anonymous { 0_f32 } else { 1. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let change = |change: fn(&mut Self, SharedString)| {
            let consent = self.clone();
            move |text: SharedString, window: &mut Window, cx: &mut App| {
                let mut consent = consent.clone();
                change(&mut consent, text);
                if let Some(changed) = consent.changed.take() {
                    changed(consent, window, cx);
                }
            }
        };
        let turn = change(|consent, _| consent.anonymous = !consent.anonymous);
        let field = |id: &'static str, value: &SharedString, label: &'static str| {
            OutlinedTextField::new(id, value.clone(), label)
                .placeholder(label)
                .small()
        };
        let email = &self.email;
        let form = (shown > 0.).then(|| {
            let fields = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .pb(px(8.))
                .child(
                    field("contributor-name", &self.name, t!(contributor_name))
                        .on_change(change(|consent, text| consent.name = text)),
                )
                .child(
                    field("contributor-email", email, t!(contributor_email))
                        .error(!email.is_empty() && !email.contains('@'))
                        .on_change(change(|consent, text| consent.email = text)),
                );
            // It comes in from the side as it fades in.
            div().py(px(12.)).overflow_hidden().child(
                effects::group_opacity(fields, shown)
                    .relative()
                    .left(relative((shown - 1.) * 0.5)),
            )
        });
        div()
            .flex()
            .flex_col()
            .child(Text::new(t!(help_build_lyrics_database_description)).role(Role::BodySmall))
            .child(div().h(px(8.)))
            .children(form)
            .child(TickRow {
                id: "anonymous",
                label: t!(use_anonymous),
                role: Role::BodySmall,
                ticked: self.anonymous,
                small: true,
                turn: Rc::new(move |window, cx| turn(SharedString::default(), window, cx)),
            })
    }
}

/// The picture of a repository over the words about it. Without the picture there are only the words.
#[derive(IntoElement)]
pub struct RepositoryText {
    pub artwork: Entity<Artwork>,
    pub picture: SharedString,
    pub text: SharedString,
}

impl RenderOnce for RepositoryText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // As wide as a dialog lets it, and half as high.
        let width = window.viewport_size().width.min(px(560.)) - px(48.);
        let height = width / 2.;
        let scale = window.scale_factor();
        let pixels = |side: Pixels| (f32::from(side) * scale).ceil().max(1.) as u32;
        let (across, down) = (pixels(width), pixels(height));
        let url = &self.picture;
        let (image, settled) = self.artwork.update(cx, |art, cx| {
            let image = art.loaded_backdrop(url, across, down, window, cx);
            (image, art.settled(url, across, down))
        });
        div()
            .w(width)
            .flex()
            .flex_col()
            .items_center()
            .children((image.is_some() || !settled).then(|| {
                div().w(width).h(height).mb(px(14.)).children(
                    image.map(|image| Picture::Image(image).paint("repository-picture", 12.)),
                )
            }))
            .child(small_print(self.text))
    }
}

/// A picture as large as the window has room for, with the button that puts it away.
#[derive(IntoElement)]
pub struct PromoBanner {
    pub artwork: Entity<Artwork>,
    pub picture: SharedString,
    pub open: Act,
    pub close: Act,
}

impl PromoBanner {
    /// 320 across in an upright window and 360 in a wide one, less where a 9:16 picture would pass four fifths of
    /// its height.
    fn width(window: Size<Pixels>) -> f32 {
        let (width, height) = (f32::from(window.width), f32::from(window.height));
        let most: f32 = if width < height { 320. } else { 360. };
        most.min(height * 0.8 * 9. / 16.)
    }
}

impl RenderOnce for PromoBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let width = Self::width(window.viewport_size());
        let picture = self.artwork.update(cx, |art, cx| {
            art.original(&self.picture, window, cx)
                .map(|picture| width / picture.aspect)
        });
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (open, close) = (self.open, self.close);
        div()
            .relative()
            .w(px(width))
            .children(picture.map(|height| {
                Clickable {
                    id: "promo-banner".into(),
                    label: SharedString::default(),
                    face: div().relative().w(px(width)).h(px(height)).child(
                        Picture::Remote(self.artwork, self.picture)
                            .paint("promo-picture", DIALOG_RADIUS)
                            .bare(),
                    ),
                    ink: Theme::current(cx).scheme.on_surface,
                    radius: DIALOG_RADIUS,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(Box::new(move |_, window, cx| open(window, cx))),
                }
                .render(window, cx)
            }))
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .when(rtl, |d| d.left(px(12.)))
                    .when(!rtl, |d| d.right(px(12.)))
                    .child(
                        IconButton::new("promo-close", Icon::Close, "Close")
                            .glass()
                            .size(48.)
                            .on_click(move |_, window, cx| close(window, cx)),
                    ),
            )
    }
}

/// The page a step from `page` leads to, and none past either end.
pub fn turned(page: usize, pages: usize, onward: bool) -> Option<usize> {
    let to = if onward {
        page + 1
    } else {
        page.checked_sub(1)?
    };
    (to < pages).then_some(to)
}

/// What a release brought, a picture a page, in the banner's frame. The right half goes on and the left half back.
/// There is no way past it but the two buttons of the last page.
#[derive(IntoElement)]
pub struct WhatsNewCard {
    pub artwork: Entity<Artwork>,
    pub picture: SharedString,
    /// For screen readers: what a page says is part of its picture.
    pub title: SharedString,
    pub page: usize,
    pub pages: usize,
    pub has_changelog: bool,
    /// Keeps the keyboard with the card when the button that had it goes.
    pub focus: FocusHandle,
    pub turn: Rc<dyn Fn(usize, &mut Window, &mut App)>,
    /// Told whether the changelog was asked for.
    pub done: Rc<dyn Fn(bool, &mut Window, &mut App)>,
}

impl RenderOnce for WhatsNewCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Where the 720 by 1280 pictures leave room, and the ink and the paper they are drawn in.
        let width = PromoBanner::width(window.viewport_size());
        let height = width * 16. / 9.;
        let edge = width * 56. / 720.;
        let (ink, paper): (Hsla, Hsla) = (rgb(0x121214).into(), rgb(0xf2f1ed).into());
        let (page, pages) = (self.page, self.pages);
        let is_here = self.artwork.update(cx, |art, cx| {
            art.original(&self.picture, window, cx).is_some()
        });

        let half = |onward: bool| {
            let turn = self.turn.clone();
            div()
                .id(if onward {
                    "whats-new-on"
                } else {
                    "whats-new-back"
                })
                .test_support()
                .flex_1()
                .h_full()
                .when_some(turned(page, pages, onward), |half, to| {
                    half.cursor_pointer()
                        .on_click(move |_, window, cx| turn(to, window, cx))
                        // The Next button says the other one already.
                        .when(!onward, |half| {
                            half.role(gpui_kit::Role::Button).aria_label(t!(previous))
                        })
                })
        };
        let dots: Vec<_> = (0..pages)
            .map(|index| {
                let is_current = index == page;
                let across = spring(
                    ElementId::from(("whats-new-dot", index)),
                    if is_current { 16. } else { 6. },
                    Motion::Default.spring(),
                    window,
                    cx,
                );
                div()
                    .w(px(across))
                    .h(px(6.))
                    .rounded_full()
                    .bg(paper.opacity(if is_current { 1. } else { 0.38 }))
            })
            .collect();

        let mut button = |id: &'static str, label: &'static str, filled: bool, click: Click| {
            let content = if filled { ink } else { paper };
            let face = div()
                .relative()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_h(px(32.))
                .px(px(14.))
                .rounded_full()
                .bg(paper.opacity(if filled { 1. } else { 0. }))
                .when(!filled, |face| {
                    face.child(
                        state_shape(16.)
                            .border_1()
                            .border_color(paper.opacity(0.45)),
                    )
                })
                .child(
                    Text::new(label)
                        .role(Role::TitleSmall)
                        .color(content)
                        .lines(1),
                )
                // Close leads nowhere.
                .children(
                    (id != "whats-new-close").then(|| icon(Icon::ArrowForward, 16., content)),
                );
            // A press on it is none on the half beneath.
            over_picture(
                Clickable {
                    id: id.into(),
                    label: label.into(),
                    face,
                    ink: content,
                    radius: 16.,
                    dense: false,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(click),
                }
                .render(window, cx),
            )
        };
        let buttons = if let Some(to) = turned(page, pages, true) {
            let turn = self.turn.clone();
            vec![button(
                "whats-new-next",
                t!(next),
                true,
                Box::new(move |_, window, cx| turn(to, window, cx)),
            )]
        } else {
            let (changelog, close) = (self.done.clone(), self.done.clone());
            let changelog = self.has_changelog.then(|| {
                button(
                    "whats-new-changelog",
                    t!(full_changelog),
                    true,
                    Box::new(move |_, window, cx| changelog(true, window, cx)),
                )
            });
            let close = button(
                "whats-new-close",
                t!(customactivityoncrash_error_activity_error_details_close),
                !self.has_changelog,
                Box::new(move |_, window, cx| close(false, window, cx)),
            );
            changelog.into_iter().chain([close]).collect()
        };

        let card = div()
            .id("whats-new-card")
            .test_support()
            .track_focus(&self.focus)
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(px(DIALOG_RADIUS))
            .overflow_hidden()
            .bg(ink)
            .child(
                div()
                    .id("whats-new-page")
                    .absolute()
                    .inset_0()
                    .role(gpui_kit::Role::Image)
                    .aria_label(self.title)
                    .child(
                        Picture::Remote(self.artwork, self.picture)
                            .paint(("whats-new-picture", page), DIALOG_RADIUS)
                            .bare()
                            .fade(0.2),
                    ),
            )
            .when(!is_here, |card| {
                card.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(LoadingIndicator::new("whats-new-loading")),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .child(half(false))
                    .child(half(true)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(height * 81. / 1280. - 3.))
                    .right(px(edge))
                    .flex()
                    .gap(px(5.))
                    .children(dots),
            )
            .child(
                div()
                    .absolute()
                    .left(px(edge))
                    .right(px(edge))
                    // A button is 48 high to the touch and 32 to the eye.
                    .top(px(height * 507. / 1280. - 8.))
                    .flex()
                    .flex_wrap()
                    .gap_x(px(6.))
                    .children(buttons),
            );
        // It is dark in every theme.
        theme::scoped(Theme::current(cx).force_dark(), card)
    }
}

#[cfg(test)]
mod tests {
    use super::{PromoBanner, turned};
    use gpui_kit::{px, size};

    #[test]
    fn a_banner_is_as_wide_as_its_window_allows() {
        let width = |w: f32, h: f32| PromoBanner::width(size(px(w), px(h)));
        assert_eq!(width(1500., 860.), 360.);
        assert_eq!(width(700., 900.), 320.);
        assert_eq!(width(1000., 700.), 315.);
    }

    #[test]
    fn a_step_leads_to_the_page_beside_and_never_out() {
        assert_eq!(turned(0, 9, true), Some(1));
        assert_eq!(turned(0, 9, false), None);
        assert_eq!(turned(7, 9, true), Some(8));
        assert_eq!(turned(8, 9, true), None);
        assert_eq!(turned(8, 9, false), Some(7));
        assert_eq!(turned(0, 1, true), None);
    }
}

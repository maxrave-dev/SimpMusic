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

//! What stands around the cards (WrappedScreen.kt, WrappedNotEnoughDataScreen.kt).

use super::{Covers, poster};
use crate::{
    artwork::Artwork,
    components::{
        button::{Button, ButtonKind, Clickable},
        drawing::{Pen, Words},
        icon_button::IconButton,
        progress::Progress,
        share::SharedPicture,
        stats::row,
        text::Text,
    },
    effects,
    i18n::figures,
    icons::{Icon, icon},
    models::wrapped::{REQUIRED_DAYS, WrappedCard, WrappedYear},
    t,
    theme::{Theme, color::SEED, motion::fade_color, typography::Role},
};
use gpui_kit::*;
use std::rc::Rc;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

const PAD: f32 = 20.;

/// The reel's colours: a dark scheme of the top song's artwork, at one text size since its cards are shared.
pub fn stage(artwork: Option<u32>, window: &mut Window, cx: &mut App) -> Theme {
    let seed = rgb(artwork.unwrap_or(SEED)).into();
    let seed = Rgba::from(fade_color("wrapped-seed", seed, 800, window, cx));
    let [r, g, b] = [seed.r, seed.g, seed.b].map(|part| (part * 255.).round() as u8);
    let mut theme = Theme::current(cx)
        .force_dark()
        .from_artwork(u32::from_be_bytes([0, r, g, b]));
    theme.appearance.text_scale = 1.;
    theme
}

fn eyebrow(text: &str, width: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let mut pen = Pen::new(Theme::current(cx), window, cx);
    let words = Words::new(Role::BodySmall, &pen.theme)
        .bold()
        .tracking(0.22)
        .text(&text.to_uppercase());
    let block = words
        .lay(width, usize::MAX, pen.window, pen.cx)
        .within(width);
    pen.text(&block, 0., 0.);
    pen.finish(width, block.height).view()
}

/// One bar a card: the ones gone by full, the one shown as far as it has run.
#[derive(IntoElement)]
pub struct ReelSegments {
    pub count: usize,
    pub current: usize,
    pub progress: f32,
}
impl RenderOnce for ReelSegments {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        div()
            .w_full()
            .px(px(14.))
            .flex()
            .gap(px(3.))
            .children((0..self.count).map(|index| {
                let progress = match index.cmp(&self.current) {
                    std::cmp::Ordering::Less => 1.,
                    std::cmp::Ordering::Equal => self.progress,
                    std::cmp::Ordering::Greater => 0.,
                };
                div().flex_1().min_w_0().child(
                    Progress::linear(("reel-segment", index), t!(wrapped))
                        .stroke(3.)
                        .color(ink)
                        .track_color(ink.opacity(0.24))
                        .gap(0.)
                        .without_stop()
                        .progress(progress),
                )
            }))
    }
}

/// The year, and the way out.
#[derive(IntoElement)]
pub struct ReelHeader {
    year: i16,
    width: f32,
    close: Act,
}
impl ReelHeader {
    pub const HEIGHT: f32 = 72.;
    /// Where the bars stand in it.
    pub const SEGMENTS: f32 = 12.;

    pub fn new(year: i16, width: f32, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            year,
            width,
            close: Rc::new(close),
        }
    }
}
impl RenderOnce for ReelHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        let close = self.close;
        let title = t!(wrapped_year, self.year);
        let name = eyebrow(&title, self.width - 2. * PAD - 48., window, cx);
        row(cx)
            .w_full()
            .h(px(Self::HEIGHT))
            .pt(px(24.))
            .px(px(PAD))
            .items_center()
            .child(div().flex_1().min_w_0().child(name))
            .child(
                div().occlude().rounded_full().child(
                    IconButton::new("reel-close", Icon::Close, t!(cancel))
                        .glass()
                        .size(48.)
                        .color(ink)
                        .on_click(move |_, window, cx| close(window, cx)),
                ),
            )
    }
}

/// Keeps the header's words readable over whatever covers a year has.
#[derive(IntoElement)]
pub struct ReelScrim;
impl RenderOnce for ReelScrim {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ground = Theme::current(cx).scheme.background;
        let part = |height: f32, from: f32, to: f32| {
            div().w_full().h(px(height)).bg(linear_gradient(
                180.,
                linear_color_stop(ground.opacity(from), 0.),
                linear_color_stop(ground.opacity(to), 1.),
            ))
        };
        // The bands meet on a whole pixel, or a line would show between them.
        let scale = window.scale_factor();
        let middle = (118. * 0.52 * scale).round() / scale;
        div()
            .w_full()
            .child(part(middle, 0.62, 0.28))
            .child(part(118. - middle, 0.28, 0.))
    }
}

/// What a tap does, and the picture of the card above.
#[derive(IntoElement)]
pub struct ReelFooter {
    first: bool,
    share: Act,
}
impl ReelFooter {
    pub const HEIGHT: f32 = 74.;

    pub fn new(first: bool, share: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            first,
            share: Rc::new(share),
        }
    }
}
impl RenderOnce for ReelFooter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        let share = self.share;
        let hint = if self.first {
            t!(wrapped_tap_to_begin)
        } else {
            t!(wrapped_tap_to_continue)
        };
        let pill = Clickable {
            id: "reel-share".into(),
            label: t!(wrapped_share).into(),
            face: row(cx)
                .relative()
                .h(px(40.))
                .px(px(18.))
                .gap(px(8.))
                .items_center()
                .child(icon(Icon::Share, 15., ink))
                .child(Text::new(t!(wrapped_share)).role(Role::TitleSmall).lines(1)),
            ink,
            radius: 20.,
            dense: true,
            disabled: false,
            glass: true,
            checked: None,
            click: Some(Box::new(move |_, window, cx| share(window, cx))),
        };
        row(cx)
            .w_full()
            .h(px(Self::HEIGHT))
            .px(px(24.))
            .pb(px(34.))
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(hint).role(Role::BodySmall)),
            )
            .child(
                div()
                    .occlude()
                    .rounded_full()
                    .child(pill.render(window, cx)),
            )
    }
}

/// The last card: the year on one picture, and the two things to do with it.
pub struct WrappedPoster {
    pub heading: SharedPicture,
    pub picture: SharedPicture,
}
impl WrappedPoster {
    /// How large the poster stands on a card this size.
    fn size((width, height): (f32, f32), above: f32) -> (f32, f32) {
        let room = height - above - ReelFooter::HEIGHT;
        let height = room.min(width / poster::ASPECT).max(1.);
        (height * poster::ASPECT, height)
    }

    pub fn draw(
        year: &WrappedYear,
        art: &Entity<Artwork>,
        covers: &mut Covers,
        size: (f32, f32),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let mut none = Covers::default();
        let theme = Theme::current(cx);
        let mut face = super::Face::new(theme, art.clone(), &mut none, size, window, cx);
        let above = face.heading(t!(wrapped_share_title));
        let heading = face.finish();
        let size = Self::size(size, above);
        Self {
            heading,
            picture: super::picture(WrappedCard::Share, year, art, covers, size, window, cx),
        }
    }

    pub fn view(
        self,
        save: impl Fn(&mut Window, &mut App) + 'static,
        share: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> impl IntoElement {
        let button = |id: &'static str, symbol, label: &'static str, kind| {
            Button::new(id, label)
                .kind(kind)
                .leading_icon(symbol)
                .role(Role::TitleSmall)
                .height(43.5)
        };
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .justify_end()
            .child(div().absolute().inset_0().child(self.heading.view()))
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .child(self.picture.view()),
            )
            .child(
                row(cx)
                    .w_full()
                    .h(px(ReelFooter::HEIGHT))
                    .flex_shrink_0()
                    .justify_center()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div().occlude().child(
                            button(
                                "reel-save",
                                Icon::Download,
                                t!(wrapped_save),
                                ButtonKind::Filled,
                            )
                            .on_click(move |_, window, cx| save(window, cx)),
                        ),
                    )
                    .child(
                        div().occlude().child(
                            button(
                                "reel-send",
                                Icon::Share,
                                t!(wrapped_share),
                                ButtonKind::Tonal,
                            )
                            .on_click(move |_, window, cx| share(window, cx)),
                        ),
                    ),
            )
    }
}

/// The page of a year that does not hold enough to say anything true.
#[derive(IntoElement)]
pub struct TooEarly {
    days: i64,
    back: Act,
}
impl TooEarly {
    pub fn new(days: i64, back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            days,
            back: Rc::new(back),
        }
    }
}
impl RenderOnce for TooEarly {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let title = Role::TitleSmall.resolve(&theme, None, None).color;
        let scheme = theme.scheme;
        let (arrow, button) = (self.back.clone(), self.back);
        let days = t!(wrapped_not_enough_days, figures::count(self.days));
        let sentence = t!(wrapped_not_enough_body, days.as_str());
        let space = |height: f32| div().h(px(height)).flex_shrink_0();
        let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();
        let body = Emphasis {
            sentence,
            part: days,
        }
        .render(scheme.on_surface, window, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                crate::components::pad_inline(row(cx), 12., 20., rtl)
                    .w_full()
                    .flex_shrink_0()
                    .pt(px(12.))
                    .items_center()
                    .gap(px(14.))
                    .child(
                        IconButton::back("wrapped-back")
                            .color(scheme.on_surface)
                            .on_click(move |_, window, cx| arrow(window, cx)),
                    )
                    .child(Text::new(t!(wrapped)).role(Role::TitleMedium)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(32.))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .child(Text::new(t!(wrapped_not_enough_title)).role(Role::TitleLarge))
                    .child(space(12.))
                    .child(body)
                    .child(space(28.))
                    .child(
                        Progress::linear("wrapped-days", t!(wrapped_not_enough_title))
                            .stroke(6.)
                            .track_color(scheme.on_surface.opacity(0.24))
                            .gap(0.)
                            .without_stop()
                            .progress(self.days as f32 / REQUIRED_DAYS as f32),
                    )
                    .child(space(9.))
                    .child(
                        Text::new(t!(
                            wrapped_not_enough_progress,
                            figures::count(self.days),
                            figures::count(REQUIRED_DAYS)
                        ))
                        .role(Role::BodySmall),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .px(px(32.))
                    .pb(px(46.))
                    .child(
                        Button::new("wrapped-analytics", t!(wrapped_open_analytics))
                            .kind(ButtonKind::Tonal)
                            .role(Role::TitleSmall)
                            .color(title)
                            .height(48.)
                            .fill_width()
                            .on_click(move |_, window, cx| button(window, cx)),
                    ),
            )
    }
}

/// A sentence in the body's colour with one part of it in another.
struct Emphasis {
    sentence: String,
    part: String,
}
impl Emphasis {
    fn render(self, ink: Hsla, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let style = Role::BodyMedium.resolve(&Theme::current(cx), None, None);
        let start = self
            .sentence
            .find(&self.part)
            .unwrap_or(self.sentence.len());
        let end = (start + self.part.len()).min(self.sentence.len());
        let runs = [0..start, start..end, end..self.sentence.len()]
            .into_iter()
            .enumerate()
            .filter(|(_, part)| !part.is_empty())
            .map(|(index, part)| {
                let mut run = style.run(&self.sentence[part]);
                if index == 1 {
                    run.color = ink;
                }
                run
            })
            .collect::<Vec<_>>();
        style
            .style(div().w_full(), &self.sentence, window, cx)
            .child(StyledText::new(self.sentence).with_runs(runs))
    }
}

/// The reel's floor, which its glass is drawn over.
pub fn floor(cx: &App) -> Div {
    let ground = Theme::current(cx).scheme.background;
    effects::clip_corners(div().size_full().relative(), 0.).bg(ground)
}

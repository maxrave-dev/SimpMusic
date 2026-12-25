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

//! A podcast's page: its header and one of its episodes (PodcastsScreen.kt).

use super::{
    Click,
    button::Clickable,
    collection::white,
    heart::HeartCheckBox,
    icon_button::IconButton,
    media_card::{MenuAction, item_button},
    pad_inline,
    progress::Progress,
    state_shape, take_click,
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::{self, ControlInteraction},
    icons::Icon,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

type Action = Box<dyn Fn(&mut Window, &mut App)>;

/// The name a podcast's queue goes by.
pub fn queue_name(title: &str) -> String {
    format!("Podcast \"{title}\"")
}

/// "1 h 12 min", "12 min" or "40 sec" (AnalyticsFormat.kt formatListeningTime).
pub fn listening_time(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    if hours > 0 {
        t!(listening_time_hours_minutes, hours, minutes)
    } else if minutes > 0 {
        t!(listening_time_minutes, minutes)
    } else {
        t!(listening_time_seconds, seconds)
    }
}

#[derive(IntoElement)]
pub struct PodcastHeader {
    pub title: SharedString,
    pub author: SharedString,
    pub author_picture: Picture,
    pub picture: Picture,
    /// The cover is 250 high and as wide as the picture then is.
    pub aspect: f32,
    pub accent: Hsla,
    pub favorite: bool,
    pub back: Action,
    pub open_author: Action,
    pub play: Action,
    pub like: Action,
    pub shuffle: Action,
    pub share: Action,
}
impl RenderOnce for PodcastHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let black: Hsla = rgb(0x000000).into();
        let primary = Theme::current(cx).scheme.primary;
        let click = |action: Action| -> Click { Box::new(move |_, window, cx| action(window, cx)) };
        let button = |id: &'static str, symbol, label: &'static str, action: Action| {
            IconButton::new(id, symbol, label)
                .size(36.)
                .dense()
                .fill()
                .color(white())
                .on_click(move |_, window, cx| action(window, cx))
        };
        let author = Clickable {
            id: "podcast-author".into(),
            label: self.author.clone(),
            face: div()
                .relative()
                .py(px(1.))
                .child(Text::new(self.author).role(Role::LabelSmall).color(white())),
            ink: primary,
            radius: 12.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(click(self.open_author)),
        }
        .render(window, cx);
        let like = self.like;
        let backdrop = effects::clip_corners(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(260.))
                .overflow_hidden()
                .child(div().absolute().inset_0().child(effects::angled_tint(
                    self.accent,
                    black,
                    25.,
                )))
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(180.))
                        .child(effects::scrim(black.opacity(0.), black)),
                ),
            8.,
        );
        let back = self.back;
        div()
            .id("podcast-header")
            .test_support()
            .relative()
            .w_full()
            .child(backdrop)
            .child(
                div()
                    .p(px(16.))
                    .flex()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        IconButton::new("back", Icon::ArrowBackIosNew, "Back")
                            .color(white())
                            .on_click(move |_, window, cx| back(window, cx)),
                    ),
            )
            .child(
                div().w_full().flex().justify_center().child(
                    div()
                        .h(px(250.))
                        .w(px(250. * self.aspect))
                        .max_w_full()
                        .child(self.picture.paint("collection-cover", 4.).row(false)),
                ),
            )
            .child(
                div()
                    .px(px(32.))
                    .pt(px(25.))
                    .child(
                        Text::new(self.title)
                            .role(Role::TitleLarge)
                            .color(white())
                            .clipped(2),
                    )
                    .child(
                        div()
                            .mt(px(8.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(
                                div()
                                    .size(px(25.))
                                    .flex_shrink_0()
                                    .child(self.author_picture.paint("author", 12.5).row(false)),
                            )
                            .child(author),
                    )
                    .child(
                        div()
                            .my(px(8.))
                            .child(Text::new(t!(podcasts)).role(Role::BodyMedium)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(button("page-play", Icon::PlayCircle, "Play", self.play))
                            .child(
                                HeartCheckBox::new("page-like", self.favorite)
                                    .size(32.)
                                    .tint(white())
                                    .on_click(move |_, window, cx| like(window, cx)),
                            )
                            .child(div().flex_1())
                            .child(button(
                                "page-shuffle",
                                Icon::Shuffle,
                                t!(shuffle),
                                self.shuffle,
                            ))
                            .child(div().w(px(5.)))
                            .child(button("page-share", Icon::Share, t!(share), self.share)),
                    ),
            )
    }
}

/// One episode: when it came out, how long it is and how much is left of it once it was started.
#[derive(IntoElement)]
pub struct EpisodeRow {
    id: ElementId,
    title: SharedString,
    day: Option<SharedString>,
    length: Option<SharedString>,
    description: Option<SharedString>,
    picture: Picture,
    stopped: Option<(i64, i64)>,
    open: Option<Click>,
    menu: Option<MenuAction>,
}
impl EpisodeRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, picture: Picture) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            day: None,
            length: None,
            description: None,
            picture,
            stopped: None,
            open: None,
            menu: None,
        }
    }
    pub fn facts(mut self, day: Option<SharedString>, length: Option<SharedString>) -> Self {
        self.day = day;
        self.length = length;
        self
    }
    pub fn description(mut self, text: Option<SharedString>) -> Self {
        self.description = text;
        self
    }
    /// Where it stopped and how long it is, in milliseconds.
    pub fn stopped(mut self, at: Option<(i64, i64)>) -> Self {
        self.stopped = at;
        self
    }
    pub fn on_open(mut self, open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Box::new(open));
        self
    }
    pub fn on_menu(mut self, menu: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.menu = Some(Rc::new(move |_, window, cx| menu(window, cx)));
        self
    }
}
impl RenderOnce for EpisodeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let line = |text: SharedString, slot, role, color| {
            let text = Text::new(text).role(role).color(color).lines(1).marquee(
                (self.id.clone(), slot),
                u32::MAX,
                Duration::from_millis(1200),
            );
            div().flex().when(rtl, |d| d.justify_end()).child(text)
        };
        let left = self
            .stopped
            .map(|(at, length)| t!(episode_time_left, listening_time((length - at) / 1000)));
        let facts = [self.day, self.length, left.clone().map(SharedString::from)]
            .into_iter()
            .flatten()
            .filter(|fact| !fact.is_empty())
            .collect::<Vec<_>>()
            .join(" • ");
        let bar = self
            .stopped
            .filter(|(_, length)| *length > 0)
            .map(|(at, length)| {
                div().pt(px(6.)).child(
                    Progress::linear((self.id.clone(), "heard"), left.unwrap_or_default())
                        .stroke(3.)
                        .gap(0.)
                        .without_stop()
                        .color(c.primary)
                        .track_color(c.outline_variant)
                        .progress(at as f32 / length as f32),
                )
            });
        let words = pad_inline(div(), 20., 10., rtl)
            .flex_1()
            .min_w_0()
            .self_center()
            .child(line(
                self.title.clone(),
                "title",
                Role::LabelMedium,
                c.on_surface,
            ))
            .child(line(
                facts.into(),
                "facts",
                Role::BodyMedium,
                c.on_surface_variant,
            ))
            .children(
                self.description
                    .map(|text| line(text, "description", Role::BodyMedium, c.on_surface_variant)),
            )
            .children(bar);
        let more = self.menu.clone().map(|menu| {
            IconButton::new((self.id.clone(), "more"), Icon::MoreVert, t!(more))
                .color(white())
                .on_click(move |_, window, cx| {
                    take_click(cx);
                    menu(window.mouse_position(), window, cx);
                })
        });
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let layer = interaction.layer(state_shape(0.), theme.content, window, cx);
        let face = div()
            .relative()
            .w_full()
            .py(px(10.))
            .px(px(15.))
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .child(div().w(px(10.)).flex_shrink_0())
            .child(
                div()
                    .size(px(50.))
                    .flex_shrink_0()
                    .child(self.picture.paint((self.id.clone(), "art"), 0.).row(true)),
            )
            .child(words)
            .children(more)
            .child(layer);
        item_button(
            self.id,
            self.title,
            face,
            self.open,
            self.menu,
            None,
            &interaction,
            window,
            cx,
        )
        .w_full()
    }
}

#[cfg(test)]
mod tests {
    use super::listening_time;

    #[::core::prelude::v1::test]
    fn listening_time_names_its_two_largest_units() {
        assert_eq!(listening_time(-5), "0 sec");
        assert_eq!(listening_time(59), "59 sec");
        assert_eq!(listening_time(60), "1 min");
        assert_eq!(listening_time(3_599), "59 min");
        assert_eq!(listening_time(4_380), "1 h 13 min");
    }
}

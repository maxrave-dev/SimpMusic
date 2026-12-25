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

//! What a playlist made in the app has and YouTube's do not (LocalPlaylistScreen.kt).

use super::{
    Click,
    badge::Badge,
    button::{Button, ButtonKind, Clickable},
    collection::white,
    divider::Divider,
    icon_button::IconButton,
    media_card::item_button,
    pad_inline,
    progress::{AudioPlayingIndicator, animation_seconds},
    reveal::{Crossfade, Reveal},
    state_shape,
    states::LoadingIndicator,
    take_click,
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::ControlInteraction,
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        color::lerp,
        motion::{Motion, compose_tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::*,
    *,
};
use std::time::Duration;

/// "Created at 09:05 - 07 January 2026": the month is English in every language.
pub fn created_at(moment: &str) -> String {
    let moment = moment
        .parse::<jiff::civil::DateTime>()
        .map(|moment| moment.strftime("%H:%M - %d %B %Y").to_string());
    t!(created_at, moment.unwrap_or_default())
}

/// Shows what YouTube suggests for the playlist. Two colours run through it and back for as long as it is there.
#[derive(IntoElement)]
pub struct SuggestButton(Click);
impl SuggestButton {
    pub fn new(click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(Box::new(click))
    }
}
impl RenderOnce for SuggestButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // From -1.5 to 1.5 times its width in 5 seconds, and the same way back.
        let turn = animation_seconds("suggest-colours".into(), window, cx) / 5. % 2.;
        let at = 3. * (1. - (turn - 1.).abs()) - 1.5;
        Clickable {
            id: "page-suggest".into(),
            label: t!(suggest).into(),
            face: div()
                .relative()
                .size(px(40.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .child(two_coloured(Icon::TipsAndUpdates, 24., at)),
            ink: Theme::current(cx).content,
            radius: 20.,
            dense: false,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.0),
        }
        .render(window, cx)
    }
}

/// An icon under a gradient from its corner to the opposite one, `at` its own widths to the right.
fn two_coloured(symbol: Icon, size: f32, at: f32) -> impl IntoElement {
    // The engine paints an icon in one colour, so it is painted a cell at a time.
    const CELLS: usize = 8;
    let [from, to]: [Hsla; 2] = [0x4c82ef, 0xd96570].map(|color| rgb(color).into());
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let cell = bounds.size.width / CELLS as f32;
            for index in 0..CELLS * CELLS {
                let (column, row) = ((index % CELLS) as f32, (index / CELLS) as f32);
                let across = (column + row + 1.) / CELLS as f32 - at;
                let color = lerp(from, to, (across / 2.).clamp(0., 1.));
                let part = Bounds::new(
                    bounds.origin + point(cell * column, cell * row),
                    gpui_kit::size(cell, cell),
                );
                window.with_content_mask(Some(ContentMask { bounds: part }), |window| {
                    let _ = window.paint_svg(
                        bounds,
                        symbol.name().into(),
                        None,
                        TransformationMatrix::unit(),
                        color,
                        cx,
                    );
                });
            }
        },
    )
    .size(px(size))
}

/// One suggested song, with the plus that puts it in the playlist (FullWidthItems.kt SuggestItems).
#[derive(IntoElement)]
pub struct SuggestedSong {
    id: ElementId,
    title: SharedString,
    artists: SharedString,
    picture: Picture,
    playing: bool,
    live: bool,
    open: Option<Click>,
    add: Option<Click>,
}
impl SuggestedSong {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        artists: impl Into<SharedString>,
        picture: Picture,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            artists: artists.into(),
            picture,
            playing: false,
            live: false,
            open: None,
            add: None,
        }
    }
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }
    pub fn on_open(mut self, open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Box::new(open));
        self
    }
    pub fn on_add(mut self, add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.add = Some(Box::new(add));
        self
    }
}
impl RenderOnce for SuggestedSong {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let playing = transition(
            (self.id.clone(), "playing"),
            f32::from(self.playing),
            compose_tween(300),
            window,
            cx,
        );
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let hovered = interaction.hovered(cx);
        let line = |text: SharedString, slot, role, color| {
            Text::new(text)
                .role(role)
                .color(color)
                .marquee_timing(
                    (self.id.clone(), slot),
                    u32::MAX,
                    30.,
                    Duration::from_millis(1200),
                )
                .hovered(hovered)
        };
        let layer = |shown: f32| div().absolute().inset_0().layer_opacity(shown);
        let art = div()
            .relative()
            .size(px(40.))
            .flex_shrink_0()
            .children((playing < 1.).then(|| {
                let picture = self.picture.paint((self.id.clone(), "art"), 4.).row(true);
                layer(1. - playing).child(picture)
            }))
            .children((playing > 0.).then(|| {
                layer(playing).child(AudioPlayingIndicator::new((self.id.clone(), "audio")))
            }));
        let words = pad_inline(div(), 12., 10., rtl)
            .flex_1()
            .min_w_0()
            .child(div().flex().when(rtl, |d| d.justify_end()).child(line(
                self.title.clone(),
                "title",
                Role::TitleSmall,
                white(),
            )))
            .child(
                div()
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .when(self.live, |d| {
                        d.child(
                            pad_inline(div(), 0., 6., rtl)
                                .flex_shrink_0()
                                .child(Badge::Live),
                        )
                    })
                    .child(div().min_w_0().child(line(
                        self.artists,
                        "artists",
                        Role::BodySmall,
                        white().opacity(0.77),
                    ))),
            );
        let add = self.add.map(|add| {
            IconButton::new((self.id.clone(), "add"), Icon::Add, t!(add_to_a_playlist))
                .color(white())
                .on_click(move |event, window, cx| {
                    take_click(cx);
                    add(event, window, cx);
                })
        });
        let ripple = interaction.layer(state_shape(0.), theme.content, window, cx);
        let face = div()
            .relative()
            .w_full()
            .py(px(6.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(art)
            .child(words)
            .children(add)
            .child(ripple);
        item_button(
            self.id,
            self.title,
            face,
            self.open,
            None,
            None,
            &interaction,
            window,
            cx,
        )
        .w_full()
    }
}

/// What YouTube suggests, folded away until the page's own button opens it.
#[derive(IntoElement)]
pub struct Suggestions {
    open: bool,
    loading: bool,
    songs: Vec<SuggestedSong>,
    reload: Click,
}
impl Suggestions {
    pub fn new(
        open: bool,
        loading: bool,
        songs: Vec<SuggestedSong>,
        reload: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            open,
            loading,
            songs,
            reload: Box::new(reload),
        }
    }
}
impl RenderOnce for Suggestions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let songs = if self.loading {
            div()
                .h(px(200.))
                .flex()
                .items_center()
                .justify_center()
                .child(LoadingIndicator::new("suggestions-loading"))
        } else {
            div().children(self.songs)
        };
        let reload = self.reload;
        let panel = div()
            .id("suggestions")
            .test_support()
            .py(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        div()
                            .flex_1()
                            .py(px(8.))
                            .child(Text::new(t!(suggest)).role(Role::BodyLarge).color(white())),
                    )
                    .child(
                        div().px(px(8.)).child(
                            Button::new("suggest-reload", t!(reload))
                                .kind(ButtonKind::Text)
                                .color(white())
                                .on_click(move |event, window, cx| reload(event, window, cx)),
                        ),
                    ),
            )
            .child(div().pt(px(8.)).pb(px(12.)).child(Crossfade::new(
                "suggestions-shown",
                self.loading.into(),
                songs,
            )))
            .child(Divider::gray());
        Reveal::new("suggestions-open", self.open, panel)
    }
}

/// The order the songs are in, and at the other end the button that lets them be moved by hand.
#[derive(IntoElement)]
pub struct OrderBar {
    order: SharedString,
    /// They stand in the order they were given by hand, so they can be moved.
    custom: bool,
    moving: bool,
    choose: Click,
    arrange: Click,
}
impl OrderBar {
    pub fn new(
        order: impl Into<SharedString>,
        custom: bool,
        moving: bool,
        choose: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        arrange: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            order: order.into(),
            custom,
            moving,
            choose: Box::new(choose),
            arrange: Box::new(arrange),
        }
    }
}
impl RenderOnce for OrderBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let label = format!("{}: {}", t!(sort_by), self.order);
        let order = Clickable {
            id: "page-sort".into(),
            label: "Sort playlist".into(),
            face: div()
                .relative()
                .px(px(14.))
                .py(px(8.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded_full()
                .bg(white().opacity(0.12))
                .when(rtl, |d| d.flex_row_reverse())
                .child(icon(Icon::Sort, 20., white()))
                .child(Text::new(label).role(Role::BodySmall).color(white())),
            ink: white(),
            radius: 18.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.choose),
        }
        .render(window, cx);
        let shown = spring(
            "arrange-shown",
            f32::from(self.custom),
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let arrange = self.arrange;
        let word = if self.moving { "Done" } else { "Change order" };
        div()
            .flex()
            .items_start()
            .justify_between()
            .when(rtl, |d| d.flex_row_reverse())
            .child(order)
            .children((shown > 0.).then(|| {
                div().layer_opacity(shown).child(
                    Button::new("page-arrange", word)
                        .kind(ButtonKind::Text)
                        .role(Role::BodySmall)
                        .color(white())
                        .on_click(move |event, window, cx| arrange(event, window, cx)),
                )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::created_at;

    #[test]
    fn the_day_a_playlist_was_made_is_read_with_and_without_seconds() {
        let said = "Created at 09:05 - 07 January 2026";
        assert_eq!(created_at("2026-01-07T09:05"), said);
        assert_eq!(created_at("2026-01-07T09:05:41.123456"), said);
        assert_eq!(created_at(""), "Created at ");
    }
}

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

//! The figures of the Analytics page and the controls around them (AnalyticsScreen.kt).

use super::{Click, button::Clickable, section_header::SectionHeaderButton, text::Text};
use crate::{
    i18n::figures,
    icons::{Icon, icon},
    models::analytics::{Milestone, MilestoneKind},
    t,
    theme::{Theme, color::SEED, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};

/// The app's accent, whatever the artwork makes of the page.
pub(super) fn accent() -> Hsla {
    rgb(SEED).into()
}

/// The name over a block, what it adds up to, and the way to all of it.
#[derive(IntoElement)]
pub struct Heading {
    title: SharedString,
    trailing: Option<SharedString>,
    more: Option<(ElementId, Click)>,
}
impl Heading {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            trailing: None,
            more: None,
        }
    }
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }
    pub fn on_more(
        mut self,
        id: impl Into<ElementId>,
        more: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.more = Some((id.into(), Box::new(more)));
        self
    }
}
impl RenderOnce for Heading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        row(cx)
            .w_full()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.title).role(Role::LabelMedium).color(ink)),
            )
            .children(
                self.trailing
                    .map(|text| Text::new(text).role(Role::BodySmall).lines(1)),
            )
            .children(
                self.more
                    .map(|(id, more)| SectionHeaderButton::new(id, t!(more), more)),
            )
    }
}

/// A row that turns round where reading does.
pub(super) fn row(cx: &App) -> Div {
    div()
        .flex()
        .when(LayoutDirection::global(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        })
}

/// What a figure was a period ago, in percent.
fn change(change: i64, role: Role) -> Text {
    Text::new(figures::signed_percent(change))
        .role(role)
        .color(accent())
        .lines(1)
}

/// The song the period was spent with, in white beside its artwork.
#[derive(IntoElement)]
pub struct TopSong {
    title: SharedString,
    about: SharedString,
}
impl TopSong {
    pub fn new(title: impl Into<SharedString>, about: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
        }
    }
}
impl RenderOnce for TopSong {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                Text::new(t!(top_song))
                    .role(Role::TitleLarge)
                    .color(white())
                    .lines(1),
            )
            .child(
                Text::new(self.title)
                    .role(Role::LabelMedium)
                    .color(accent())
                    .lines(1),
            )
            .child(Text::new(self.about).role(Role::BodyMedium).lines(1))
    }
}

/// The same, along the bottom of an artwork that fills the page's width.
#[derive(IntoElement)]
pub struct TopSongBanner {
    title: SharedString,
    artists: SharedString,
    time: SharedString,
}
impl TopSongBanner {
    pub fn new(
        title: impl Into<SharedString>,
        artists: impl Into<SharedString>,
        time: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            artists: artists.into(),
            time: time.into(),
        }
    }
}
impl RenderOnce for TopSongBanner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_background;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let column = || div().flex().flex_col().gap(px(8.));
        column()
            .child(
                Text::new(t!(top_song))
                    .role(Role::TitleLarge)
                    .color(ink)
                    .lines(1),
            )
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                Text::new(self.title)
                                    .role(Role::LabelMedium)
                                    .color(ink)
                                    .lines(1),
                            )
                            .child(Text::new(self.artists).role(Role::BodyMedium).lines(1)),
                    )
                    .child(
                        column()
                            .flex_shrink_0()
                            .when(!rtl, |el| el.items_end())
                            .when(rtl, |el| el.items_start())
                            .child(
                                Text::new(t!(listened_time))
                                    .role(Role::BodyMedium)
                                    .color(ink)
                                    .lines(1),
                            )
                            .child(
                                Text::new(self.time)
                                    .role(Role::BodyLarge)
                                    .color(accent())
                                    .lines(1),
                            ),
                    ),
            )
    }
}

/// The plays of a period, and how they moved.
#[derive(IntoElement)]
pub struct PlayCount {
    plays: i64,
    change: Option<i64>,
}
impl PlayCount {
    pub fn new(plays: i64, change: Option<i64>) -> Self {
        Self { plays, change }
    }
}
impl RenderOnce for PlayCount {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let column = || div().flex().flex_col().gap(px(2.));
        row(cx)
            .w_full()
            .items_end()
            .gap(px(16.))
            .child(
                column()
                    .child(
                        Text::new(self.plays.to_string())
                            .role(Role::TitleLarge)
                            .color(white())
                            .lines(1),
                    )
                    .child(Text::new(t!(songs_played)).role(Role::BodyMedium).lines(1)),
            )
            .children(self.change.map(|moved| {
                column()
                    .pb(px(4.))
                    .child(change(moved, Role::LabelSmall))
                    .child(
                        Text::new(t!(analytics_vs_previous))
                            .role(Role::BodySmall)
                            .lines(1),
                    )
            }))
    }
}

#[derive(IntoElement)]
pub struct Fact {
    label: SharedString,
    value: SharedString,
    change: Option<i64>,
    open: Option<(ElementId, Click)>,
}
impl Fact {
    pub fn new(
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        change: Option<i64>,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            change,
            open: None,
        }
    }
    /// Leads to what the figure counts.
    pub fn on_open(
        mut self,
        id: impl Into<ElementId>,
        open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Some((id.into(), Box::new(open)));
        self
    }
}
impl RenderOnce for Fact {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let more = self.open.is_some().then(|| {
            div().flex_shrink_0().pb(px(2.)).child(icon(
                Icon::KeyboardArrowRight,
                18.,
                white().opacity(0.7),
            ))
        });
        let face =
            div()
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(Text::new(self.label.clone()).role(Role::BodySmall).lines(2))
                .child(
                    row(cx)
                        .items_end()
                        .gap(px(8.))
                        .child(
                            div().min_w_0().child(
                                Text::new(self.value)
                                    .role(Role::LabelMedium)
                                    .color(white())
                                    .lines(2),
                            ),
                        )
                        .children(self.change.map(|moved| {
                            div().flex_shrink_0().child(change(moved, Role::BodySmall))
                        }))
                        .children(more),
                );
        let fact = div().flex_1().min_w_0();
        match self.open {
            None => fact.child(face),
            Some((id, open)) => fact.child(
                Clickable {
                    id,
                    label: self.label,
                    face,
                    ink: white(),
                    radius: 8.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(open),
                }
                .render(window, cx)
                .w_full(),
            ),
        }
    }
}

/// Steps the period; one with nowhere to go stays in its place, dimmed.
#[derive(IntoElement)]
pub struct StepArrow {
    id: ElementId,
    symbol: Icon,
    label: SharedString,
    enabled: bool,
    click: Click,
}
impl StepArrow {
    pub fn new(
        id: impl Into<ElementId>,
        symbol: Icon,
        label: impl Into<SharedString>,
        enabled: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            symbol,
            label: label.into(),
            enabled,
            click: Box::new(click),
        }
    }
}
impl RenderOnce for StepArrow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = Theme::current(cx).scheme.on_surface_variant;
        let (ground, ink) = if self.enabled {
            (muted.opacity(0.12), white())
        } else {
            (muted.opacity(0.05), muted.opacity(0.35))
        };
        let face = div()
            .size(px(36.))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(ground)
            .child(icon(self.symbol, 16., ink));
        Clickable {
            id: self.id,
            label: self.label,
            face,
            ink,
            radius: 18.,
            dense: true,
            disabled: !self.enabled,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
        .flex_shrink_0()
    }
}

/// The days a period covers, between its two arrows.
#[derive(IntoElement)]
pub struct PeriodName(pub SharedString);
impl RenderOnce for PeriodName {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        div().min_w_0().child(
            Text::new(self.0)
                .role(Role::BodyMedium)
                .color(ink)
                .align(TextAlign::Center)
                .lines(2),
        )
    }
}

/// A glass pill that says what is picked and opens the choice.
#[derive(IntoElement)]
pub struct ChoicePill {
    id: ElementId,
    label: SharedString,
    click: Click,
}
impl ChoicePill {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            click: Box::new(click),
        }
    }
}
impl RenderOnce for ChoicePill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let face = row(cx)
            .h(px(48.))
            .px(px(18.))
            .items_center()
            .gap(px(6.))
            .child(
                Text::new(self.label.clone())
                    .role(Role::LabelSmall)
                    .color(white())
                    .lines(1),
            )
            .child(icon(Icon::KeyboardArrowDown, 18., white()));
        Clickable {
            id: self.id,
            label: self.label,
            face,
            ink: white(),
            radius: 24.,
            dense: true,
            disabled: false,
            glass: true,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
    }
}

/// A line that stands for a whole page: nothing was played yet, or not in this period.
#[derive(IntoElement)]
pub struct PageMessage(pub SharedString);
impl RenderOnce for PageMessage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_background;
        Text::new(self.0).role(Role::BodyLarge).color(ink)
    }
}

/// A bar over the page while songs are picked: solid, where the page's own is see-through.
#[derive(IntoElement)]
pub struct OnBlack(AnyElement);
impl OnBlack {
    pub fn new(bar: impl IntoElement) -> Self {
        Self(bar.into_any_element())
    }
}
impl RenderOnce for OnBlack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().w_full().bg(black()).child(self.0)
    }
}

/// When a song was played, at the end of its row.
#[derive(IntoElement)]
pub struct PlayedAt(pub SharedString);
impl RenderOnce for PlayedAt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Text::new(self.0).role(Role::BodySmall)
    }
}

/// How often a song was played and for how long, at the end of its row.
#[derive(IntoElement)]
pub struct PlayTotals {
    plays: SharedString,
    time: SharedString,
}
impl PlayTotals {
    pub fn new(plays: impl Into<SharedString>, time: impl Into<SharedString>) -> Self {
        Self {
            plays: plays.into(),
            time: time.into(),
        }
    }
}
impl RenderOnce for PlayTotals {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .when(!rtl, |el| el.items_end())
            .when(rtl, |el| el.items_start())
            .child(
                Text::new(self.plays)
                    .role(Role::BodySmall)
                    .color(white())
                    .lines(1),
            )
            .child(Text::new(self.time).role(Role::BodySmall).lines(1))
    }
}

/// The highest step passed this year and when, with the way to the next one.
#[derive(IntoElement)]
pub struct MilestoneCard(pub Milestone);
impl RenderOnce for MilestoneCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let milestone = self.0;
        let scheme = Theme::current(cx).scheme;
        let reached = milestone.reached.unwrap_or(0);
        let progress = milestone.next.map_or(1., |next| {
            ((milestone.total - reached) as f32 / (next - reached) as f32).clamp(0., 1.)
        });
        let label = match milestone.kind {
            MilestoneKind::Minutes => t!(analytics_milestone_minutes),
            MilestoneKind::Songs => t!(analytics_milestone_songs),
            MilestoneKind::Artists => t!(analytics_milestone_artists),
        };
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .bg(scheme.on_surface.opacity(0.06))
            .p(px(10.))
            .child(
                Text::new(milestone.reached.unwrap_or(milestone.total).to_string())
                    .role(Role::LabelMedium)
                    .color(white())
                    .lines(1),
            )
            .child(Text::new(label).role(Role::BodySmall).lines(2))
            // Keeps the bars of the three cards on one line when one label wraps.
            .child(div().flex_1().min_h(px(8.)))
            .child(
                row(cx)
                    .w_full()
                    .h(px(3.))
                    .rounded(px(2.))
                    .bg(scheme.on_surface_variant.opacity(0.15))
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress))
                            .rounded(px(2.))
                            .bg(accent()),
                    ),
            )
            .child(div().h(px(6.)))
            .children(milestone.reached_on.map(|date| {
                Text::new(figures::day_short(date))
                    .role(Role::BodySmall)
                    .color(accent())
                    .lines(1)
            }))
            .children(milestone.next.map(|next| {
                Text::new(t!(analytics_milestone_next, next))
                    .role(Role::BodySmall)
                    .lines(1)
            }))
    }
}

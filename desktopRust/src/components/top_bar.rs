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

use super::{icon_button::IconButton, overlay::Anchor, text::Text};
use crate::{
    effects::{angled_tint, bar_fade, bar_tinted, bar_ultra_thin},
    theme::{
        Theme,
        motion::{Motion, compose_tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reveal {
    /// fadeIn() + slideInVertically(), which starts half the bar's height above.
    Bar,
    /// SearchBarTransition.kt: the whole of its height, and out quicker than in.
    Search,
}

/// What a revealed bar does to the page under it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Behind {
    Blur,
    /// Its colour turns into black from its top edge down.
    Fade,
    Nothing,
}

/// A bar over the top of a page, blurring it under the page's colour, while `shown`.
#[derive(IntoElement)]
pub struct RevealedBar {
    id: ElementId,
    reveal: Reveal,
    shown: bool,
    tint: Hsla,
    behind: Behind,
    height: f32,
    /// The row at its top that blurs, when what hangs from it covers the whole page.
    row: Option<f32>,
    bar: AnyElement,
}
impl RevealedBar {
    pub fn new(
        id: impl Into<ElementId>,
        reveal: Reveal,
        shown: bool,
        tint: Hsla,
        height: f32,
        bar: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            reveal,
            shown,
            tint,
            behind: Behind::Blur,
            height,
            row: None,
            bar: bar.into_any_element(),
        }
    }
    /// The colour turning into black from its top edge down, instead of a blur (PodcastsScreen.kt).
    pub fn faded(mut self) -> Self {
        self.behind = Behind::Fade;
        self
    }
    /// For what brings a background of its own.
    pub fn bare(mut self) -> Self {
        self.behind = Behind::Nothing;
        self
    }
    /// Only the first `row` of its height is such a bar; under that the page's colour covers everything.
    pub fn over_page(mut self, row: f32) -> Self {
        self.row = Some(row);
        self
    }
}
impl RenderOnce for RevealedBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target = f32::from(self.shown);
        let (alpha, slide) = match self.reveal {
            Reveal::Bar => {
                let id = (self.id.clone(), "reveal");
                let shown = spring(id, target, Motion::Visibility.spring(), window, cx);
                (shown, 0.5 * shown + 0.5)
            }
            Reveal::Search => {
                let (fade, slide) = if self.shown { (180, 260) } else { (140, 200) };
                let mut run = |slot, ms| {
                    let id = (self.id.clone(), slot);
                    transition(id, target, compose_tween(ms), window, cx)
                };
                (run("fade", fade), run("slide", slide))
            }
        };
        if alpha <= 0. {
            return Empty.into_any_element();
        }
        let behind = if self.behind == Behind::Fade {
            div().child(angled_tint(self.tint, rgb(0x000000).into(), 90.))
        } else if self.behind == Behind::Nothing {
            div()
        } else {
            // The blur reaches past the page into the window around it, which haze never sees. The page's own
            // colour takes that back, as far in as it shows (by eye).
            let edge = |degrees| {
                div().absolute().bg(linear_gradient(
                    degrees,
                    linear_color_stop(self.tint.opacity(0.75), 0.),
                    linear_color_stop(self.tint.opacity(0.), 1.),
                ))
            };
            let side = |degrees| edge(degrees).top_0().bottom_0().w(px(44.));
            bar_tinted(self.tint, 0.55, 1.)
                .child(edge(180.).top_0().left_0().right_0().h(px(44.)))
                .child(side(90.).left_0())
                .child(side(270.).right_0())
        };
        div()
            .id(self.id)
            .test_support()
            .absolute()
            .top(px(self.height * (slide - 1.)))
            .left_0()
            .right_0()
            .h(px(self.height))
            .occlude()
            .opacity(alpha.min(1.))
            .child(
                behind
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(self.row.unwrap_or(self.height))),
            )
            .children(self.row.map(|row| {
                div()
                    .absolute()
                    .top(px(row))
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(self.tint)
            }))
            .child(self.bar)
            .into_any_element()
    }
}

#[derive(IntoElement)]
pub struct TopBar {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    navigation: Option<AnyElement>,
    back: Option<IconButton>,
    actions: Vec<AnyElement>,
    centered: bool,
    scrolled: bool,
    tint: Option<(Hsla, f32)>,
    marquee: bool,
    role: Role,
    overline: Option<SharedString>,
    ink: Option<Hsla>,
    of_sheet: bool,
}

impl TopBar {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            navigation: None,
            back: None,
            actions: Vec::new(),
            centered: false,
            scrolled: false,
            tint: None,
            marquee: false,
            role: Role::TitleMedium,
            overline: None,
            ink: None,
            of_sheet: false,
        }
    }
    /// The sheet it is a part of is pulled by it too.
    pub fn of_sheet(mut self) -> Self {
        self.of_sheet = true;
        self
    }
    pub fn subtitle(mut self, text: impl Into<SharedString>) -> Self {
        self.subtitle = Some(text.into());
        self
    }
    /// The player's bars: a line of its own over the title, both in the middle of what the buttons leave.
    pub fn overline(mut self, text: impl Into<SharedString>, ink: Hsla) -> Self {
        self.overline = Some(text.into());
        self.ink = Some(ink);
        self
    }
    pub fn navigation(mut self, element: impl IntoElement) -> Self {
        self.navigation = Some(element.into_any_element());
        self
    }
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    pub fn scrolled(mut self, scrolled: bool) -> Self {
        self.scrolled = scrolled;
        self
    }
    pub fn tint(mut self, color: Hsla, alpha: f32) -> Self {
        self.tint = Some((color, alpha));
        self
    }
    pub fn marquee(mut self) -> Self {
        self.marquee = true;
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
    /// The back arrow of a page whose bar floats over what scrolls: 32 across, 5 in from either side.
    pub fn back(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.back = Some(
            IconButton::back("back")
                .size(32.)
                .dense()
                .fill()
                .on_click(click),
        );
        self
    }
}
impl RenderOnce for TopBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let alpha = w.with_element_namespace(self.id.clone(), |w| bar_fade(self.scrolled, w, cx));
        let stacked = self.overline.is_some();
        let title = Text::new(self.title)
            .role(if stacked {
                Role::LabelMedium
            } else {
                self.role
            })
            .lines(1);
        let title = if self.marquee || stacked {
            title.marquee(
                (self.id.clone(), "title"),
                u32::MAX,
                Duration::from_millis(1200),
            )
        } else {
            title
        };
        let title = match self.ink {
            Some(ink) => title.color(ink),
            None => title,
        };
        let overline = self.overline.zip(self.ink).map(|(text, ink)| {
            Text::new(text)
                .role(Role::BodyMedium)
                .color(ink)
                .align(TextAlign::Center)
                .lines(1)
        });
        let ink = theme.scheme.on_surface;
        let navigation = self.navigation.or_else(|| {
            let back = self.back?.color(ink);
            Some(div().px(px(5.)).child(back).into_any_element())
        });
        let plain = navigation.is_none();
        let sides = self.centered.then(|| {
            let sides = w.use_keyed_state((self.id.clone(), "bar-slots"), cx, |_, _| {
                (Anchor::default(), Anchor::default())
            });
            sides.read(cx).clone()
        });
        let side_width =
            |anchor: &Anchor| anchor.bounds().map_or(px(0.), |bounds| bounds.size.width);
        let (pad_start, pad_end) = sides.as_ref().map_or((px(0.), px(0.)), |(start, end)| {
            let start = side_width(start);
            let end = side_width(end);
            ((end - start).max(px(0.)), (start - end).max(px(0.)))
        });
        let (left, right) = if rtl {
            (pad_end, pad_start)
        } else {
            (pad_start, pad_end)
        };
        div()
            .id(self.id)
            .test_support()
            // Pages scroll under their bar: what lies there is not to be pressed through it.
            .when(!self.of_sheet, |bar| bar.block_mouse_except_scroll())
            .relative()
            .w_full()
            .h(px(64.))
            .flex()
            .items_center()
            .px(px(4.)) // AppBar.kt:3609–3615; AppBarSmallTokens.kt
            .when(rtl, |d| d.flex_row_reverse())
            .when(alpha > 0., |d| {
                d.child(
                    self.tint
                        .map_or_else(
                            || bar_ultra_thin(theme.scheme.surface, theme.dark, alpha),
                            |(t, a)| bar_tinted(t, a, alpha),
                        )
                        .absolute()
                        .inset_0(),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .children(sides.as_ref().map(|(navigation, _)| navigation.measure()))
                    .children(navigation),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(self.centered, |d| {
                        d.flex().justify_center().pl(left).pr(right)
                    })
                    .when(stacked, |d| d.flex().flex_col().items_center())
                    .children(overline)
                    // The title has 4 of its own either side, and starts 16 in when nothing stands before it.
                    .when(!self.centered, |d| {
                        super::pad_inline(d, if plain { 12. } else { 4. }, 4., rtl)
                    })
                    // A marquee is as wide as its words, and no wider.
                    .when(self.marquee && rtl && !self.centered, |d| {
                        d.flex().justify_end()
                    })
                    .child(if self.centered {
                        title.align(TextAlign::Center)
                    } else {
                        title
                    })
                    .children(self.subtitle.map(|text| {
                        Text::new(text)
                            .role(Role::BodySmall)
                            .color(theme.scheme.on_background.opacity(0.6))
                            .lines(1)
                    })),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .when(rtl, |d| d.flex_row_reverse())
                    .children(sides.as_ref().map(|(_, actions)| actions.measure()))
                    .children(self.actions),
            )
    }
}

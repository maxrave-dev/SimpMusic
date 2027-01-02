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

//! One line of the lyrics with how it is read and what it means under it.

use super::{Look, SungWord, is_rtl, motion::Place, words::Words};
use crate::{
    components::{
        Click,
        crossfade::{crossfade, stacked},
        guard,
        text::Text,
    },
    effects::{ControlInteraction, group_opacity, interactive},
    theme::{
        color::{BADGE_LIGHT, LYRIC_ACTIVE_COLOR},
        motion::compose_tween,
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// How large every line of the Apple Music style is, and how high a row of one.
pub(super) const APPLE_SIZE: f32 = 28.;
const APPLE_ROW: f32 = 34.;
/// Over and under a line, and beside it.
const APPLE_GAP: f32 = 20.;
const APPLE_GUTTER: f32 = 20.;
const CLASSIC_GAP: f32 = 12.;
/// Between an Apple Music line and what is under it.
const UNDER: f32 = 12.;
/// What a pressed line stands on.
const PRESSED: f32 = 0.067;
const PRESSED_RADIUS: f32 = 8.;
/// What a translation in a line that is not being sung is written in (LyricsView.kt DimTranslatedColor).
const DIM_TRANSLATION: u32 = 0x97971a;

/// How much of the line before the one being sung stays on an Apple Music page: a row of it, and the gap under it.
pub fn exposed(text_scale: f32) -> f32 {
    APPLE_ROW * text_scale + APPLE_GAP
}

#[derive(IntoElement)]
pub struct LyricRow {
    id: ElementId,
    look: Look,
    place: Place,
    text: SharedString,
    words: Rc<[SungWord]>,
    since: i64,
    now: Option<i64>,
    reading: Option<SharedString>,
    translation: Option<SharedString>,
    lag: f32,
    still: bool,
    click: Option<Click>,
}

impl LyricRow {
    pub fn new(id: impl Into<ElementId>, look: Look, place: Place, text: SharedString) -> Self {
        Self {
            id: id.into(),
            look,
            place,
            text,
            words: Rc::default(),
            since: 0,
            now: None,
            reading: None,
            translation: None,
            lag: 0.,
            still: false,
            click: None,
        }
    }

    /// Its words, of a line that begins at `since`, and the moment it is at while it is the one being sung.
    pub fn words(mut self, words: Rc<[SungWord]>, since: i64, now: Option<i64>) -> Self {
        self.words = words;
        self.since = since;
        self.now = now;
        self
    }

    pub fn under(
        mut self,
        reading: Option<SharedString>,
        translation: Option<SharedString>,
    ) -> Self {
        self.reading = reading;
        self.translation = translation;
        self
    }

    /// How far below its own place it is still drawn.
    pub fn lag(mut self, pixels: f32) -> Self {
        self.lag = pixels;
        self
    }

    /// Its words change colour and do nothing else.
    pub fn still(mut self, still: bool) -> Self {
        self.still = still;
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(guard(Box::new(click)));
        self
    }

    /// The line itself. Strokes of see-through letters would show where they cross, so it is faded as a whole.
    fn line(&self, role: Role, color: Hsla, share: f32) -> Div {
        let mut text = Text::new(self.text.clone())
            .role(role)
            .color(color)
            .align(self.edge());
        if self.look == Look::Apple {
            text = text.size(APPLE_SIZE).line_height(APPLE_ROW);
        }
        // What comes under it has a light of its own.
        div().map(|line| match share {
            1. => line.child(text),
            _ => line.child(group_opacity(text, share)),
        })
    }

    /// What is under a line stands on the line's own side, whichever way it is read itself.
    fn edge(&self) -> TextAlign {
        if is_rtl(&self.text, false) {
            TextAlign::Right
        } else {
            TextAlign::Left
        }
    }

    fn below(&self, text: &Option<SharedString>, gap: f32, color: Hsla) -> Option<Div> {
        let mut text = Text::new(text.clone()?)
            .role(Role::BodyMedium)
            .color(color)
            .align(self.edge());
        if self.look == Look::Apple {
            text = text.size(14.).line_height(21.);
        }
        Some(div().pt(px(gap)).child(text))
    }

    fn sung_words(&self) -> Div {
        let is_sung = self.place == Place::From(0);
        let light: Hsla = rgb(BADGE_LIGHT).into();
        let reading = if is_sung {
            white().opacity(0.7)
        } else {
            light.opacity(0.3)
        };
        let translation = match self.look {
            Look::Apple => white().opacity(0.78),
            Look::Classic => classic_translation(is_sung),
        };
        div()
            .child(Words {
                words: self.words.clone(),
                look: self.look,
                size: None,
                since: self.since,
                now: self.now.filter(|_| is_sung),
                still: self.still,
            })
            .children(self.below(&self.reading, 0., reading))
            .children(self.below(&self.translation, 0., translation))
    }

    fn apple(&self) -> Div {
        if !self.words.is_empty() {
            return self.sung_words();
        }
        let is_sung = self.place.is_sung();
        let share = |sung| if is_sung { sung } else { 0.6 };
        self.line(Role::HeadlineLarge, white(), share(1.))
            .children(self.below(&self.reading, UNDER, white().opacity(share(0.62))))
            .children(self.below(&self.translation, UNDER, white().opacity(share(0.78))))
    }

    fn classic(&self, window: &mut Window, cx: &mut App) -> Div {
        if !self.words.is_empty() {
            return self.sung_words();
        }
        let is_sung = self.place.is_sung();
        // A line that has been sung stays large.
        let large = is_sung || matches!(self.place, Place::From(lines) if lines < 0);
        let light: Hsla = rgb(BADGE_LIGHT).into();
        let layers = crossfade((self.id.clone(), "size"), large, 300, window, cx);
        stacked(layers, |large| {
            let lit = large && is_sung;
            let (color, share) = if lit { (white(), 1.) } else { (light, 0.35) };
            let role = if large {
                Role::HeadlineLarge
            } else {
                Role::HeadlineMedium
            };
            let reading = if lit {
                white().opacity(0.7)
            } else {
                light.opacity(0.3)
            };
            self.line(role, color, share)
                .children(self.below(&self.reading, 0., reading))
                .children(self.below(&self.translation, 0., classic_translation(lit)))
        })
    }
}

fn classic_translation(is_sung: bool) -> Hsla {
    if is_sung {
        rgb(LYRIC_ACTIVE_COLOR).into()
    } else {
        Hsla::from(rgb(DIM_TRANSLATION)).opacity(0.3)
    }
}

impl RenderOnce for LyricRow {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let click = self.click.take();
        if self.look == Look::Classic {
            let line = self.classic(window, cx).w_full().py(px(CLASSIC_GAP));
            return match click {
                Some(click) => div()
                    .id(self.id.clone())
                    .test_support()
                    .w_full()
                    .on_click(click)
                    .child(interactive((self.id, "press"), white(), 0., line))
                    .into_any_element(),
                None => div()
                    .id(self.id)
                    .test_support()
                    .w_full()
                    .child(line)
                    .into_any_element(),
            };
        }
        let (blur, light) = self.place.focus();
        let id = self.id.clone();
        let blur = transition((id.clone(), "blur"), blur, compose_tween(400), window, cx);
        let light = transition((id.clone(), "light"), light, compose_tween(400), window, cx);
        let interaction = ControlInteraction::new(id.clone(), window, cx);
        let size = APPLE_SIZE * crate::theme::Theme::current(cx).appearance.text_scale;
        let line = self.apple().w_full().px(px(APPLE_GUTTER)).py(px(APPLE_GAP));
        let line = div()
            .w_full()
            .when(light < 1., |line| line.layer_opacity(light))
            .when(blur > 0., |line| {
                line.blur(px(size * blur * 0.577_35 + 0.5))
            })
            .child(line);
        let row = div()
            .id(id)
            .test_support()
            .w_full()
            // What the blur carries past the line is cut off with it.
            .when(blur > 0., |row| row.overflow_hidden())
            .rounded(px(PRESSED_RADIUS))
            .when(self.lag != 0., |row| {
                row.layer_translate(point(px(0.), px(self.lag)))
            })
            .child(line);
        match click {
            Some(click) => {
                let pressed = interaction.pressed(cx);
                interaction
                    .bind(row)
                    .when(pressed, |row| row.bg(white().opacity(PRESSED)))
                    .on_click(click)
                    .into_any_element()
            }
            None => row.into_any_element(),
        }
    }
}

/// Where the lyrics are from, under the last of them.
#[derive(IntoElement)]
pub struct LyricsFooter {
    look: Look,
    lines: Vec<SharedString>,
    lag: f32,
}

impl LyricsFooter {
    pub fn new(look: Look, lines: Vec<SharedString>) -> Self {
        Self {
            look,
            lines,
            lag: 0.,
        }
    }

    pub fn lag(mut self, pixels: f32) -> Self {
        self.lag = pixels;
        self
    }
}

impl RenderOnce for LyricsFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let apple = self.look == Look::Apple;
        // A note about the song and no line of it: dimmed with the lines, and never out of focus.
        let color = white().opacity(if apple { 0.55 * 0.45 } else { 0.55 });
        let end = if LayoutDirection::global(cx).is_rtl() {
            TextAlign::Left
        } else {
            TextAlign::Right
        };
        div()
            .id("lyrics-footer")
            .test_support()
            .w_full()
            .pt(px(20.))
            .pb(px(8.))
            .when(apple, |footer| footer.px(px(APPLE_GUTTER)))
            .when(self.lag != 0., |footer| {
                footer.layer_translate(point(px(0.), px(self.lag)))
            })
            .children(self.lines.into_iter().map(|line| {
                Text::new(line)
                    .role(Role::BodySmall)
                    .color(color)
                    .align(end)
            }))
    }
}

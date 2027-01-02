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

//! A picture to save or send, its choices, and the two things to do with it (ShareImageSheet.kt).

use super::{LinePicker, SharedPicture, ink_on, swatches, tint_on};
use crate::{
    components::{button::Clickable, sheet::Sheet, stats::row, text::Text},
    icons::{Icon, icon},
    t,
    theme::{color::lerp, metrics::shadows, typography::Role},
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;
type Select = Rc<dyn Fn(Hsla, &mut Window, &mut App)>;

/// The grounds a card can have, the artwork's own first.
#[derive(Clone)]
pub struct Palette {
    pub selected: Hsla,
    pub select: Select,
}

#[derive(Clone)]
enum Face {
    Picture {
        picture: SharedPicture,
        /// Dropped by the picture on the sheet, and no part of the file.
        shadow: bool,
        palette: Option<Palette>,
        ready: bool,
        save: Act,
        share: Act,
    },
    Lines(LinePicker),
}

#[derive(IntoElement)]
pub struct ShareSheet {
    id: ElementId,
    open: bool,
    title: SharedString,
    seed: Hsla,
    back: Act,
    dismiss: Act,
    face: Face,
}

impl ShareSheet {
    pub fn picture(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        seed: Hsla,
        picture: SharedPicture,
        save: impl Fn(&mut Window, &mut App) + 'static,
        share: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(
            id.into(),
            title.into(),
            seed,
            Face::Picture {
                picture,
                shadow: false,
                palette: None,
                ready: true,
                save: Rc::new(save),
                share: Rc::new(share),
            },
        )
    }
    pub fn lines(id: impl Into<ElementId>, seed: Hsla, picker: LinePicker) -> Self {
        Self::new(
            id.into(),
            t!(share_lyrics_select_title).into(),
            seed,
            Face::Lines(picker),
        )
    }
    fn new(id: ElementId, title: SharedString, seed: Hsla, face: Face) -> Self {
        Self {
            id,
            open: false,
            title,
            seed,
            back: Rc::new(|_, _| ()),
            dismiss: Rc::new(|_, _| ()),
            face,
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// What closes the sheet, and what its own arrow does.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Rc::new(dismiss);
        self.back = self.dismiss.clone();
        self
    }
    pub fn on_back(mut self, back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.back = Rc::new(back);
        self
    }
    pub fn shadow(mut self) -> Self {
        if let Face::Picture { shadow, .. } = &mut self.face {
            *shadow = true;
        }
        self
    }
    pub fn palette(mut self, choice: Palette) -> Self {
        if let Face::Picture { palette, .. } = &mut self.face {
            *palette = Some(choice);
        }
        self
    }
    /// Off while the picture still waits for something it draws, so that what is saved is never half done.
    pub fn ready(mut self, done: bool) -> Self {
        if let Face::Picture { ready, .. } = &mut self.face {
            *ready = done;
        }
        self
    }
    /// The room a card that fills the sheet has.
    pub fn room(window: &Window) -> f32 {
        f32::from(window.viewport_size().width).min(Sheet::MAX_WIDTH) - 2. * GUTTER
    }
}

const GUTTER: f32 = 20.;

impl RenderOnce for ShareSheet {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let (title, seed, back, face) = (self.title.clone(), self.seed, self.back, self.face);
        let dismiss = self.dismiss;
        let sheet = Sheet::new(self.id)
            .open(self.open)
            .label(self.title)
            .tinted(seed, lerp(seed, black(), 0.82))
            .on_dismiss(move |window, cx| dismiss(window, cx));
        let sheet = if let Face::Lines(picker) = &face {
            sheet
                .height(f32::from(window.viewport_size().height) * 0.94)
                .scrolls(picker.scroll.clone())
        } else {
            sheet
        };
        sheet.child(move || Body {
            title: title.clone(),
            seed,
            back: back.clone(),
            face: face.clone(),
        })
    }
}

#[derive(IntoElement)]
struct Body {
    title: SharedString,
    seed: Hsla,
    back: Act,
    face: Face,
}

impl RenderOnce for Body {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = ink_on(self.seed);
        let on_filled = tint_on(self.seed, ink);
        let subtitle = match &self.face {
            Face::Lines(picker) => Some(t!(share_lyrics_selected_count, picker.picked.count())),
            Face::Picture { .. } => None,
        };
        let back = self.back;
        let arrow = Clickable {
            id: "share-back".into(),
            label: t!(cancel).into(),
            face: div()
                .size(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::KeyboardArrowDown, 26., ink)),
            ink,
            radius: 22.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| back(window, cx))),
        }
        .render(window, cx);
        let header =
            row(cx)
                .w_full()
                .flex_shrink_0()
                .px(px(8.))
                .py(px(10.))
                .items_center()
                .child(arrow)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(line(self.title, 15., ink).align(TextAlign::Center))
                        .children(subtitle.map(|text| {
                            line(text, 12., ink.opacity(0.62)).align(TextAlign::Center)
                        })),
                )
                .child(div().size(px(44.)).flex_shrink_0());
        let body = match self.face {
            Face::Lines(picker) => picker.render(ink, on_filled, window, cx).into_any_element(),
            Face::Picture {
                picture,
                shadow,
                palette,
                ready,
                save,
                share,
            } => {
                let actions = row(cx)
                    .gap(px(12.))
                    .child(
                        Pill {
                            id: "share-save".into(),
                            text: t!(share_lyrics_save).into(),
                            symbol: Some(Icon::Download),
                            fill: ink.opacity(0.),
                            ink,
                            outlined: true,
                            enabled: ready,
                            act: save,
                        }
                        .render(window, cx),
                    )
                    .child(
                        Pill {
                            id: "share-send".into(),
                            text: t!(share_lyrics_share_action).into(),
                            symbol: Some(Icon::Share),
                            fill: ink,
                            ink: on_filled,
                            outlined: false,
                            enabled: ready,
                            act: share,
                        }
                        .render(window, cx),
                    );
                div()
                    .w_full()
                    .px(px(GUTTER))
                    .pt(px(8.))
                    .pb(px(28.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(24.))
                    .child(
                        div()
                            .flex_shrink_0()
                            .when(shadow, |el| el.shadow(shadows(16.)))
                            .child(picture.view()),
                    )
                    .children(palette.map(|palette| {
                        grounds(self.seed, ink, palette, window, cx).into_any_element()
                    }))
                    .child(actions)
                    .into_any_element()
            }
        };
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
    }
}

pub(super) fn line(text: impl Into<SharedString>, size: f32, ink: Hsla) -> Text {
    Text::new(text).role(Role::BodyLarge).size(size).color(ink)
}

/// As wide as what it says: "carry on", not "this form is finished".
pub(super) struct Pill {
    pub id: ElementId,
    pub text: SharedString,
    pub symbol: Option<Icon>,
    pub fill: Hsla,
    pub ink: Hsla,
    pub outlined: bool,
    pub enabled: bool,
    pub act: Act,
}

impl Pill {
    pub fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (fill, ink) = if self.enabled {
            (self.fill, self.ink)
        } else {
            let faded = |color: Hsla, alpha: f32| Hsla {
                a: color.a.min(alpha),
                ..color
            };
            (faded(self.fill, 0.35), faded(self.ink, 0.5))
        };
        let act = self.act;
        Clickable {
            id: self.id,
            label: self.text.clone(),
            face: row(cx)
                .relative()
                .items_center()
                .gap(px(8.))
                .px(px(28.))
                .py(px(14.))
                .rounded_full()
                .bg(fill)
                .when(self.outlined, |el| {
                    el.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded_full()
                            .border_1()
                            .border_color(self.ink.opacity(0.45)),
                    )
                })
                .children(self.symbol.map(|symbol| icon(symbol, 18., ink)))
                .child(line(self.text, 15., ink).lines(1)),
            ink,
            radius: 100.,
            dense: true,
            disabled: !self.enabled,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| act(window, cx))),
        }
        .render(window, cx)
    }
}

fn grounds(
    seed: Hsla,
    ink: Hsla,
    palette: Palette,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let mut choices = row(cx).gap(px(14.));
    for (index, ground) in swatches(seed).into_iter().enumerate() {
        let chosen = ground == palette.selected;
        let select = palette.select.clone();
        choices = choices.child(
            Clickable {
                id: ("share-ground", index).into(),
                label: t!(share_lyrics_background).into(),
                face: div()
                    .size(px(32.))
                    .rounded_full()
                    .bg(ground)
                    .when(chosen, |el| el.border_2().border_color(ink)),
                ink: ink_on(ground),
                radius: 16.,
                dense: true,
                disabled: false,
                glass: false,
                checked: Some(chosen),
                click: Some(Box::new(move |_, window, cx| select(ground, window, cx))),
            }
            .render(window, cx),
        );
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(line(t!(share_lyrics_background), 12., ink.opacity(0.6)))
        .child(choices)
}

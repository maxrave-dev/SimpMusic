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

//! The rows of a dialog that asks for one choice or for several (SettingScreen.kt:3815–3935).

use super::{
    Act, button::Clickable, checkbox::Checkbox, dialog::dialog_width, radio::Radio, take_click,
    text::Text,
};
use crate::theme::{Theme, typography::Role};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::{rc::Rc, time::Duration};

const ROW: f32 = 48.;

type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub enum Marks {
    One(Option<usize>),
    Many(Vec<bool>),
}
impl Marks {
    fn on(&self, index: usize) -> bool {
        match self {
            Self::One(chosen) => *chosen == Some(index),
            Self::Many(chosen) => chosen.get(index).copied().unwrap_or_default(),
        }
    }
}

#[derive(IntoElement)]
pub struct OptionList {
    id: SharedString,
    options: Rc<Vec<SharedString>>,
    marks: Marks,
    choose: Choose,
    max_height: f32,
    taken: f32,
    still: bool,
}

impl OptionList {
    pub fn new(
        id: impl Into<SharedString>,
        options: Rc<Vec<SharedString>>,
        marks: Marks,
        choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let several = matches!(marks, Marks::Many(_));
        Self {
            id: id.into(),
            options,
            marks,
            choose: Rc::new(choose),
            max_height: if several { f32::INFINITY } else { 500. },
            taken: 0.,
            still: false,
        }
    }
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }
    /// What stands between the title and the list takes this much of its room.
    pub fn below(mut self, height: f32) -> Self {
        self.taken = height;
        self
    }
    /// Cut short instead of scrolled when it does not fit.
    pub fn still(mut self) -> Self {
        self.still = true;
        self
    }
}

impl RenderOnce for OptionList {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let count = self.options.len();
        let width = dialog_width(window);
        let (options, marks, choose, still) = (self.options, self.marks, self.choose, self.still);
        let id = self.id.clone();
        let row = move |index: usize| {
            let choose = choose.clone();
            div()
                .w(px(width))
                .py(px(4.))
                .child(OptionRow {
                    id: format!("{id}-{index}").into(),
                    label: options[index].clone(),
                    chosen: marks.on(index),
                    several: matches!(marks, Marks::Many(_)),
                    still,
                    trailing: None,
                    choose: Rc::new(move |window, cx| choose(index, window, cx)),
                })
                .into_any_element()
        };
        // A list this long scrolls by itself and draws only what shows. What the dialog has around it, title and
        // buttons, takes about this much, and stays in sight.
        let room = f32::from(window.viewport_size().height) - 190. - self.taken;
        let height = (count as f32 * (ROW + 8.))
            .min(self.max_height)
            .min(room.max(ROW));
        div().w(px(width)).py(px(6.)).child(
            uniform_list(self.id, count, move |range, _, _| {
                range.map(&row).collect::<Vec<_>>()
            })
            .w(px(width))
            .h(px(height)),
        )
    }
}

/// One choice: its mark, its name, and what may stand at the end of the row.
#[derive(IntoElement)]
pub struct OptionRow {
    id: SharedString,
    label: SharedString,
    chosen: bool,
    several: bool,
    still: bool,
    trailing: Option<AnyElement>,
    choose: Act,
}

impl OptionRow {
    pub fn radio(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        chosen: bool,
        choose: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            chosen,
            several: false,
            still: true,
            trailing: None,
            choose: Rc::new(choose),
        }
    }
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

impl RenderOnce for OptionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let id = self.id;
        let mark = {
            let choose = self.choose.clone();
            let act = move |_: bool, window: &mut Window, cx: &mut App| {
                take_click(cx);
                choose(window, cx);
            };
            if self.several {
                Checkbox::new(format!("{id}-mark"), self.label.clone())
                    .checked(self.chosen)
                    .on_change(act)
                    .into_any_element()
            } else {
                Radio::new(format!("{id}-mark"), self.label.clone())
                    .checked(self.chosen)
                    .on_change(act)
                    .into_any_element()
            }
        };
        let text = Text::new(self.label.clone())
            .role(Role::BodyMedium)
            .lines(1);
        let text = if self.several || self.still {
            text
        } else {
            text.marquee(format!("{id}-text"), u32::MAX, Duration::from_millis(1200))
        };
        let face = div()
            .w_full()
            .min_h(px(ROW))
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(rtl, |el| el.flex_row_reverse())
            .child(div().flex_shrink_0().child(mark))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(rtl, |el| el.flex().flex_row_reverse())
                    .child(text),
            )
            .children(self.trailing);
        let choose = self.choose;
        Clickable {
            id: id.into(),
            label: self.label,
            face,
            ink: theme.scheme.on_surface,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| choose(window, cx))),
        }
        .render(window, cx)
        .w_full()
    }
}

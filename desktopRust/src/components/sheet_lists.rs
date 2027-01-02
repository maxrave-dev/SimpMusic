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

//! What the sheets of Settings hold: their title, the lyrics sources in the order they are asked, and what is blocked
//! (LyricsSourcesSheet.kt, BlockedContentSheets.kt).

use super::{
    Act,
    button::{Button, ButtonKind},
    follow_drag,
    icon_button::IconButton,
    pad_inline,
    switch::Switch,
    text::Text,
};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    t,
    theme::{Theme, metrics::ARTWORK_RADIUS, motion::tween, typography::Role},
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        motion::{Easing, transition},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// The short handle, the title and the cross over a sheet's list.
#[derive(IntoElement)]
pub struct SheetTitle {
    title: SharedString,
    close: Act,
}
impl SheetTitle {
    pub fn new(
        title: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            close: Rc::new(close),
        }
    }
}
impl RenderOnce for SheetTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let close = self.close;
        div()
            .w_full()
            .pt(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .child(div().w(px(32.)).h(px(4.)).rounded_full().bg(colors.handle))
            .child(
                pad_inline(div(), 20., 8., rtl)
                    .mt(px(6.))
                    .w_full()
                    .flex()
                    .items_center()
                    .when(rtl, |el| el.flex_row_reverse())
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(self.title)
                                .role(Role::TitleMedium)
                                .color(colors.content),
                        ),
                    )
                    .child(
                        IconButton::new("sheet-close", Icon::Close, "Close")
                            .color(colors.content)
                            .on_click(move |_, window, cx| close(window, cx)),
                    ),
            )
    }
}

type Switched = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Toggled = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;
type Moved = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SheetSwitch {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    on: bool,
    enabled: bool,
    leading: Option<AnyElement>,
    change: Switched,
}
impl SheetSwitch {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        on: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            on,
            enabled: true,
            leading: None,
            change: Rc::new(change),
        }
    }
}
impl RenderOnce for SheetSwitch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (title, subtitle) = if self.enabled {
            (colors.content, colors.subtitle)
        } else {
            (colors.disabled, colors.disabled)
        };
        let change = self.change;
        let start = if self.leading.is_some() { 12. } else { 20. };
        pad_inline(div(), start, 20., rtl)
            .w_full()
            .py(px(5.))
            .flex()
            .items_center()
            .when(rtl, |el| el.flex_row_reverse())
            .children(self.leading)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.title.clone())
                            .role(Role::TitleSmall)
                            .color(title),
                    )
                    .child(
                        Text::new(self.subtitle)
                            .role(Role::BodySmall)
                            .color(subtitle),
                    ),
            )
            .child(
                pad_inline(div(), 12., 0., rtl).flex_shrink_0().child(
                    Switch::new(self.id, self.title)
                        .checked(self.on)
                        .disabled(!self.enabled)
                        .on_change(move |on, window, cx| change(on, window, cx)),
                ),
            )
    }
}

#[derive(Clone)]
pub struct Source {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: SharedString,
    pub on: bool,
    pub enabled: bool,
}

/// A row is its switch, 48 to touch, and 5 above and below.
const ROW: f32 = 58.;

/// Where a row that went `by` lands (DragAndDrop.kt onDrag): the first row it overlaps whose far edge it has passed.
fn lands_on(from: usize, by: f32, rows: usize) -> Option<usize> {
    let start = from as f32 * ROW + by;
    let end = start + ROW;
    (0..rows)
        .filter(|row| *row != from)
        .map(|row| (row, row as f32 * ROW))
        .filter(|(_, top)| *top + ROW >= start && *top <= end)
        .find(|(_, top)| {
            if by > 0. {
                end > top + ROW
            } else {
                start < *top
            }
        })
        .map(|(row, _)| row)
}

#[derive(Default)]
struct Dragged {
    row: Option<SharedString>,
    pressed: Pixels,
    by: f32,
    to: Option<usize>,
}

/// The sources from the first one asked to the last; a row goes by its handle.
#[derive(IntoElement)]
pub struct SourceList {
    rows: Vec<Source>,
    toggle: Toggled,
    reorder: Moved,
}
impl SourceList {
    pub fn new(
        rows: Vec<Source>,
        toggle: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
        reorder: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            rows,
            toggle: Rc::new(toggle),
            reorder: Rc::new(reorder),
        }
    }
}
impl RenderOnce for SourceList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let drag = window.use_keyed_state("source-drag", cx, |_, _| Dragged::default());
        let held = drag.read(cx).row.clone();
        let by = drag.read(cx).by;
        let count = self.rows.len();
        let from = held
            .as_ref()
            .and_then(|id| self.rows.iter().position(|row| row.id == *id));
        let mut rows = Vec::with_capacity(count);
        for (index, row) in self.rows.into_iter().enumerate() {
            let moving = from == Some(index);
            let place = index as f32 * ROW + if moving { by } else { 0. };
            let easing = Easing::cubic_bezier(0.4, 0., 1., 1.).expect("Compose FastOutLinearIn");
            let y = transition(
                (ElementId::from(row.id.clone()), "place"),
                place,
                tween(if moving { 0 } else { 300 }, move |t| easing.sample(t)),
                window,
                cx,
            );
            let (press, id) = (drag.clone(), row.id.clone());
            let handle = div()
                .id(SharedString::from(format!("drag-{}", row.id)))
                .test_support()
                .size(px(40.))
                .p(px(8.))
                .flex_shrink_0()
                .cursor_grab()
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    // The sheet would follow the same drag.
                    cx.stop_propagation();
                    press.update(cx, |drag, _| {
                        *drag = Dragged {
                            row: Some(id.clone()),
                            pressed: event.position.y,
                            ..Dragged::default()
                        }
                    });
                    window.refresh();
                })
                .child(icon(Icon::DragHandle, 24., colors.subtitle));
            let toggle = self.toggle.clone();
            let mut switch = SheetSwitch::new(
                SharedString::from(format!("source-{}", row.id)),
                row.title,
                row.subtitle,
                row.on,
                move |on, window, cx| toggle(index, on, window, cx),
            );
            switch.enabled = row.enabled;
            switch.leading = Some(
                pad_inline(div(), 0., 6., rtl)
                    .child(handle)
                    .into_any_element(),
            );
            let row = div()
                .absolute()
                .left_0()
                .top(px(if moving { place } else { y }))
                .w_full()
                .h(px(ROW))
                .child(switch);
            rows.push((moving, row));
        }
        // The one in hand is drawn over the others.
        rows.sort_by_key(|(moving, _)| *moving);
        let follow = from.map(|from| {
            let (moved, let_go, reorder) = (drag.clone(), drag, self.reorder);
            let end = move |window: &mut Window, cx: &mut App| {
                let done = let_go.update(cx, |drag, _| std::mem::take(drag));
                if let (Some(_), Some(to)) = (done.row, done.to) {
                    reorder(from, to, window, cx);
                }
                window.refresh();
            };
            let lost = end.clone();
            follow_drag(
                move |position, window, cx| {
                    let Some(position) = position else {
                        return lost(window, cx);
                    };
                    moved.update(cx, |drag, _| {
                        drag.by = f32::from(position.y - drag.pressed);
                        drag.to = lands_on(from, drag.by, count).or(drag.to);
                    });
                    window.refresh();
                },
                end,
            )
        });
        div()
            .relative()
            .w_full()
            .h(px(count as f32 * ROW))
            .children(rows.into_iter().map(|(_, row)| row))
            .children(follow)
    }
}

/// Something blocked, and the way out of it. `picture` lies over the glyph for its kind.
#[derive(IntoElement)]
pub struct BlockedRow {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: SharedString,
    pub artist: bool,
    pub picture: Option<Picture>,
    pub unblock: Act,
}
impl RenderOnce for BlockedRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let radius = if self.artist { 20. } else { ARTWORK_RADIUS };
        let glyph = if self.artist {
            Icon::Person
        } else {
            Icon::MusicNote
        };
        let unblock = self.unblock;
        div()
            .w_full()
            .px(px(20.))
            .py(px(8.))
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div()
                    .relative()
                    .size(px(40.))
                    .flex_shrink_0()
                    .rounded(px(radius))
                    .bg(colors.handle)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(glyph, 20., colors.content))
                    .children(self.picture.map(|picture| {
                        div()
                            .absolute()
                            .inset_0()
                            .child(picture.paint(self.id.clone(), radius))
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .mx(px(12.))
                    .child(
                        Text::new(self.title)
                            .role(Role::TitleSmall)
                            .color(colors.content)
                            .lines(1),
                    )
                    .children((!self.subtitle.trim().is_empty()).then(|| {
                        Text::new(self.subtitle)
                            .role(Role::BodySmall)
                            .color(colors.subtitle)
                            .lines(1)
                    })),
            )
            .child(
                Button::new(
                    SharedString::from(format!("unblock-{}", self.id)),
                    t!(unblock),
                )
                .kind(ButtonKind::Text)
                .on_click(move |_, window, cx| unblock(window, cx)),
            )
    }
}

/// What a sheet's list says when there is nothing in it.
pub fn empty_list(text: impl Into<SharedString>, cx: &App) -> Div {
    div().px(px(20.)).py(px(24.)).child(
        Text::new(text)
            .role(Role::BodyMedium)
            .color(Theme::current(cx).sheet_colors().subtitle),
    )
}

#[cfg(test)]
mod tests {
    use super::{ROW, lands_on};

    #[test]
    fn a_row_lands_on_the_first_one_it_has_gone_past() {
        assert_eq!(lands_on(0, ROW * 0.9, 8), None, "not past it yet");
        assert_eq!(lands_on(0, ROW * 1.1, 8), Some(1));
        assert_eq!(lands_on(0, ROW * 2.4, 8), Some(2));
        assert_eq!(lands_on(5, -ROW * 1.1, 8), Some(4));
        assert_eq!(lands_on(5, -ROW * 9., 8), None, "out of the list");
        assert_eq!(lands_on(6, ROW * 1.1, 8), Some(7));
    }
}

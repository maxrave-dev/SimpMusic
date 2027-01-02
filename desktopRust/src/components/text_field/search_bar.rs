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

use super::{
    super::{
        crossfade::crossfade,
        window_bar::{ROUND, named, raised},
    },
    *,
};
use crate::theme::motion::smoothstep;
use std::time::{Duration, Instant};

/// The search field of the bar over the window. Its owner keeps the editor, and listens to it.
#[derive(IntoElement)]
pub struct SearchBar {
    id: ElementId,
    editor: Entity<InputState>,
    hints: Vec<SharedString>,
    press: Option<Close>,
    back: Option<Close>,
    clear: Option<Close>,
    browse: Option<Close>,
}

impl SearchBar {
    /// The `hints` take turns in an empty field nobody is writing in.
    pub fn new(
        id: impl Into<ElementId>,
        editor: &Entity<InputState>,
        hints: Vec<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            editor: editor.clone(),
            hints,
            press: None,
            back: None,
            clear: None,
            browse: None,
        }
    }
    /// Told of a press that is about to write, not of one on its buttons.
    pub fn on_press(mut self, press: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.press = Some(Rc::new(press));
        self
    }
    /// Shows an arrow back where the magnifier stands.
    pub fn on_back(mut self, back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Rc::new(back));
        self
    }
    pub fn on_clear(mut self, clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.clear = Some(Rc::new(clear));
        self
    }
    /// A button at the end of an empty field, for who would rather look around than write.
    pub fn on_browse(mut self, browse: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.browse = Some(Rc::new(browse));
        self
    }
}

#[derive(Default)]
struct Hint {
    index: usize,
    turned: Option<Instant>,
    waiting: Option<Task<()>>,
}

const TURN: Duration = Duration::from_millis(500);

impl SearchBar {
    fn hint(&self, resting: bool, window: &mut Window, cx: &mut App) -> Div {
        let state = window.use_keyed_state((self.id.clone(), "hint"), cx, |_, _| Hint::default());
        state.update(cx, |hint, cx| {
            if !resting || self.hints.len() < 2 {
                hint.waiting = None;
            } else if hint.waiting.is_none() {
                let timer = cx.background_executor().timer(Duration::from_secs(3));
                hint.waiting = Some(cx.spawn(async move |hint, cx| {
                    timer.await;
                    let _ = hint.update(cx, |hint, cx| {
                        hint.index += 1;
                        hint.turned = Some(cx.background_executor().now());
                        hint.waiting = None;
                        cx.notify();
                    });
                }));
            }
        });
        let now = cx.background_executor().now();
        let hint = state.read(cx);
        let turning = hint
            .turned
            .map(|start| now.saturating_duration_since(start))
            .filter(|elapsed| *elapsed < TURN && !cx.reduce_motion());
        let count = self.hints.len();
        let text = |index: usize| {
            Text::new(self.hints[index % count].clone())
                .role(Role::BodyMedium)
                .lines(1)
        };
        let (index, line) = (hint.index, div().relative().w_full().overflow_hidden());
        let Some(elapsed) = turning else {
            return line.child(text(index));
        };
        window.request_animation_frame();
        // The new one comes up from below as the last leaves upwards, each by its own height.
        let height = Role::BodyMedium
            .resolve(&Theme::current(cx), None, None)
            .line_height(&self.hints[index % count], window, cx);
        let come = Motion::Visibility.sample(elapsed);
        let fade = smoothstep(elapsed.as_secs_f32() / TURN.as_secs_f32());
        line.child(
            effects::group_opacity(text(index), fade)
                .relative()
                .top(height * (1. - come)),
        )
        .child(
            effects::group_opacity(text(index + count - 1), 1. - fade)
                .absolute()
                .left_0()
                .right_0()
                .top(-height * come),
        )
    }
}

impl RenderOnce for SearchBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let mut field = TextField::new(self.id.clone(), "");
        field.label = Some(t!(search).into());
        field.ink = Some(theme.content);
        let focus = field.prepare((&self.editor, false), &theme, rtl, w, cx);
        let value = self.editor.read(cx).value();
        let empty = value.is_empty();
        let hint = (empty && !self.hints.is_empty()).then(|| {
            let resting = !focus.is_focused(w);
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .child(self.hint(resting, w, cx))
        });
        // The same as a hint's, which the text takes the place of.
        let typography = Role::BodyMedium.resolve(&theme, None, None);
        let open = self.back.is_some();
        let leading = crossfade((self.id.clone(), "leading"), open, 200, w, cx)
            .into_iter()
            .map(|(arrow, alpha)| {
                let symbol = if arrow {
                    let back = self.back.clone();
                    IconButton::back("search-back")
                        .color(c.on_surface)
                        .disabled(!open)
                        .on_click(move |_, w, cx| {
                            if let Some(back) = &back {
                                back(w, cx);
                            }
                        })
                        .into_any_element()
                } else {
                    icon(Icon::Search, 24., c.on_surface).into_any_element()
                };
                effects::group_opacity(symbol, alpha)
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
            });
        // The buttons keep their presses: only the rest of the field takes the focus.
        let write = |d: Div| {
            let (focus, press) = (focus.clone(), self.press.clone());
            d.on_mouse_down(MouseButton::Left, move |_, w, cx| {
                focus.focus(w, cx);
                if let Some(press) = &press {
                    press(w, cx);
                }
            })
        };
        let leading = div()
            .relative()
            .size(px(48.))
            .flex_shrink_0()
            .when(!open, write)
            .children(leading);
        let trailing = if empty { self.browse } else { self.clear }.map(|act| {
            let (id, symbol, label) = if empty {
                ("search-browse", Icon::Category, t!(moods_amp_moment))
            } else {
                ("search-clear", Icon::Close, "Clear search")
            };
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .when(rtl, |d| d.flex_row_reverse())
                .children(empty.then(|| {
                    div()
                        .w(px(1.))
                        .h(px(24.))
                        .bg(c.on_surface_variant.opacity(0.4))
                }))
                .child(named(
                    id,
                    label,
                    IconButton::new(id, symbol, label)
                        .color(c.on_surface_variant)
                        .on_click(move |_, w, cx| act(w, cx)),
                ))
        });
        let text = write(div())
            .font(typography.font.clone())
            .text_size(typography.size)
            .line_height(typography.line_height(&value, w, cx))
            .text_color(typography.color)
            .relative()
            .flex_1()
            .min_w_0()
            .child(div().py(px(12.)).child(Input::new(&self.editor)))
            .children(hint);
        // The icons stand 4 further in than a text field's, and the text where it would without that
        // (SearchBar.kt:2695, TextFieldImpl.kt).
        let mut face = div().h(px(ROUND));
        if theme.appearance.liquid_glass {
            face = effects::glass(face, effects::Glass::Control, &theme, ROUND / 2.);
        }
        let row = super::super::pad_inline(face, 4., 4., rtl)
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(leading)
            .child(text)
            .children(trailing);
        raised(&theme, row).id(self.id).test_support().w_full()
    }
}

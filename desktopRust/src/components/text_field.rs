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

mod form;
mod plain;
pub use form::FormField;
pub use plain::{CodeField, PlainField};

use super::{icon_button::IconButton, setting::group_fill, text::Text};
use crate::{
    effects::{self, Glass},
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        metrics::SETTINGS_RADIUS,
        motion::{Motion, animate_color},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        input::{
            Input, InputAccessibility, InputBaseState, InputEditorStyle, InputEvent, InputModeKind,
            InputState, Textarea, TextareaState,
        },
        motion::transition,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{rc::Rc, time::Duration};

mod search_bar;
pub use search_bar::SearchBar;

type Change = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type Close = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Filled,
    Outlined,
    Search,
    Sidebar,
    Page,
    Sheet,
    List,
    Form,
}

#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    kind: Kind,
    value: SharedString,
    label: Option<SharedString>,
    placeholder: Option<SharedString>,
    supporting: Option<SharedString>,
    trailing: Option<Icon>,
    suffix: Option<SharedString>,
    width: Option<f32>,
    fill_width: bool,
    radius: f32,
    small_label: bool,
    small: bool,
    lines: Option<usize>,
    role: Option<Role>,
    in_groups: bool,
    masked: bool,
    error: bool,
    disabled: bool,
    ink: Option<Hsla>,
    focus_after: Option<Duration>,
    change: Option<Change>,
    submit: Option<Close>,
    focused: Option<Close>,
    close: Option<Close>,
}

impl TextField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind: Kind::Filled,
            value: value.into(),
            label: None,
            placeholder: None,
            supporting: None,
            trailing: None,
            suffix: None,
            width: None,
            fill_width: false,
            radius: 4.,
            small_label: false,
            small: false,
            lines: None,
            role: None,
            in_groups: false,
            masked: false,
            error: false,
            disabled: false,
            ink: None,
            focus_after: None,
            change: None,
            submit: None,
            focused: None,
            close: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

#[derive(IntoElement)]
pub struct OutlinedTextField(TextField);
impl OutlinedTextField {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        let mut field = TextField::new(id, value);
        field.kind = Kind::Outlined;
        field.label = Some(label.into());
        Self(field)
    }
    /// Without a label, and so without the room one takes above the border.
    pub fn bare(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value);
        field.kind = Kind::Outlined;
        Self(field)
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.0 = self.0.placeholder(text);
        self
    }
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        self.0.supporting = Some(text.into());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.0 = self.0.width(width);
        self
    }
    pub fn fill_width(mut self) -> Self {
        self.0.fill_width = true;
        self
    }
    pub fn radius(mut self, radius: f32) -> Self {
        self.0.radius = radius;
        self
    }
    /// The label keeps bodySmall's size wherever it stands.
    pub fn small_label(mut self) -> Self {
        self.0.small_label = true;
        self
    }
    /// Written in bodySmall under a label of 8, wherever that stands.
    pub fn small(mut self) -> Self {
        self.0.small = true;
        self
    }
    pub fn suffix(mut self, text: impl Into<SharedString>) -> Self {
        self.0.suffix = Some(text.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0 = self.0.disabled(disabled);
        self
    }
    pub fn error(mut self, error: bool) -> Self {
        self.0.error = error;
        self
    }
    /// Takes the focus by itself once what it opens in has settled.
    pub fn focused_after(mut self, delay: Duration) -> Self {
        self.0.focus_after = Some(delay);
        self
    }
    pub fn multiline(mut self, rows: usize) -> Self {
        self.0.lines = Some(rows.max(2));
        self
    }
    pub fn trailing_icon(mut self, icon: Icon) -> Self {
        self.0.trailing = Some(icon);
        self
    }
    /// The text's own style, where the place gives it one.
    pub fn role(mut self, role: Role) -> Self {
        self.0.role = Some(role);
        self
    }
    pub fn on_submit(mut self, submit: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.submit = Some(Rc::new(submit));
        self
    }
    /// Shows a dot for every character.
    pub fn masked(mut self) -> Self {
        self.0.masked = true;
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }
}
impl RenderOnce for OutlinedTextField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

#[derive(IntoElement)]
pub struct SearchField(TextField);
impl SearchField {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        let mut field = TextField::new(id, value).placeholder(placeholder);
        field.kind = Kind::Search;
        Self(field)
    }
    /// Shaped and filled as the setting groups are, for the field that stands over them.
    pub fn in_groups(mut self) -> Self {
        self.0.in_groups = true;
        self.0.width = Some(f32::INFINITY);
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.0 = self.0.width(width);
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }
}
impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

#[derive(IntoElement)]
pub struct ListSearchField(TextField);

impl ListSearchField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value).placeholder(t!(search));
        field.kind = Kind::List;
        field.fill_width = true;
        Self(field)
    }

    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }

    pub fn on_submit(mut self, submit: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.submit = Some(Rc::new(submit));
        self
    }
}

impl RenderOnce for ListSearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// The search field at the top of a sheet's list (ModalBottomSheet.kt:2970–3022).
#[derive(IntoElement)]
pub struct SheetSearchField(TextField);
impl SheetSearchField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value).placeholder(t!(search));
        field.kind = Kind::Sheet;
        field.fill_width = true;
        Self(field)
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }
    pub fn on_focus(mut self, focused: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.focused = Some(Rc::new(focused));
        self
    }
}
impl RenderOnce for SheetSearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

#[derive(IntoElement)]
pub struct SidebarSearchField(TextField);
impl SidebarSearchField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value).placeholder(t!(search_in_your_library));
        field.kind = Kind::Sidebar;
        Self(field)
    }
    pub fn width(mut self, width: f32) -> Self {
        self.0 = self.0.width(width);
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.close = Some(Rc::new(close));
        self
    }
}
impl RenderOnce for SidebarSearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// What a page's own search bar types into (PlaylistScreen.kt:1213): the bar is its only background.
#[derive(IntoElement)]
pub struct PageSearchField(TextField);
impl PageSearchField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value).placeholder(t!(search));
        field.kind = Kind::Page;
        Self(field)
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0 = self.0.on_change(change);
        self
    }
    pub fn on_submit(mut self, submit: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.submit = Some(Rc::new(submit));
        self
    }
}
impl RenderOnce for PageSearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

struct Editor<M: InputModeKind> {
    editor: Entity<InputBaseState<M>>,
    change: Option<Change>,
    submit: Option<Close>,
    focused: Option<Close>,
    controlled_value: Option<SharedString>,
    _subscription: Subscription,
}

impl TextField {
    fn retain<M: InputModeKind>(
        &self,
        mode: &'static str,
        create: impl FnOnce(&mut Window, &mut Context<InputBaseState<M>>) -> InputBaseState<M>,
        w: &mut Window,
        cx: &mut App,
    ) -> (Entity<InputBaseState<M>>, bool) {
        let key = w.use_keyed_state((self.id.clone(), mode), cx, |w, cx| {
            let editor = cx.new(|cx| create(w, cx));
            let subscription = cx.subscribe_in(
                &editor,
                w,
                |this: &mut Editor<M>, editor, event: &InputEvent, w, cx| {
                    if matches!(event, InputEvent::Change)
                        && let Some(change) = this.change.clone()
                    {
                        change(editor.read(cx).value(), w, cx);
                        // The caller may have kept something else than what was typed.
                        this.controlled_value = None;
                    }
                    if matches!(event, InputEvent::PressEnter { .. })
                        && let Some(submit) = this.submit.clone()
                    {
                        submit(w, cx);
                    }
                    if matches!(event, InputEvent::Focus)
                        && let Some(focused) = this.focused.clone()
                    {
                        focused(w, cx);
                    }
                    w.refresh();
                },
            );
            if self.kind == Kind::Sidebar && !self.disabled {
                editor.read(cx).focus_handle(cx).focus(w, cx);
            }
            if let Some(delay) = self.focus_after {
                let editor = editor.downgrade();
                cx.spawn_in(w, async move |_, cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = cx.update(|w, cx| {
                        if let Some(editor) = editor.upgrade() {
                            editor.read(cx).focus_handle(cx).focus(w, cx);
                        }
                    });
                })
                .detach();
            }
            Editor {
                editor,
                change: None,
                submit: None,
                focused: None,
                controlled_value: None,
                _subscription: subscription,
            }
        });
        key.update(cx, |state, _| {
            state.change.clone_from(&self.change);
            state.submit.clone_from(&self.submit);
            state.focused.clone_from(&self.focused);
            // A marked IME edit is intentionally not published to the caller yet.
            let changed = state.controlled_value.as_ref() != Some(&self.value);
            if changed {
                state.controlled_value = Some(self.value.clone());
            }
            (state.editor.clone(), changed)
        })
    }

    fn prepare<M: InputModeKind>(
        &self,
        (editor, changed): (&Entity<InputBaseState<M>>, bool),
        theme: &Theme,
        rtl: bool,
        w: &mut Window,
        cx: &mut App,
    ) -> FocusHandle {
        let scheme = &theme.scheme;
        // Type.kt gives every style its colour, and a field only colours a style without one.
        let ink = if matches!(self.kind, Kind::Outlined | Kind::Form) {
            theme.content
        } else {
            scheme.on_surface
        };
        let focus = editor.read(cx).focus_handle(cx);
        let focused = focus.is_focused(w) && !self.disabled;
        let placeholder = self
            .placeholder
            .clone()
            // A page's field sets its placeholder in another size than its text.
            .filter(|_| self.kind != Kind::Page && (self.label.is_none() || focused))
            .unwrap_or_default();
        let text_align = if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let last = w.use_keyed_state((self.id.clone(), "field-placeholder"), cx, |_, _| {
            None::<(EntityId, SharedString)>
        });
        let placeholder_changed = last
            .read(cx)
            .as_ref()
            .is_none_or(|(id, value)| *id != editor.entity_id() || *value != placeholder);
        if placeholder_changed {
            last.update(cx, |value, _| {
                *value = Some((editor.entity_id(), placeholder.clone()))
            });
        }
        editor.update(cx, |editor, cx| {
            if changed && editor.value() != self.value {
                editor.set_value(self.value.clone(), w, cx);
            }
            if placeholder_changed {
                editor.set_placeholder(placeholder, w, cx);
            }
            editor.set_text_align(text_align, cx);
            editor.set_disabled(self.disabled, cx);
            editor.set_accessibility(
                InputAccessibility::new(Some(gpui_kit::Role::TextInput))
                    .with_label(self.label.clone().or_else(|| self.placeholder.clone())),
            );
            editor.set_editor_style(InputEditorStyle {
                foreground: if matches!(self.kind, Kind::Page | Kind::List) {
                    Role::BodySmall.resolve(theme, None, None).color
                } else {
                    self.ink
                        .unwrap_or(ink)
                        .opacity(if self.disabled { 0.38 } else { 1. })
                },
                muted_foreground: scheme.on_surface_variant.opacity(if self.disabled {
                    0.38
                } else {
                    1.
                }),
                caret: if self.error {
                    scheme.error
                } else {
                    scheme.primary
                },
                selection: scheme.primary.opacity(0.4), // TextFieldDefaults.kt:664
                ..InputEditorStyle::default()
            });
        });
        focus
    }
}

impl RenderOnce for TextField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let sidebar = self.kind == Kind::Sidebar;
        let sheet = self.kind == Kind::Sheet;
        let search = matches!(self.kind, Kind::Search | Kind::Sidebar);
        let outline = self.kind == Kind::Outlined;
        let page = self.kind == Kind::Page;
        let list = self.kind == Kind::List;
        let role = self.role.unwrap_or(match self.kind {
            Kind::Search => Role::LabelMedium,
            Kind::Sidebar | Kind::Page | Kind::List => Role::BodySmall,
            Kind::Sheet => Role::LabelSmall,
            _ if self.small => Role::BodySmall,
            _ => Role::BodyLarge,
        });
        let typography = role.resolve(&theme, None, Some(c.on_surface));
        let mut clear = None;
        let (edit, focus) = if let Some(rows) = self.lines {
            let (editor, changed) = self.retain(
                "textarea",
                |w, cx| TextareaState::new(w, cx).rows(rows),
                w,
                cx,
            );
            let focus = self.prepare((&editor, changed), &theme, rtl, w, cx);
            (Textarea::new(&editor).into_any_element(), focus)
        } else {
            let (editor, changed) = self.retain("input", InputState::new, w, cx);
            editor.update(cx, |editor, cx| editor.set_masked(self.masked, w, cx));
            let focus = self.prepare((&editor, changed), &theme, rtl, w, cx);
            clear = Some(editor.clone());
            (Input::new(&editor).into_any_element(), focus)
        };
        let focused = focus.is_focused(w) && !self.disabled;
        let label = if outline { self.label.clone() } else { None };
        let label_above = label.is_some();
        let lift = transition(
            (self.id.clone(), "label"),
            if focused || !self.value.is_empty() {
                1.
            } else {
                0.
            },
            Motion::Effects.settle(),
            w,
            cx,
        );
        let thickness = transition(
            (self.id.clone(), "outline"),
            if focused { 2. } else { 1. },
            Motion::Effects.settle(),
            w,
            cx,
        ); // TextFieldDefaults.kt:1068–1076
        let border = if self.disabled {
            c.on_surface.opacity(0.12)
        } else if self.error {
            c.error
        } else if focused {
            c.primary
        } else {
            c.outline
        };
        let border = animate_color((self.id.clone(), "border"), border, Motion::Effects, w, cx);
        // TextFieldImpl.kt:1933–1958: the label keeps the colour of its style, whatever the field is doing.
        let label_color = if self.disabled {
            c.on_surface.opacity(0.38)
        } else {
            theme.content
        };
        let (label_size, label_line) = if self.small {
            (8., 12.)
        } else if self.small_label {
            (11., 16.5)
        } else {
            (18. - 6. * lift, 24. - 8. * lift)
        };
        let gap = label.as_ref().map_or(0., |label| {
            let style = Role::BodyLarge.resolve(&theme, Some(label_size), None);
            f32::from(style.shape(label.clone(), w).width()) * lift
        });
        let radius = match self.kind {
            Kind::Sidebar => 18.,
            Kind::Search if self.in_groups => SETTINGS_RADIUS,
            Kind::Search => 8.,
            Kind::Sheet => 20.,
            Kind::List => 22.5,
            _ => self.radius,
        };
        let height = match self.kind {
            Kind::Sidebar => 36., // DesktopSidebar.kt:591
            Kind::Page => 50.,
            Kind::Sheet => 40.,
            Kind::List => 45.,
            _ => 56., // TextFieldDefaults.kt
        };
        let fill = if sheet {
            theme.sheet_colors().content.opacity(0.08)
        } else if self.in_groups {
            group_fill(&theme)
        } else {
            c.surface_container_high // SearchTextField.kt:48; SearchBarTokens.kt:30
        };
        let leading = search.then(|| {
            div()
                .w(px(if sidebar { 30. } else { 48. }))
                .flex_shrink_0()
                .flex()
                .justify_center()
                .when(sidebar, |e| super::pad_inline(e, 12., 0., rtl))
                .child(icon(
                    Icon::Search,
                    if sidebar { 18. } else { 24. },
                    c.on_surface_variant,
                ))
        });
        let leading = leading.or_else(|| {
            sheet.then(|| {
                super::pad_inline(div(), 12., 8., rtl)
                    .flex_shrink_0()
                    .child(icon(Icon::Search, 20., c.on_surface_variant))
            })
        });
        let leading = leading.or_else(|| {
            list.then(|| {
                super::pad_inline(div(), 16., 12., rtl)
                    .flex_shrink_0()
                    .child(icon(Icon::Search, 24., c.on_surface))
            })
        });
        let close_button =
            (sidebar || (search || sheet || list) && !self.value.is_empty()).then(|| {
                let close = self.close;
                let focus = focus.clone();
                IconButton::new("field-clear", Icon::Close, t!(clear))
                    .size(if sidebar { 32. } else { 40. })
                    .icon_size(match self.kind {
                        Kind::Sidebar | Kind::Sheet => 20.,
                        _ => 24.,
                    })
                    // At its full reach it would stand higher than the field.
                    .map(|button| {
                        if sheet || sidebar {
                            button.dense()
                        } else {
                            button
                        }
                    })
                    .disabled(self.disabled)
                    .on_click(move |_, w, cx| {
                        if let Some(close) = &close {
                            close(w, cx);
                        } else if let Some(editor) = &clear {
                            editor.update(cx, |e, cx| e.replace_all("", w, cx));
                            focus.focus(w, cx);
                        }
                        w.refresh();
                    })
            });
        let input_style = div()
            .font(typography.font.clone())
            .text_size(typography.size)
            .line_height(typography.line_height(&self.value, w, cx))
            .text_color(typography.color)
            .flex_1()
            .min_w_0()
            // TextFieldImpl.kt:554–580: 16 above and below, and 16 − 12 beside an icon.
            .when(!sidebar && !page && !sheet && !list, |d| d.py(px(16.)))
            .when(search && !sidebar, |d| super::pad_inline(d, 4., 0., rtl))
            .child(edit);
        let width = self.width.or(if sidebar || page || self.fill_width {
            None
        } else {
            Some(280.)
        });
        let face = div()
            .id("field-body")
            .test_support()
            .relative()
            .w_full()
            .min_h(px(height))
            .flex()
            .items_center()
            .when(!self.disabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    // A drag in here selects text; a sheet around it must not follow.
                    cx.stop_propagation();
                    focus.focus(w, cx);
                })
            })
            .when(rtl, |d| d.flex_row_reverse())
            .when(outline, |d| {
                d.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), w, _| {
                            outline_with_gap(bounds, radius, thickness, border, gap, rtl, w)
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .children(leading)
            .when(page && self.value.is_empty(), |d| {
                d.child(
                    div().absolute().left(px(16.)).right(px(16.)).child(
                        Text::new(self.placeholder.clone().unwrap_or_default())
                            .role(Role::BodyMedium)
                            .align(if rtl {
                                TextAlign::Right
                            } else {
                                TextAlign::Left
                            }),
                    ),
                )
            })
            .when(!search && !sheet && !list, |d| d.px(px(16.)))
            .when(list, |d| super::pad_inline(d, 0., 16., rtl))
            .when(sidebar, |d| super::pad_inline(d, 0., 2., rtl).gap(px(8.)))
            .when(sheet && self.value.is_empty(), |d| {
                super::pad_inline(d, 0., 12., rtl)
            })
            .child(input_style)
            .children(self.suffix.filter(|_| lift > 0.).map(|text| {
                div().opacity(lift).child(
                    Text::new(text)
                        .role(Role::BodySmall)
                        .color(theme.sheet_colors().disabled),
                )
            }))
            .children(close_button.map(|button| {
                div()
                    .when(sheet, |d| d.w(px(48.)).flex().justify_center())
                    .child(button)
            }))
            .children(self.trailing.map(|sym| {
                super::pad_inline(div(), 12., 0., rtl).child(icon(
                    sym,
                    24.,
                    if self.error {
                        c.error
                    } else {
                        c.on_surface_variant
                    },
                ))
            }))
            .children(label.map(|label| {
                div()
                    .absolute()
                    // OutlinedTextField.kt:697–735: from the first line to the middle of the top border.
                    .top(px(28. * (1. - lift) - label_line / 2.))
                    .when(rtl, |d| d.right(px(16.)))
                    .when(!rtl, |d| d.left(px(16.)))
                    .child(
                        Text::new(label)
                            .role(Role::BodyLarge)
                            .size(label_size)
                            .line_height(label_line)
                            .color(label_color),
                    )
            }));
        div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_col()
            .min_w_0()
            // Half of the label stands above the border (TextFieldImpl.kt:2177,2211).
            .when(label_above, |d| d.pt(px(8.)))
            .map(|d| match width {
                Some(width) if width.is_finite() => d.w(px(width)).max_w_full(),
                _ => d.w_full(),
            })
            .child(if sidebar {
                effects::glass(div(), Glass::Control, &theme, radius)
                    .child(face)
                    .into_any_element()
            } else {
                div()
                    .rounded(px(radius))
                    .when(!outline && !page, |d| d.bg(fill))
                    .child(face)
                    .into_any_element()
            })
            .children(self.supporting.map(|text| {
                div()
                    .pt(px(4.))
                    .px(px(16.))
                    .child(Text::new(text).role(Role::BodySmall).color(if self.error {
                        c.error
                    } else {
                        c.on_surface_variant
                    }))
            }))
    }
}

/// A border whose top edge leaves room for the label standing on it (OutlinedTextField.kt:562–595).
fn outline_with_gap(
    bounds: Bounds<Pixels>,
    radius: f32,
    thickness: f32,
    color: Hsla,
    gap: f32,
    rtl: bool,
    window: &mut Window,
) {
    let mut paint = |mask: Bounds<Pixels>| {
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            window.paint_quad(quad(
                bounds,
                px(radius),
                transparent_black(),
                px(thickness),
                color,
                BorderStyle::Solid,
            ))
        })
    };
    if gap <= 0. {
        return paint(bounds);
    }
    let (near, far) = (px(16. - 4.), px(16. + 4. + gap));
    let (left, right) = if rtl {
        (bounds.right() - far, bounds.right() - near)
    } else {
        (bounds.left() + near, bounds.left() + far)
    };
    let cut = bounds.top() + px(8.);
    paint(Bounds::from_corners(
        bounds.origin,
        point(left.max(bounds.left()), cut),
    ));
    paint(Bounds::from_corners(
        point(right.min(bounds.right()), bounds.top()),
        point(bounds.right(), cut),
    ));
    paint(Bounds::from_corners(
        point(bounds.left(), cut),
        bounds.bottom_right(),
    ));
}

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
    Act,
    button::{Button, ButtonKind, Clickable},
    description::DescriptionView,
    divider::Divider,
    icon_button::IconButton,
    menu_parts::SheetGrip,
    pad_inline,
    progress::Progress,
    text::Text,
};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{
        Button as Behavior, LayoutDirection, TestSupportExt as _,
        input::{InputAccessibility, InputEditorStyle, InputEvent, Textarea, TextareaState},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// What DescriptionView gives links; "41 replies" is one too.
fn link_color() -> Hsla {
    rgb(0x00b0ff).into()
}

type Written = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
fn small_button(
    id: impl Into<ElementId>,
    label: SharedString,
    face: Div,
    ink: Hsla,
    radius: f32,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> Behavior {
    Clickable {
        id: id.into(),
        label,
        face: face.relative(),
        ink,
        radius,
        dense: true,
        disabled: false,
        glass: false,
        checked: None,
        click: Some(Box::new(move |_, window, cx| act(window, cx))),
    }
    .render(window, cx)
}

/// "41 replies" and "Show more replies".
#[derive(IntoElement)]
pub struct CommentLink {
    id: ElementId,
    label: SharedString,
    act: Act,
}
impl CommentLink {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            act: Rc::new(act),
        }
    }
}
impl RenderOnce for CommentLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = Text::new(self.label.clone())
            .role(Role::LabelSmall)
            .color(link_color());
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .child(small_button(
                self.id,
                self.label,
                div().child(text),
                link_color(),
                0.,
                self.act,
                window,
                cx,
            ))
    }
}

/// The top of the comments: the handle, how many there are and the way out.
#[derive(IntoElement)]
pub struct CommentsHeader {
    count: Option<SharedString>,
    close: Act,
}
impl CommentsHeader {
    pub fn new(
        count: Option<impl Into<SharedString>>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            count: count.map(Into::into),
            close: Rc::new(close),
        }
    }
}
impl RenderOnce for CommentsHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let close = self.close;
        div()
            .w_full()
            .flex_shrink_0()
            .child(SheetGrip::new(32., 8., 6.))
            .child(
                pad_inline(div(), 20., 8., rtl)
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(
                                Text::new(t!(comments))
                                    .role(Role::TitleMedium)
                                    .color(colors.content),
                            )
                            .children(self.count.map(|count| {
                                Text::new(count)
                                    .role(Role::BodyMedium)
                                    .color(colors.subtitle)
                            })),
                    )
                    .child(
                        IconButton::new(
                            "comments-close",
                            Icon::Close,
                            t!(customactivityoncrash_error_activity_error_details_close),
                        )
                        .color(colors.content)
                        .on_click(move |_, window, cx| close(window, cx)),
                    ),
            )
            .child(div().px(px(20.)).child(Divider::horizontal()))
    }
}

/// Instead of the comments: that they load, that there are none, or that they could not be read.
#[derive(IntoElement)]
pub enum CommentsNotice {
    Loading,
    TurnedOff,
    Failed(Act),
    /// At the end of the list: more of it on its way.
    More,
    MoreFailed(Act),
    /// Under a comment whose replies are being read.
    Replies,
}
impl RenderOnce for CommentsNotice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let words = |text: &'static str| {
            Text::new(text)
                .role(Role::BodyMedium)
                .color(colors.subtitle)
        };
        let retry = |act: Act| {
            Button::new("comments-retry", t!(retry))
                .kind(ButtonKind::Text)
                .color(colors.content)
                .on_click(move |_, window, cx| act(window, cx))
        };
        let ring = |size: f32, color: Hsla| {
            Progress::circular("comments-loading", t!(loading))
                .extent(size)
                .stroke(3.)
                .color(color)
        };
        let page = || div().w_full().pt(px(48.)).flex().flex_col().items_center();
        let end = || div().w_full().py(px(12.)).flex().justify_center();
        match self {
            Self::Loading => page().child(ring(24., colors.content)),
            Self::TurnedOff => page().child(words(t!(comments_turned_off))),
            Self::Failed(act) => page()
                .child(words(t!(comments_load_error)))
                .child(retry(act)),
            Self::More => end().child(ring(18., colors.subtitle)),
            Self::MoreFailed(act) => end().child(retry(act)),
            Self::Replies => div()
                .w_full()
                .pt(px(10.))
                .flex()
                .justify_center()
                .child(ring(18., colors.subtitle)),
        }
    }
}

/// How the signed-in listener has taken a comment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reaction {
    #[default]
    None,
    Liked,
    Disliked,
}

/// One comment, or one reply under it in a smaller size (CommentsBottomSheet.kt, CommentRow).
#[derive(IntoElement)]
pub struct CommentRow {
    pub id: ElementId,
    pub reply: bool,
    /// Of the row, avatar and all.
    pub width: f32,
    pub avatar: Picture,
    pub author: SharedString,
    pub verified: bool,
    pub time: SharedString,
    pub text: SharedString,
    pub reaction: Reaction,
    pub likes: SharedString,
    pub hearted: bool,
    pub on_time: Written,
    pub on_url: Written,
    pub on_like: Act,
    pub on_dislike: Act,
    pub on_reply: Act,
    pub footer: Vec<AnyElement>,
}

impl RenderOnce for CommentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (avatar, gap) = if self.reply { (24., 10.) } else { (36., 12.) };
        let sub = |name: &'static str| -> ElementId { (self.id.clone(), name).into() };
        let small = |text: SharedString| {
            Text::new(text)
                .role(Role::BodySmall)
                .color(colors.subtitle)
                .lines(1)
        };
        let signed = !self.author.is_empty();
        let header = div()
            .flex()
            .items_center()
            .min_w_0()
            .when(rtl, |d| d.flex_row_reverse())
            .when(signed, |d| {
                d.child(div().min_w_0().child(small(self.author)))
            })
            .when(self.verified, |d| {
                d.child(pad_inline(div(), 3., 0., rtl).flex_shrink_0().child(icon(
                    Icon::CheckCircle,
                    12.,
                    colors.subtitle,
                )))
            })
            .when(!self.time.is_empty(), |d| {
                let time = if signed {
                    format!("\u{a0}· {}", self.time).into()
                } else {
                    self.time
                };
                d.child(div().flex_shrink_0().child(small(time)))
            });
        let (time, url) = (self.on_time, self.on_url);
        let text = DescriptionView::new(sub("text"), self.text, self.width - avatar - gap)
            .collapsed_lines(4)
            .color(colors.content)
            .on_time(move |text, window, cx| time(text, window, cx))
            .on_url(move |text, window, cx| url(text, window, cx));
        let liked = self.reaction == Reaction::Liked;
        let disliked = self.reaction == Reaction::Disliked;
        let shade = |on: bool| if on { colors.content } else { colors.subtitle };
        let like = small_button(
            sub("like"),
            t!(like).into(),
            div()
                .p(px(4.))
                .flex()
                .items_center()
                .gap(px(6.))
                .when(rtl, |d| d.flex_row_reverse())
                .child(icon(
                    if liked {
                        Icon::ThumbUp
                    } else {
                        Icon::ThumbUpOutline
                    },
                    16.,
                    shade(liked),
                ))
                .children((!self.likes.is_empty()).then(|| {
                    Text::new(self.likes)
                        .role(Role::BodySmall)
                        .color(shade(liked))
                })),
            colors.content,
            12.,
            self.on_like,
            window,
            cx,
        );
        let dislike = small_button(
            sub("dislike"),
            t!(dislike_on_youtube).into(),
            div().p(px(4.)).child(icon(
                if disliked {
                    Icon::ThumbDown
                } else {
                    Icon::ThumbDownOutline
                },
                16.,
                shade(disliked),
            )),
            colors.content,
            12.,
            self.on_dislike,
            window,
            cx,
        );
        let reply = small_button(
            sub("reply"),
            t!(reply).into(),
            div().p(px(4.)).child(
                Text::new(t!(reply))
                    .role(Role::LabelSmall)
                    .color(colors.subtitle),
            ),
            colors.content,
            8.,
            self.on_reply,
            window,
            cx,
        );
        div()
            .id(self.id.clone())
            .test_support()
            .w(px(self.width))
            .flex()
            .items_start()
            .gap(px(gap))
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                div()
                    .size(px(avatar))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(colors.handle)
                    .child(self.avatar.paint(sub("avatar"), avatar / 2.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(header)
                    .child(div().mt(px(4.)).child(text))
                    .child(
                        div()
                            .mt(px(4.))
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(like)
                            .child(dislike)
                            .child(reply)
                            .children(
                                self.hearted
                                    .then(|| icon(Icon::BaselineFavorite24, 14., colors.content)),
                            ),
                    )
                    .children(self.footer),
            )
    }
}

/// What the bottom of the comments has to say: a box to write in, or that writing needs an account.
#[derive(IntoElement)]
pub struct CommentBox {
    pub signed_in: bool,
    pub avatar: Picture,
    pub draft: SharedString,
    pub placeholder: SharedString,
    pub replying_to: Option<SharedString>,
    pub posting: bool,
    pub on_type: Typed,
    pub on_focus: Act,
    pub on_cancel_reply: Act,
    pub on_post: Act,
    pub on_log_in: Act,
}

impl RenderOnce for CommentBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let bar = div()
            .id("comment-box")
            .test_support()
            .w_full()
            .flex_shrink_0()
            .bg(colors.container)
            .child(Divider::horizontal());
        if !self.signed_in {
            let log_in = self.on_log_in;
            return bar
                .child(
                    pad_inline(div(), 20., 8., rtl)
                        .py(px(4.))
                        .flex()
                        .items_center()
                        .when(rtl, |d| d.flex_row_reverse())
                        .child(
                            div().flex_1().min_w_0().child(
                                Text::new(t!(comments_log_in_hint))
                                    .role(Role::BodyMedium)
                                    .color(colors.subtitle),
                            ),
                        )
                        .child(
                            Button::new("comments-log-in", t!(log_in))
                                .kind(ButtonKind::Text)
                                .color(colors.content)
                                .on_click(move |_, window, cx| log_in(window, cx)),
                        ),
                )
                .into_any_element();
        }
        let cancel = self.on_cancel_reply;
        let reply = self.replying_to.map(|author| {
            pad_inline(div(), 18., 12., rtl)
                .pt(px(8.))
                .flex()
                .items_center()
                .when(rtl, |d| d.flex_row_reverse())
                .child(
                    div().flex_1().min_w_0().child(
                        Text::new(t!(replying_to, author))
                            .role(Role::BodySmall)
                            .color(colors.subtitle)
                            .lines(1),
                    ),
                )
                .child(small_button(
                    "cancel-reply",
                    t!(cancel).into(),
                    div()
                        .p(px(4.))
                        .child(icon(Icon::Close, 16., colors.subtitle)),
                    colors.content,
                    12.,
                    cancel,
                    window,
                    cx,
                ))
        });
        let post = self.on_post;
        let written = !self.draft.trim().is_empty();
        let send = written.then(|| {
            let slot = pad_inline(div(), 4., 0., rtl).flex_shrink_0();
            if self.posting {
                slot.p(px(12.)).child(
                    Progress::circular("comment-posting", t!(loading))
                        .extent(20.)
                        .stroke(2.)
                        .color(colors.content),
                )
            } else {
                slot.child(
                    IconButton::new("comment-send", Icon::Send, t!(send))
                        .color(colors.content)
                        .on_click(move |_, window, cx| post(window, cx)),
                )
            }
        });
        bar.children(reply)
            .child(
                div()
                    .px(px(16.))
                    .py(px(8.))
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(
                        div()
                            .size(px(32.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(colors.handle)
                            .child(self.avatar.paint("comment-own-avatar", 16.)),
                    )
                    .child(
                        pad_inline(div(), 12., 0., rtl)
                            .flex_1()
                            .min_w_0()
                            .child(Field {
                                draft: self.draft,
                                placeholder: self.placeholder,
                                on_type: self.on_type,
                                on_focus: self.on_focus,
                            }),
                    )
                    .children(send),
            )
            .into_any_element()
    }
}

#[derive(IntoElement)]
struct Field {
    draft: SharedString,
    placeholder: SharedString,
    on_type: Typed,
    on_focus: Act,
}

struct Editor {
    text: Entity<TextareaState>,
    /// What both sides last agreed on: only another draft than this one replaces what is being typed.
    draft: SharedString,
    placeholder: SharedString,
    on_type: Typed,
    on_focus: Act,
    _events: Subscription,
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let style = Role::BodyMedium.resolve(&theme, None, Some(colors.content));
        let editor = window.use_keyed_state("comment-field", cx, |window, cx| {
            let text = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 4));
            let events = cx.subscribe_in(
                &text,
                window,
                |this: &mut Editor, text, event: &InputEvent, window, cx| {
                    match event {
                        InputEvent::Change => {
                            this.draft = text.read(cx).value();
                            (this.on_type.clone())(this.draft.clone(), window, cx);
                        }
                        InputEvent::Focus => (this.on_focus.clone())(window, cx),
                        _ => {}
                    }
                    window.refresh();
                },
            );
            Editor {
                text,
                draft: SharedString::default(),
                placeholder: SharedString::default(),
                on_type: self.on_type.clone(),
                on_focus: self.on_focus.clone(),
                _events: events,
            }
        });
        let (text, redrafted, renamed) = editor.update(cx, |editor, _| {
            editor.on_type = self.on_type;
            editor.on_focus = self.on_focus;
            let renamed = editor.placeholder != self.placeholder;
            editor.placeholder.clone_from(&self.placeholder);
            let redrafted = editor.draft != self.draft;
            editor.draft.clone_from(&self.draft);
            (editor.text.clone(), redrafted, renamed)
        });
        text.update(cx, |text, cx| {
            if redrafted {
                text.set_value(self.draft.clone(), window, cx);
            }
            if renamed {
                text.set_placeholder(self.placeholder.clone(), window, cx);
            }
            text.set_text_align(
                if rtl {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
                cx,
            );
            text.set_accessibility(
                InputAccessibility::new(Some(gpui_kit::Role::TextInput))
                    .with_label(Some(self.placeholder)),
            );
            text.set_editor_style(InputEditorStyle {
                foreground: colors.content,
                muted_foreground: colors.subtitle,
                caret: colors.content,
                selection: theme.scheme.primary.opacity(0.4),
                ..InputEditorStyle::default()
            });
        });
        let focus = text.read(cx).focus_handle(cx);
        div()
            .id("comment-field-body")
            .test_support()
            .w_full()
            .rounded(px(20.))
            .bg(colors.content.opacity(0.08))
            .px(px(16.))
            .py(px(10.))
            .font(style.font.clone())
            .text_size(style.size)
            .line_height(style.line_height(&self.draft, window, cx))
            .text_color(style.color)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // A drag in here selects text; the sheet around it must not follow.
                cx.stop_propagation();
                focus.focus(window, cx);
            })
            .child(Textarea::new(&text))
    }
}

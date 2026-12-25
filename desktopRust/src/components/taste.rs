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

//! "What's your music taste?" in every state its reading goes through (TasteCard.kt).

use super::{
    button::{Button, ButtonKind, Clickable},
    entry_card::disc,
    icon_button::IconButton,
    progress::Progress,
    reveal::Settling,
    stats::row,
    text::Text,
};
use crate::{
    artwork::Picture,
    i18n::figures,
    icons::{Icon, icon},
    models::taste::{Failure, FailureKind, Profile},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

const GUTTER: f32 = 14.;
const RADIUS: f32 = 20.;

#[derive(Clone)]
pub enum TasteState {
    Invite,
    NotEnough { needed: i64, so_far: i64 },
    Waiting,
    Failed(Failure),
    Ready { profile: Profile, again: bool },
}

#[derive(IntoElement)]
pub struct TasteCard {
    id: ElementId,
    state: TasteState,
    faces: Vec<Picture>,
    ask: Act,
    settings: Act,
    share: Act,
    copy: Act,
}

impl TasteCard {
    /// `faces` are the top artists', the first one on top.
    pub fn new(id: impl Into<ElementId>, state: TasteState, faces: Vec<Picture>) -> Self {
        let nothing: Act = Rc::new(|_, _| ());
        Self {
            id: id.into(),
            state,
            faces,
            ask: nothing.clone(),
            settings: nothing.clone(),
            share: nothing.clone(),
            copy: nothing,
        }
    }
    pub fn on_ask(mut self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.ask = Rc::new(act);
        self
    }
    pub fn on_settings(mut self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.settings = Rc::new(act);
        self
    }
    pub fn on_share(mut self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.share = Rc::new(act);
        self
    }
    pub fn on_copy(mut self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.copy = Rc::new(act);
        self
    }
}

/// What every card on the Your library tab is painted with: white where the panel under it is already grey.
fn ground(theme: &Theme) -> Hsla {
    if theme.dark {
        theme.scheme.surface_container_high
    } else {
        theme.scheme.surface_container_lowest
    }
}

/// What a row says and offers.
struct RowFace {
    title: SharedString,
    text: SharedString,
    failed: bool,
    end: AnyElement,
}

impl RenderOnce for TasteCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let scheme = theme.scheme.clone();
        let ready_disc = || disc(Icon::TipsAndUpdates, scheme.primary, scheme.on_primary);
        let id = self.id.clone();
        let content = match self.state.clone() {
            TasteState::Ready { profile, again } => {
                self.reading(&profile, again, &theme, cx).into_any_element()
            }
            TasteState::Invite => {
                let ask = self.ask.clone();
                let label = t!(taste_title);
                let face = self.row(
                    RowFace {
                        title: label.into(),
                        text: t!(taste_invite).into(),
                        failed: false,
                        end: ready_disc().into_any_element(),
                    },
                    &theme,
                    cx,
                );
                Clickable {
                    id: "taste-ask".into(),
                    label: label.into(),
                    face,
                    ink: scheme.on_surface,
                    radius: RADIUS,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(Box::new(move |_, window, cx| ask(window, cx))),
                }
                .render(window, cx)
                .w_full()
                .into_any_element()
            }
            TasteState::NotEnough { needed, so_far } => self
                .row(
                    RowFace {
                        title: t!(taste_title).into(),
                        text: t!(taste_not_enough_data, needed, so_far).into(),
                        failed: false,
                        end: disc(
                            Icon::TipsAndUpdates,
                            scheme.on_surface.opacity(0.12),
                            scheme.on_surface.opacity(0.38),
                        )
                        .into_any_element(),
                    },
                    &theme,
                    cx,
                )
                .into_any_element(),
            TasteState::Waiting => {
                let title = t!(taste_loading_title);
                let turning = div()
                    .size(px(44.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(scheme.primary)
                    .child(
                        Progress::circular("taste-waiting", title)
                            .extent(22.)
                            .stroke(3.)
                            .color(scheme.on_primary)
                            .track_color(scheme.on_primary.opacity(0.25)),
                    );
                self.row(
                    RowFace {
                        title: title.into(),
                        text: t!(taste_loading).into(),
                        failed: false,
                        end: turning.into_any_element(),
                    },
                    &theme,
                    cx,
                )
                .into_any_element()
            }
            TasteState::Failed(failure) => {
                // A refused key or model is put right in Settings; anything else is worth another try.
                let again = failure.kind == FailureKind::Temporary;
                let act = if again {
                    self.ask.clone()
                } else {
                    self.settings.clone()
                };
                let way_out =
                    Button::new("taste-fix", if again { t!(retry) } else { t!(settings) })
                        .kind(ButtonKind::Tonal)
                        .compact()
                        .on_click(move |_, window, cx| act(window, cx));
                self.row(
                    RowFace {
                        title: if failure.kind == FailureKind::NotConfigured {
                            t!(taste_not_configured_title)
                        } else {
                            t!(taste_error_title)
                        }
                        .into(),
                        text: complaint(&failure).into(),
                        failed: true,
                        end: way_out.into_any_element(),
                    },
                    &theme,
                    cx,
                )
                .into_any_element()
            }
        };
        Settling::new(id, content)
    }
}

fn complaint(failure: &Failure) -> String {
    if failure.kind == FailureKind::NotConfigured {
        return t!(taste_not_configured).to_owned();
    }
    let detail = failure
        .message
        .as_deref()
        .filter(|detail| !detail.trim().is_empty())
        .unwrap_or(t!(taste_error_generic));
    match failure.status_code {
        Some(code) => t!(taste_error_with_code, detail, code),
        None => detail.to_owned(),
    }
}

impl TasteCard {
    fn card(theme: &Theme) -> Div {
        div()
            .relative()
            .w_full()
            .rounded(px(RADIUS))
            .bg(ground(theme))
            .p(px(GUTTER))
    }

    fn row(&self, face: RowFace, theme: &Theme, cx: &App) -> Div {
        let scheme = &theme.scheme;
        let stack = (!self.faces.is_empty()).then(|| {
            ArtistStack {
                faces: self.faces.clone(),
                size: 38.,
                overlap: 12.,
                ring: ground(theme),
            }
            .into_any_element()
        });
        let gap = |width: f32| div().w(px(width)).flex_shrink_0();
        Self::card(theme).child(
            row(cx)
                .w_full()
                .items_center()
                .children(stack.map(|stack| row(cx).flex_shrink_0().child(stack).child(gap(14.))))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            row(cx)
                                .items_center()
                                .gap(px(6.))
                                .when(face.failed, |el| {
                                    el.child(icon(Icon::Error, 16., scheme.error))
                                })
                                .child(
                                    div().flex_1().min_w_0().child(
                                        Text::new(face.title)
                                            .role(Role::TitleSmall)
                                            .color(scheme.on_surface)
                                            .lines(2),
                                    ),
                                ),
                        )
                        .child(
                            Text::new(face.text)
                                .role(Role::BodySmall)
                                .color(scheme.on_surface_variant)
                                .lines(3),
                        ),
                )
                .child(gap(12.))
                .child(div().flex_shrink_0().child(face.end)),
        )
    }

    fn reading(self, profile: &Profile, again: bool, theme: &Theme, cx: &App) -> Div {
        let scheme = &theme.scheme;
        let muted = scheme.on_surface_variant;
        let (ask, share, copy) = (self.ask, self.share, self.copy);
        let small = |text: String| {
            div()
                .flex_1()
                .min_w_0()
                .child(Text::new(text).role(Role::BodySmall).color(muted).lines(1))
        };
        let stack = (!self.faces.is_empty()).then(|| {
            row(cx)
                .flex_shrink_0()
                .child(ArtistStack {
                    faces: self.faces,
                    size: 24.,
                    overlap: 7.,
                    ring: ground(theme),
                })
                .child(div().w(px(10.)))
        });
        let regenerate = if again {
            div()
                .px(px(12.))
                .child(
                    Progress::circular("taste-again", t!(taste_loading_title))
                        .extent(20.)
                        .stroke(2.),
                )
                .into_any_element()
        } else {
            Button::new("taste-regenerate", t!(taste_regenerate))
                .kind(ButtonKind::Text)
                .on_click(move |_, window, cx| ask(window, cx))
                .into_any_element()
        };
        Self::card(theme)
            .flex()
            .flex_col()
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .children(stack)
                    .child(small(figures::uppercase(t!(taste_eyebrow))))
                    .child(
                        IconButton::new(
                            "taste-copy",
                            Icon::ContentCopy,
                            t!(customactivityoncrash_error_activity_error_details_copy),
                        )
                        .color(muted)
                        .on_click(move |_, window, cx| copy(window, cx)),
                    ),
            )
            .child(div().h(px(12.)).flex_shrink_0())
            .child(
                Text::new(profile.headline.clone())
                    .role(Role::TitleMedium)
                    .color(scheme.on_surface),
            )
            .child(div().h(px(6.)).flex_shrink_0())
            .child(
                Text::new(profile.summary.clone())
                    .role(Role::BodyMedium)
                    .color(muted),
            )
            .child(div().h(px(12.)).flex_shrink_0())
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .child(small(t!(
                        taste_created_on,
                        figures::day(profile.generated_on)
                    )))
                    .child(regenerate)
                    .child(div().w(px(4.)).flex_shrink_0())
                    .child(
                        Button::new("taste-share", t!(share))
                            .leading_icon(Icon::Share)
                            .disabled(again)
                            .on_click(move |_, window, cx| share(window, cx)),
                    ),
            )
    }
}

/// Faces over one another, each ringed in the colour under them so that three stay three.
#[derive(IntoElement)]
struct ArtistStack {
    faces: Vec<Picture>,
    size: f32,
    overlap: f32,
    ring: Hsla,
}
impl RenderOnce for ArtistStack {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let blank = Theme::current(cx).scheme.surface_container_highest;
        let step = self.size - self.overlap;
        let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();
        let (size, ring) = (px(self.size), self.ring);
        div()
            .relative()
            .flex_shrink_0()
            .w(size + px(step * (self.faces.len() - 1) as f32))
            .h(size)
            .children(
                self.faces
                    .into_iter()
                    .enumerate()
                    .rev()
                    .map(|(index, face)| {
                        let x = px(step * index as f32);
                        div()
                            .absolute()
                            .top_0()
                            .map(|el| if rtl { el.right(x) } else { el.left(x) })
                            .size(size)
                            .rounded_full()
                            .bg(blank)
                            .child(face.paint(("taste-face", index), self.size / 2.).bare())
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .rounded_full()
                                    .border_2()
                                    .border_color(ring),
                            )
                    }),
            )
    }
}

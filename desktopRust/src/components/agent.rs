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

//! What the agent's chat is made of (AgentLines.kt): what was said and done, the run it looks after, and the change to
//! a playlist that waits for the user, which the dialog for AI apps shows as well.

use super::{
    Act, On,
    button::{Button, ButtonKind, Clickable},
    icon_button::IconButton,
    markdown::Markdown,
    progress::{Sound, SoundBars},
    states::LoadingIndicator,
    text::Text,
    text_field::{OutlinedTextField, PlainField},
    window_bar::raised,
};
use crate::{
    artwork::Picture,
    effects::{Glass, glass},
    icons::{Icon, icon},
    t,
    theme::{Theme, metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

const CARD: f32 = 18.;
const BUTTON: f32 = 40.;
const SEND: f32 = 40.;
const FEW_SONGS: usize = 3;

fn row(cx: &App) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .when(LayoutDirection::global(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        })
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> Text {
    Text::new(text)
        .role(Role::BodySmall)
        .color(Theme::current(cx).scheme.on_surface_variant)
}

fn plain(text: impl Into<SharedString>, role: Role, cx: &App) -> Text {
    Text::new(text)
        .role(role)
        .color(Theme::current(cx).scheme.on_surface)
}

/// A filled card, as those of Settings.
fn card(cx: &App) -> Div {
    div()
        .w_full()
        .rounded(px(CARD))
        .bg(Theme::current(cx).scheme.on_surface.opacity(0.08))
        .p(px(14.))
}

/// One with nothing but its border.
fn outlined(cx: &App) -> Div {
    div()
        .w_full()
        .rounded(px(CARD))
        .border_1()
        .border_color(Theme::current(cx).scheme.outline_variant)
}

/// What the user said.
#[derive(IntoElement)]
pub struct Asked(pub SharedString);

impl RenderOnce for Asked {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Said from the end of the line, whichever side that is.
        let row = div().w_full().flex();
        let row = if rtl {
            row.justify_start()
        } else {
            row.justify_end()
        };
        row.child(
            div()
                .max_w(relative(0.8))
                .rounded(px(CARD))
                .when(rtl, |bubble| bubble.rounded_bl(px(4.)))
                .when(!rtl, |bubble| bubble.rounded_br(px(4.)))
                .bg(Theme::current(cx).scheme.surface_container_highest)
                .px(px(14.))
                .py(px(9.))
                .child(plain(self.0, Role::BodyMedium, cx)),
        )
    }
}

/// What the agent said, which models like to write in Markdown.
#[derive(IntoElement)]
pub struct Said {
    pub id: i64,
    pub text: SharedString,
    pub width: f32,
}

impl RenderOnce for Said {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Markdown {
            id: format!("agent-said-{}", self.id).into(),
            source: self.text,
            width: self.width,
            role: Role::BodyMedium,
            ink: Some(Theme::current(cx).scheme.on_surface),
            open: Rc::new(|url, _, cx| cx.open_url(url)),
        }
    }
}

/// Something the agent has done, or does right now.
#[derive(IntoElement)]
pub struct Deed {
    pub text: SharedString,
    pub working: bool,
    pub in_vain: bool,
}

impl RenderOnce for Deed {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let row = row(cx).gap(px(8.));
        if self.working {
            return row
                .child(LoadingIndicator::new("agent-working").scale(0.5))
                .child(plain(self.text, Role::BodySmall, cx));
        }
        let ink = Theme::current(cx).scheme.on_surface_variant;
        let symbol = if self.in_vain {
            Icon::Info
        } else {
            Icon::Check
        };
        row.child(icon(symbol, 14., ink))
            .child(quiet(self.text, cx))
    }
}

fn save_button(id: impl Into<ElementId>, saved: bool, save: Act) -> Button {
    let (label, symbol) = if saved {
        (t!(agent_saved_playlist), Icon::Check)
    } else {
        (t!(agent_save_playlist), Icon::PlaylistAdd)
    };
    Button::new(id, label)
        .role(Role::LabelSmall)
        .kind(ButtonKind::Outlined)
        .glass()
        .compact()
        .leading_icon(symbol)
        .disabled(saved)
        .on_click(move |_, window, cx| save(window, cx))
}

/// The songs that were started: a few of them, until all are asked for.
#[derive(IntoElement)]
pub struct SongsCard {
    pub id: i64,
    /// Those that show.
    pub rows: Vec<AnyElement>,
    /// None once all of them do.
    pub more: Option<Act>,
    pub saved: bool,
    pub save: Act,
}

impl SongsCard {
    /// How many show at first.
    pub const FEW: usize = FEW_SONGS;
}

impl RenderOnce for SongsCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let more = self.more.map(|more| {
            Button::new(("agent-more", self.id as u64), t!(agent_show_more))
                .role(Role::LabelSmall)
                .kind(ButtonKind::Outlined)
                .glass()
                .compact()
                .on_click(move |_, window, cx| more(window, cx))
        });
        let buttons = row(cx)
            .flex_wrap()
            .px(px(12.))
            .py(px(8.))
            .gap(px(8.))
            .children(more)
            .child(save_button(
                ("agent-save", self.id as u64),
                self.saved,
                self.save,
            ));
        outlined(cx).py(px(4.)).children(self.rows).child(buttons)
    }
}

/// What the agent keeps in mind from now on.
#[derive(IntoElement)]
pub struct RememberedCard {
    pub id: i64,
    pub text: SharedString,
    pub undone: bool,
    pub undo: Act,
}

impl RenderOnce for RememberedCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = if self.undone {
            t!(agent_forgotten)
        } else {
            t!(agent_remembered)
        };
        let scheme = Theme::current(cx).scheme;
        let undo = self.undo;
        let undo = (!self.undone).then(|| {
            Button::new(("agent-undo", self.id as u64), t!(undo))
                .role(Role::LabelSmall)
                .kind(ButtonKind::Text)
                .color(scheme.on_surface)
                .compact()
                .on_click(move |_, window, cx| undo(window, cx))
        });
        outlined(cx).px(px(14.)).py(px(8.)).child(
            row(cx)
                .gap(px(10.))
                .child(icon(Icon::TipsAndUpdates, 20., scheme.on_surface_variant))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(plain(title, Role::LabelSmall, cx))
                        .child(quiet(self.text, cx)),
                )
                .children(undo),
        )
    }
}

/// Something that happened in a run.
pub struct Event {
    pub at: SharedString,
    pub title: SharedString,
    pub note: Option<SharedString>,
    pub covers: Vec<Picture>,
    /// Its songs are no longer there.
    pub gone: bool,
}

/// The run the agent looks after, or one that is over, with everything that happened in it.
#[derive(IntoElement)]
pub struct RunCard {
    pub id: i64,
    pub title: SharedString,
    /// When it ends, or from when to when it went.
    pub span: SharedString,
    /// How much of it is over; None for one with no end.
    pub share: Option<f32>,
    pub over: bool,
    /// Whether music plays right now.
    pub sounding: bool,
    pub events: Vec<Event>,
    /// None while the agent works.
    pub change: Option<Act>,
    pub stop: Act,
    /// None while it goes on, and for one with no songs; whether they are saved already.
    pub saved: Option<bool>,
    pub save: Act,
}

impl RenderOnce for RunCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        let (id, over) = (self.id as u64, self.over);
        let state = if over {
            icon(Icon::Check, 20., scheme.on_surface_variant).into_any_element()
        } else {
            // They sway by themselves: how loud the song is, only the queue asks for.
            let sound = Sound {
                playing: self.sounding,
                ..Sound::default()
            };
            div()
                .w(px(SoundBars::WIDTH))
                .h(px(SoundBars::HEIGHT))
                .flex_shrink_0()
                .child(SoundBars::new(
                    ("agent-run-plays", id),
                    sound,
                    scheme.primary,
                ))
                .into_any_element()
        };
        let line = self.share.map(|share| {
            div()
                .mt(px(10.))
                .w_full()
                .h(px(4.))
                .rounded_full()
                .bg(scheme.on_surface.opacity(0.15))
                .child(
                    div()
                        .w(relative(share))
                        .h_full()
                        .rounded_full()
                        .bg(scheme.primary),
                )
        });
        let change = self.change;
        let buttons = (!over).then(|| {
            let still = change.is_none();
            let stop = self.stop;
            row(cx)
                .flex_wrap()
                .mt(px(10.))
                .gap(px(8.))
                .child(
                    Button::new(("agent-run-change", id), t!(change))
                        .role(Role::LabelSmall)
                        .height(BUTTON)
                        .kind(ButtonKind::Tonal)
                        .glass()
                        .disabled(still)
                        .on_click(move |_, window, cx| {
                            if let Some(change) = &change {
                                change(window, cx);
                            }
                        }),
                )
                .child(
                    Button::new(("agent-run-stop", id), t!(agent_stop))
                        .role(Role::LabelSmall)
                        .height(BUTTON)
                        .kind(ButtonKind::Tonal)
                        .glass()
                        .on_click(move |_, window, cx| stop(window, cx)),
                )
        });
        let about = row(cx)
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(plain(self.title, Role::TitleSmall, cx).lines(1))
                    .child(quiet(self.span, cx)),
            )
            .child(state);
        let events: Vec<_> = self
            .events
            .into_iter()
            .enumerate()
            .map(|(index, it)| event((id, index), it, cx))
            .collect();
        let save = self.save;
        let save = self
            .saved
            .map(|saved| row(cx).child(save_button(("agent-run-save", id), saved, save)));
        div()
            .id(("agent-run", id))
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(card(cx).child(about).children(line).children(buttons))
            .children(events)
            .children(save)
    }
}

fn event((run, index): (u64, usize), event: Event, cx: &App) -> Div {
    let covers = event.covers.iter().enumerate().map(|(place, cover)| {
        let id = SharedString::from(format!("agent-run-{run}-{index}-{place}"));
        div()
            .size(px(44.))
            .child(cover.clone().paint(id, ARTWORK_RADIUS))
    });
    let covers: Vec<_> = covers.collect();
    row(cx)
        .items_start()
        .px(px(4.))
        .gap(px(12.))
        .child(div().w(px(40.)).flex_shrink_0().child(quiet(event.at, cx)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(plain(event.title, Role::LabelSmall, cx))
                .children(event.note.map(|note| quiet(note, cx)))
                .when(!covers.is_empty(), |el| {
                    el.child(
                        row(cx)
                            .mt(px(6.))
                            .gap(px(6.))
                            .opacity(if event.gone { 0.35 } else { 1. })
                            .children(covers),
                    )
                }),
        )
}

/// Something the user has to see to before the agent goes on.
#[derive(IntoElement)]
pub struct ProblemCard {
    pub title: SharedString,
    pub text: SharedString,
    pub first: (&'static str, Act),
    pub second: (&'static str, Act),
}

impl RenderOnce for ProblemCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ((first, on_first), (second, on_second)) = (self.first, self.second);
        card(cx)
            .id("agent-problem")
            .test_support()
            .child(plain(self.title, Role::TitleSmall, cx))
            .child(quiet(self.text, cx))
            .child(
                row(cx)
                    .flex_wrap()
                    .mt(px(10.))
                    .gap(px(8.))
                    .child(
                        Button::new("agent-problem-first", first)
                            .role(Role::LabelSmall)
                            .height(BUTTON)
                            .kind(ButtonKind::Tonal)
                            .glass()
                            .on_click(move |_, window, cx| on_first(window, cx)),
                    )
                    .child(
                        Button::new("agent-problem-second", second)
                            .role(Role::LabelSmall)
                            .height(BUTTON)
                            .on_click(move |_, window, cx| on_second(window, cx)),
                    ),
            )
    }
}

/// A song of a change to a playlist.
#[derive(Clone)]
pub struct PreviewSong {
    pub title: SharedString,
    pub artists: SharedString,
    pub cover: Picture,
    pub left_out: bool,
}

/// What a change to a playlist would do, and what of it can still be changed.
#[derive(Clone, IntoElement)]
pub struct PreviewBody {
    /// Of a new playlist, whose name can be written here.
    pub name: Option<SharedString>,
    pub about: SharedString,
    pub songs: Vec<PreviewSong>,
    /// All of its songs show, not the first few alone.
    pub whole: bool,
    /// On the button that has them shown.
    pub more: SharedString,
    pub can_leave_out: bool,
    pub on_name: On<SharedString>,
    /// Leaves the song at this place out, or takes it back in.
    pub on_song: On<usize>,
    pub on_whole: Act,
}

impl RenderOnce for PreviewBody {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        let on_name = self.on_name;
        let name = self.name.map(|name| {
            div().mb(px(6.)).child(
                OutlinedTextField::new("ai-preview-name", name, t!(playlist_name))
                    .fill_width()
                    .on_change(move |name, window, cx| on_name(name, window, cx)),
            )
        });
        let count = self.songs.len();
        let shown = if self.whole { count } else { FEW_SONGS };
        let songs: Vec<_> = self
            .songs
            .into_iter()
            .take(shown)
            .enumerate()
            .map(|(place, song)| {
                let on_song = self.on_song.clone();
                let button = self.can_leave_out.then(|| {
                    let (symbol, label) = if song.left_out {
                        (Icon::Add, t!(ai_preview_put_back))
                    } else {
                        (Icon::Close, t!(ai_preview_leave_out))
                    };
                    IconButton::new(("ai-preview-song", place), symbol, label)
                        .size(36.)
                        .icon_size(18.)
                        .dense()
                        .color(scheme.on_surface_variant)
                        .on_click(move |_, window, cx| on_song(place, window, cx))
                });
                let faded = if song.left_out { 0.35 } else { 1. };
                row(cx)
                    .mt(px(8.))
                    .gap(px(12.))
                    .child(
                        div().size(px(40.)).flex_shrink_0().opacity(faded).child(
                            song.cover
                                .paint(("ai-preview-cover", place), ARTWORK_RADIUS),
                        ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .opacity(faded)
                            .child(plain(song.title, Role::LabelSmall, cx).lines(1))
                            .child(quiet(song.artists, cx).lines(1)),
                    )
                    .children(button)
            })
            .collect();
        let on_whole = self.on_whole;
        let more = (shown < count).then(|| {
            row(cx).mt(px(6.)).child(
                Button::new("ai-preview-whole", self.more)
                    .role(Role::LabelSmall)
                    .kind(ButtonKind::Outlined)
                    .glass()
                    .compact()
                    .on_click(move |_, window, cx| on_whole(window, cx)),
            )
        });
        div()
            .w_full()
            .children(name)
            .child(quiet(self.about, cx))
            .children(songs)
            .children(more)
    }
}

/// The same as a card of the chat, with its answers.
#[derive(IntoElement)]
pub struct PreviewCard {
    /// None for a new playlist, whose name stands in its field.
    pub title: Option<SharedString>,
    pub body: PreviewBody,
    pub refuse: &'static str,
    pub accept: &'static str,
    /// Whether there is something left to say yes to.
    pub acceptable: bool,
    pub answer: On<bool>,
}

impl RenderOnce for PreviewCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (no, yes) = (self.answer.clone(), self.answer);
        card(cx)
            .id("agent-preview")
            .test_support()
            .children(self.title.map(|title| plain(title, Role::TitleSmall, cx)))
            .child(self.body)
            .child(
                row(cx)
                    .flex_wrap()
                    .mt(px(12.))
                    .gap(px(8.))
                    .child(
                        Button::new("agent-preview-no", self.refuse)
                            .role(Role::LabelSmall)
                            .height(BUTTON)
                            .kind(ButtonKind::Tonal)
                            .glass()
                            .on_click(move |_, window, cx| no(false, window, cx)),
                    )
                    .child(
                        Button::new("agent-preview-yes", self.accept)
                            .role(Role::LabelSmall)
                            .height(BUTTON)
                            .disabled(!self.acceptable)
                            .on_click(move |_, window, cx| yes(true, window, cx)),
                    ),
            )
    }
}

/// The song that what is asked first will be about.
#[derive(IntoElement)]
pub struct AboutSong {
    pub title: SharedString,
    pub artists: SharedString,
    pub cover: Picture,
}

impl RenderOnce for AboutSong {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        row(cx)
            .id("agent-about-song")
            .test_support()
            .gap(px(12.))
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .child(self.cover.paint("agent-about-cover", ARTWORK_RADIUS)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(plain(self.title, Role::LabelSmall, cx).lines(1))
                    .child(quiet(self.artists, cx).lines(1)),
            )
    }
}

/// What can be said with one press.
#[derive(IntoElement)]
pub struct Suggestions {
    pub words: Vec<SharedString>,
    pub pick: On<SharedString>,
}

impl RenderOnce for Suggestions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const RADIUS: f32 = 10.;
        let theme = Theme::current(cx);
        let (ink, is_glass) = (theme.scheme.on_surface, theme.appearance.liquid_glass);
        let mut chips = Vec::new();
        for (index, words) in self.words.into_iter().enumerate() {
            let (pick, said) = (self.pick.clone(), words.clone());
            let face = div()
                .relative()
                .rounded(px(RADIUS))
                .when(!is_glass, |face| face.bg(ink.opacity(0.1)))
                .px(px(12.))
                .py(px(8.))
                .child(plain(words.clone(), Role::LabelSmall, cx).lines(1));
            let chip = Clickable {
                id: ("agent-suggestion", index).into(),
                label: words,
                face,
                ink,
                radius: RADIUS,
                dense: true,
                disabled: false,
                glass: is_glass,
                checked: None,
                click: Some(Box::new(move |_, window, cx| {
                    pick(said.clone(), window, cx)
                })),
            };
            let chip = chip.render(window, cx);
            chips.push(if is_glass {
                raised(&theme, chip).rounded(px(RADIUS))
            } else {
                div().child(chip)
            });
        }
        row(cx).flex_wrap().gap(px(8.)).children(chips)
    }
}

/// The box to write in, and the button beside it: it sends, or ends what the agent does.
#[derive(IntoElement)]
pub struct WriteBox {
    pub draft: SharedString,
    pub placeholder: SharedString,
    pub working: bool,
    pub on_type: On<SharedString>,
    pub on_send: Act,
    pub on_stop: Act,
}

impl WriteBox {
    pub const HEIGHT: f32 = SEND;
}

impl RenderOnce for WriteBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let (scheme, is_glass) = (&theme.scheme, theme.appearance.liquid_glass);
        let flat = scheme.on_surface.opacity(if is_glass { 0. } else { 0.08 });
        let (working, written) = (self.working, !self.draft.trim().is_empty());
        let (typed, submit) = (self.on_type, self.on_send.clone());
        let field = PlainField::new("agent-write", self.draft, "")
            .placeholder(self.placeholder)
            .shape(SEND, SEND / 2., 16.)
            .fill(flat)
            .focused_after(Duration::from_millis(300))
            .on_change(move |text, window, cx| typed(text, window, cx))
            .on_submit(move |window, cx| submit(window, cx));
        let lit = working || written;
        let (send, stop) = (self.on_send, self.on_stop);
        let label = if working {
            t!(agent_stop)
        } else {
            t!(agent_send)
        };
        let ink = if lit {
            scheme.on_primary
        } else {
            scheme.on_surface.opacity(0.38)
        };
        // It can be pressed all the same: a word that is still being made is written down by that press alone.
        let mut button = IconButton::new("agent-send", Icon::Send, label)
            .size(SEND)
            .icon_size(20.)
            .dense()
            .color(ink)
            .when(is_glass && !lit, IconButton::glass)
            .on_click(move |_, window, cx| match working {
                true => stop(window, cx),
                false => send(window, cx),
            });
        if working {
            button = button.glyph(div().size(px(12.)).rounded(px(3.)).bg(ink));
        }
        row(cx)
            .gap(px(8.))
            .child(div().flex_1().min_w_0().map(|room| {
                if is_glass {
                    let pane = glass(div(), Glass::Pill, &theme, SEND / 2.);
                    room.child(raised(&theme, pane.child(field)))
                } else {
                    room.child(field)
                }
            }))
            .child(
                if is_glass && !lit {
                    raised(&theme, button)
                } else {
                    let fill = if lit { scheme.primary } else { flat };
                    div().rounded_full().bg(fill).child(button)
                }
                .flex_shrink_0(),
            )
    }
}

/// Something told apart as not finished yet.
#[derive(IntoElement)]
pub struct Beta;

impl RenderOnce for Beta {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        div()
            .rounded(px(3.))
            .bg(scheme.on_surface_variant)
            .px(px(5.))
            .child(
                Text::new(t!(agent_beta))
                    .role(Role::LabelSmall)
                    .size(10.)
                    .line_height(15.)
                    .color(scheme.surface),
            )
    }
}

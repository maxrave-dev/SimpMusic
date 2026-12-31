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

//! The Now Playing panel, its styles and the sheets a player opens.
//!
//! A style is a file with one function that draws it out of [`NowPlaying`]; `content` below picks the one to draw.

pub mod apple;
pub mod classic;
mod comments;
mod covers;
pub mod expressive;
mod info;
pub(crate) mod loudness;
mod output;
mod pager;
mod queue;
mod scheme;
pub mod soundcloud;
pub mod state;

pub use self::state::NowPlaying;
pub use crate::{components::now_playing::PlayerAction, models::now_playing::Style};

use self::{
    comments::CommentsSheet, info::InfoSheet, output::OutputSheet, queue::QueueSheet, state::Tick,
};
use super::{
    lyrics::{
        card::{self, Card, Votes},
        state::PlayerLyrics,
        view::{Fullscreen, Inline},
    },
    menus::{self, Act, SongMenu},
    nav::{self, Route},
    session, video,
};
use crate::{
    artwork::Artwork,
    components::tip::TipLayer,
    models::now_playing::Rating,
    theme::{self, Theme},
};
use gpui_kit::*;
use std::rc::Rc;

struct Player {
    state: Entity<NowPlaying>,
    panel: Entity<Panel>,
    lyrics: Entity<PlayerLyrics>,
    fullscreen_lyrics: Entity<Fullscreen>,
    inline_lyrics: Entity<Inline>,
    lyrics_card: Entity<Card>,
    votes: Entity<Votes>,
    apple: Entity<apple::Apple>,
    expressive: Entity<expressive::Expressive>,
    soundcloud: Entity<soundcloud::SoundCloud>,
    queue: Entity<QueueSheet>,
    info: Entity<InfoSheet>,
    comments: Entity<CommentsSheet>,
    output: Entity<OutputSheet>,
}
impl Global for Player {}

pub(crate) fn install(cx: &mut App) -> Entity<NowPlaying> {
    let state = cx.new(|_| NowPlaying::default());
    loudness::install(&state, cx);
    let stage = video::install(&state, cx);
    let lyrics = cx.new(|cx| PlayerLyrics::new(state.clone(), cx));
    let player = Player {
        panel: cx.new(|cx| Panel::new(state.clone(), &stage, cx)),
        fullscreen_lyrics: cx.new(|cx| Fullscreen::new(state.clone(), lyrics.clone(), cx)),
        inline_lyrics: cx.new(|cx| Inline::new(state.clone(), lyrics.clone(), cx)),
        lyrics_card: cx.new(|cx| Card::new(state.clone(), lyrics.clone(), cx)),
        votes: cx.new(|cx| Votes::new(lyrics.clone(), cx)),
        apple: cx.new(|cx| apple::Apple::new(state.clone(), lyrics.clone(), cx)),
        expressive: cx.new(|cx| expressive::Expressive::new(state.clone(), cx)),
        soundcloud: cx.new(|cx| soundcloud::SoundCloud::new(state.clone(), lyrics.clone(), cx)),
        info: cx.new(|cx| InfoSheet::new(state.clone(), lyrics.clone(), cx)),
        lyrics,
        queue: cx.new(|cx| QueueSheet::new(state.clone(), cx)),
        comments: cx.new(|cx| CommentsSheet::new(state.clone(), cx)),
        output: cx.new(|cx| OutputSheet::new(state.clone(), cx)),
        state: state.clone(),
    };
    cx.set_global(player);
    state
}

pub fn state(cx: &App) -> Entity<NowPlaying> {
    cx.global::<Player>().state.clone()
}

/// The style picked in Settings.
pub fn style(cx: &App) -> Style {
    state(cx).read(cx).session.style
}

/// The one place that knows which file draws which style.
fn content(
    style: Style,
    now: &Entity<NowPlaying>,
    width: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match style {
        Style::Classic => classic::content(now, width, window, cx),
        Style::SoundCloud => cx.global::<Player>().soundcloud.clone().into_any_element(),
        Style::Expressive => cx.global::<Player>().expressive.clone().into_any_element(),
        Style::AppleMusic => cx.global::<Player>().apple.clone().into_any_element(),
    }
}

/// The song's title with what can be done to it, as the style draws them, for the page its lyrics have to themselves.
pub(super) fn track_row(style: Style, now: &Entity<NowPlaying>, cx: &App) -> AnyElement {
    match style {
        Style::Classic => classic::track_row(now, cx).into_any_element(),
        Style::SoundCloud => soundcloud::track_row(now, cx).into_any_element(),
        Style::Expressive => expressive::track_row(now, cx).into_any_element(),
        Style::AppleMusic => apple::track_row(now, cx).into_any_element(),
    }
}

/// The seek bar and the transport of the style, shuffle and repeat among them, for a column as wide as this.
pub(super) fn playback(style: Style, now: &Entity<NowPlaying>, width: f32, cx: &App) -> AnyElement {
    match style {
        Style::Classic => classic::playback(now, width, cx).into_any_element(),
        Style::SoundCloud => soundcloud::playback(now, width, cx).into_any_element(),
        Style::Expressive => expressive::playback(now, width, cx).into_any_element(),
        Style::AppleMusic => apple::playback(now, width, cx).into_any_element(),
    }
}

pub fn is_open(cx: &App) -> bool {
    state(cx).read(cx).open
}

fn set_open(open: bool, cx: &mut App) {
    state(cx).update(cx, |now, cx| {
        if now.open != open {
            now.open = open;
            cx.notify();
        }
    });
}

pub fn open_panel(cx: &mut App) {
    set_open(true, cx);
}

/// The full-screen lyrics are part of it and go with it.
pub fn close_panel(cx: &mut App) {
    set_open(false, cx);
    close_fullscreen_lyrics(cx);
}

pub fn toggle_panel(cx: &mut App) {
    set_open(!is_open(cx), cx);
}

pub fn open_lyrics(cx: &mut App) {
    open_panel(cx);
    let lyrics = cx.global::<Player>().lyrics.clone();
    lyrics.update(cx, |view, cx| view.set_full_window(true, cx));
}

pub(crate) fn close_fullscreen_lyrics(cx: &mut App) -> bool {
    let Some(lyrics) = cx
        .try_global::<Player>()
        .map(|player| player.lyrics.clone())
    else {
        return false;
    };
    if !lyrics.read(cx).full_window {
        return false;
    }
    lyrics.update(cx, |view, cx| view.set_full_window(false, cx));
    true
}

pub(crate) fn lyrics_offset_changed(offset: i32, cx: &mut App) {
    cx.global::<Player>()
        .lyrics
        .clone()
        .update(cx, |lyrics, cx| lyrics.offset_changed(offset, cx));
}

pub(crate) fn lyrics_background_changed(animated: bool, pulses: bool, cx: &mut App) {
    state(cx).update(cx, |now, cx| {
        if (now.animated_background, now.background_pulses) != (animated, pulses) {
            now.animated_background = animated;
            now.background_pulses = pulses;
            cx.notify();
        }
    });
}

/// Something the user has chosen about lyrics has changed.
pub(crate) fn lyrics_settings_changed(cx: &mut App) {
    let lyrics = cx.global::<Player>().lyrics.clone();
    lyrics.update(cx, PlayerLyrics::settings_changed);
}

pub(crate) fn lyrics_state(cx: &App) -> Entity<PlayerLyrics> {
    cx.global::<Player>().lyrics.clone()
}

pub(crate) fn fullscreen_lyrics(cx: &App) -> Entity<Fullscreen> {
    cx.global::<Player>().fullscreen_lyrics.clone()
}

pub(super) fn inline_lyrics(cx: &App) -> Entity<Inline> {
    cx.global::<Player>().inline_lyrics.clone()
}

/// The lyrics as a card under the song, as the Classic style has them.
pub(super) fn lyrics_card(cx: &App) -> Entity<Card> {
    cx.global::<Player>().lyrics_card.clone()
}

/// Whether the lyrics on screen, or their translation, are the community's own and can be voted on.
pub fn can_vote(cx: &App) -> bool {
    let lyrics = lyrics_state(cx);
    lyrics.read(cx).ballots().iter().any(Option::is_some)
}

pub fn show_vote(cx: &mut App) {
    let votes = cx.global::<Player>().votes.clone();
    votes.update(cx, Votes::show);
}

/// Opens the sheet where some of the lyrics are made into a picture.
pub fn share_lyrics(cx: &mut App) {
    let player = cx.global::<Player>();
    let (state, lyrics) = (player.state.clone(), player.lyrics.clone());
    card::share_lyrics(&state, &lyrics, cx);
}

/// How wide the panel is beside the rest of a window this wide, its margin included (App.kt:912–928): the share it
/// had of what the old 80dp rail left, less the spacer it no longer has.
pub fn panel_width(window: f32) -> f32 {
    (((window - 80.) * 0.35).round() - 8.).clamp(0., window.max(0.))
}

/// From the top of the panel to the foot of the window, which the first screen of a style is measured against.
fn room(window: &Window, cx: &App) -> Pixels {
    window.viewport_size().height - px(super::shell::panel_top(window, cx))
}

/// The place of the panel in the window, 8 clear of its sides and its foot.
fn place(window: &Window, cx: &App) -> Size<Pixels> {
    const MARGIN: f32 = 8.;
    let whole = window.viewport_size();
    let width = panel_width(whole.width.into()) - MARGIN;
    let height = room(window, cx) - px(MARGIN);
    size(px(width.max(0.)), height.max(px(0.)))
}

/// Dark whatever the app's own theme is.
pub(crate) fn panel(cx: &App) -> impl IntoElement {
    let whole = div().size_full().style().clone();
    let panel = cx.global::<Player>().panel.clone().cached(whole);
    // Docked beside the page, it leaves the page its own tips.
    theme::scoped(
        Theme::current(cx).force_dark(),
        TipLayer::new("player-tips", false, panel),
    )
}

/// The player's sheets, in no order: whichever opened last is on top.
pub(crate) fn sheets(cx: &App) -> [AnyView; 5] {
    let player = cx.global::<Player>();
    [
        player.queue.clone().into(),
        player.info.clone().into(),
        player.comments.clone().into(),
        player.output.clone().into(),
        player.votes.clone().into(),
    ]
}

/// The queue. From the capsule it stands over the app; from the panel, leaving it for a page closes that too.
pub fn show_queue(from_panel: bool, cx: &mut App) {
    let sheet = cx.global::<Player>().queue.clone();
    sheet.update(cx, |sheet, cx| sheet.show(from_panel, cx));
}

pub fn show_info(cx: &mut App) {
    let sheet = cx.global::<Player>().info.clone();
    sheet.update(cx, InfoSheet::show);
}

/// The comments, with `draft` in the box already when a style offers something to say.
pub fn show_comments(draft: &str, cx: &mut App) {
    let sheet = cx.global::<Player>().comments.clone();
    let draft = SharedString::from(draft.to_owned());
    sheet.update(cx, |sheet, cx| sheet.show(draft, cx));
}

pub fn show_outputs(cx: &mut App) {
    let sheet = cx.global::<Player>().output.clone();
    sheet.update(cx, OutputSheet::show);
}

fn leave_panel() -> Act {
    Rc::new(|_, cx| close_panel(cx))
}

/// The song's own menu, as the player's ⋯ opens it.
pub fn show_menu(window: &mut Window, cx: &mut App) {
    let state = state(cx);
    let now = state.read(cx);
    let Some(track) = now.track() else {
        return;
    };
    let mut menu = SongMenu {
        now_playing: true,
        disliked: now
            .session
            .signed_in
            .then_some(now.rating == Rating::Dislike),
        on_leave: Some(leave_panel()),
        ..SongMenu::default()
    };
    if !track.is_live() {
        menus::lyrics::actions(&mut menu, cx);
    }
    menus::song(&track, menu, window, cx);
}

pub fn show_playlists(window: &mut Window, cx: &mut App) {
    if let Some(track) = state(cx).read(cx).track() {
        menus::add_to_playlist(vec![track], window, cx);
    }
}

pub fn open_artist(cx: &mut App) {
    let now = state(cx);
    let now = now.read(cx);
    let artist = now
        .player
        .artist_id
        .clone()
        .or_else(|| now.info.as_ref()?.author_id.clone());
    if let Some(artist) = artist {
        close_panel(cx);
        nav::open(Route::Artist(artist), cx);
    }
}

/// Reads the colours of the cover for the styles that take theirs from it. What draws a player calls it in its own
/// render, after `Artwork::begin`.
pub fn read_palette(now: &Entity<NowPlaying>, window: &mut Window, cx: &mut App) {
    let Some(url) = now.read(cx).player.artwork_url.clone() else {
        return;
    };
    let read = session::artwork(cx).update(cx, |art, cx| art.original(&url, window, cx));
    if let Some(original) = read
        && now.read(cx).palette != Some(original.palette)
    {
        // Whoever observes the player is not told of what changes while a window is drawn.
        let now = now.clone();
        cx.defer(move |cx| {
            now.update(cx, |now, cx| {
                now.palette = Some(original.palette);
                cx.notify();
            });
        });
    }
}

pub(crate) struct Panel {
    now: Entity<NowPlaying>,
    _changes: [Subscription; 2],
}

impl Panel {
    fn new(now: Entity<NowPlaying>, stage: &Entity<video::Stage>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |_, _, cx| cx.notify()),
                cx.observe(stage, |_, _, cx| cx.notify()),
            ],
            now,
        }
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        read_palette(&self.now, window, cx);
        let width = place(window, cx).width;
        let style = self.now.read(cx).session.style;
        content(style, &self.now, width.into(), window, cx)
    }
}

/// Draws the current view again as the song moves on. Only what shows the time needs it.
pub fn follow_time<T: 'static>(now: &Entity<NowPlaying>, cx: &mut Context<T>) -> Subscription {
    cx.subscribe(now, |_, _, _: &Tick, cx| cx.notify())
}

#[cfg(test)]
mod tests {
    use super::panel_width;

    #[test]
    fn the_panel_is_a_third_of_what_the_old_rail_left() {
        // App.kt: ((maxWidth - 80) * 0.35).roundToInt() - 8, no less than nothing and no more than there is.
        assert_eq!(panel_width(1500.), 489.);
        assert_eq!(panel_width(1000.), 314.);
        assert_eq!(panel_width(1281.), 412.);
        assert_eq!(panel_width(60.), 0.);
        assert_eq!(panel_width(0.), 0.);
    }
}

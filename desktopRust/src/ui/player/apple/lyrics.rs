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

use super::{header_actions, open_artist, picture};
use crate::{
    components::{
        Act,
        apple::{CompactHeader, FloatingButton, HeaderActions, LyricsPage},
    },
    icons::Icon,
    t,
    ui::{
        lyrics::{
            card,
            document::Document,
            state::{PlayerLyrics, Sheet},
            view::{Fullscreen, Touched},
        },
        player::{self, NowPlaying, show_menu},
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{rc::Rc, time::Duration};

/// How long a page takes to give way to another.
pub(in crate::ui::player) const FADE: u64 = 300;
/// How long the page waits for a song's lyrics before it takes the song to have none. Every song begins without them,
/// and leaving at once would throw the reader out at each change.
const ABSENCE: Duration = Duration::from_millis(2_500);
/// Long enough to read a line or two and reach for a control.
const RESTS_AFTER: Duration = Duration::from_secs(8);
/// How far the round buttons stand off the foot of the lyrics.
const FOOT: f32 = 16.;
/// A round button and the gap over it.
const BUTTON: f32 = 38. + 10.;

/// The song in small over the lyrics and over the queue. With a way `back` it keeps only the song's menu: the style
/// that borrows the page has the rest on its card.
pub(in crate::ui::player) fn header(
    now: &Entity<NowPlaying>,
    back: Option<Act>,
    cx: &App,
) -> CompactHeader {
    let state = now.read(cx);
    let actions = if back.is_some() {
        HeaderActions {
            youtube: None,
            like: None,
            more: Rc::new(show_menu),
        }
    } else {
        header_actions(now, cx)
    };
    CompactHeader {
        back,
        picture: picture(state.player.artwork_url.clone(), cx),
        title: state.player.title.clone().into(),
        artists: state.artists().into(),
        explicit: state.player.is_explicit,
        open_artist: Rc::new(|_, cx| open_artist(cx)),
        actions,
    }
}

/// The page of the lyrics (AppleMusicLyricsView.kt): which of what floats over them is there, and when it goes. The
/// SoundCloud style borrows it. Whoever draws it observes it.
pub(in crate::ui::player) struct Reader {
    now: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    page: Entity<Fullscreen>,
    /// Goes elsewhere from a song that turns out to have no lyrics.
    leave: Rc<dyn Fn(&mut App)>,
    open: bool,
    /// Counts down to that while the song has none.
    absence: Option<Task<()>>,
    /// Takes the lyrics away once their page has faded out.
    leaving: Option<Task<()>>,
    /// Whether the dock and the round buttons stand over the lyrics.
    controls: bool,
    resting: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl Reader {
    pub(in crate::ui::player) fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        leave: Rc<dyn Fn(&mut App)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let page = cx.new(|cx| Fullscreen::new(now.clone(), lyrics.clone(), cx).for_tab());
        Self {
            _changes: [
                cx.observe(&lyrics, |this: &mut Self, _, cx| {
                    this.set_controls(this.controls, cx);
                    this.wait_for_lyrics(cx);
                }),
                // Adjusting the timing counts as touching the page.
                cx.subscribe(&page, |this: &mut Self, _, _: &Touched, cx| this.wake(cx)),
            ],
            page,
            now,
            lyrics,
            leave,
            open: false,
            absence: None,
            leaving: None,
            controls: true,
            resting: None,
        }
    }

    pub(in crate::ui::player) fn has_lyrics(&self, cx: &App) -> bool {
        matches!(self.lyrics.read(cx).sheet, Sheet::Showing(_))
    }

    /// Wakes the page or puts it to sleep, once it has faded out if it `fades`.
    pub(in crate::ui::player) fn show(&mut self, open: bool, fades: bool, cx: &mut Context<Self>) {
        self.open = open;
        self.leaving = None;
        if open || !fades {
            self.page.update(cx, |page, cx| page.show_tab(open, cx));
        } else {
            let timer = cx.background_executor().timer(Duration::from_millis(FADE));
            self.leaving = Some(cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |this, cx| {
                    this.page.update(cx, |page, cx| page.show_tab(false, cx));
                });
            }));
        }
        self.wait_for_lyrics(cx);
        self.resting = None;
        if open {
            self.wake(cx);
        }
    }

    fn wait_for_lyrics(&mut self, cx: &mut Context<Self>) {
        if !self.open || self.has_lyrics(cx) {
            self.absence = None;
        } else if self.absence.is_none() {
            let timer = cx.background_executor().timer(ABSENCE);
            self.absence = Some(cx.spawn(async move |this, cx| {
                timer.await;
                if let Ok(leave) = this.update(cx, |this, _| this.leave.clone()) {
                    cx.update(|cx| leave(cx));
                }
            }));
        }
    }

    pub(in crate::ui::player) fn page(
        &self,
        header: CompactHeader,
        dock: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut buttons = Vec::new();
        if self.has_lyrics(cx) {
            if player::can_vote(cx) {
                buttons.push(
                    FloatingButton::new(
                        "apple-vote-lyrics",
                        Icon::ThumbsUpDown,
                        t!(rate_lyrics),
                        |_, cx| player::show_vote(cx),
                    )
                    .into_any_element(),
                );
            }
            let sharing = cx.weak_entity();
            buttons.push(
                FloatingButton::new(
                    "apple-share-lyrics",
                    Icon::Share,
                    t!(share_lyrics),
                    move |_, cx| {
                        let _ = sharing.update(cx, |this, cx| {
                            this.wake(cx);
                            card::share_lyrics(&this.now, &this.lyrics, cx);
                        });
                    },
                )
                .into_any_element(),
            );
            buttons.push(
                FloatingButton::new(
                    "apple-full-lyrics",
                    Icon::OpenInFull,
                    t!(lyrics),
                    |_, cx| player::open_lyrics(cx),
                )
                .into_any_element(),
            );
        }
        let (tapped, scrolled) = (cx.weak_entity(), cx.weak_entity());
        let page = LyricsPage {
            header: header.into_any_element(),
            lyrics: self.page.clone().into_any_element(),
            buttons,
            lift: FOOT,
            dock,
            controls: self.controls,
            tap: Rc::new(move |_, cx| {
                let _ = tapped.update(cx, Self::tap);
            }),
            scrolled: Rc::new(move |_, cx| {
                let _ = scrolled.update(cx, Self::wake);
            }),
        };
        div()
            .id("apple-lyrics-page")
            .test_support()
            .size_full()
            .child(page)
    }

    /// Shows the controls, and lets them go again once nobody has touched the page for a while.
    fn wake(&mut self, cx: &mut Context<Self>) {
        self.set_controls(true, cx);
        let timer = cx.background_executor().timer(RESTS_AFTER);
        self.resting = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |this, cx| this.set_controls(false, cx));
        }));
    }

    /// The timing control of the lyrics comes and goes with the buttons of this page, on top of their column.
    fn set_controls(&mut self, shown: bool, cx: &mut Context<Self>) {
        let buttons = 2 + usize::from(player::can_vote(cx));
        self.page.update(cx, |page, cx| {
            page.show_controls(shown, buttons as f32 * BUTTON, cx);
        });
        if self.controls != shown {
            self.controls = shown;
            cx.notify();
        }
    }

    fn tap(&mut self, cx: &mut Context<Self>) {
        if self.controls {
            self.set_controls(false, cx);
            self.resting = None;
        } else {
            self.wake(cx);
        }
    }
}

/// The line of the song at a moment of it. The dots between two lines are not one: the line before them holds.
pub(super) fn sung_line(document: &Document, heard: i64) -> Option<usize> {
    if heard <= 0 {
        return None;
    }
    let active = document.index.active(heard, 0)?;
    (0..=active)
        .rev()
        .find(|&line| document.lines[line].original.is_some())
}

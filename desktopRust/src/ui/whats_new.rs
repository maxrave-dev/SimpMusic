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
//! What a release brought, page by page, over Home (WhatsNewDialog.kt): once after the update, and always before any
//! banner. There is one of it in the window, since there can be several Homes (`Stack::select`), and each asks anew
//! whenever it comes back to the front.

use super::{
    nav::{self, Route},
    player, session,
    tips::{self, Hold},
    usage,
};
use crate::{
    api,
    artwork::Artwork,
    components::{
        dialog::Dialog,
        launch::{WhatsNewCard, turned},
        open_layers,
    },
    models::launch::{NewsPage, Offer},
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

/// How long nothing may have stood in its way before it comes, and how often that is looked at.
const CLEAR: Duration = Duration::from_millis(400);
const LOOK: Duration = Duration::from_millis(50);
/// Home's tips give it this long to come up. Without network it can take until there is some.
const TIPS_WAIT: Duration = Duration::from_secs(10);

pub(crate) struct WhatsNew {
    window: AnyWindowHandle,
    artwork: Entity<Artwork>,
    offer: Option<Rc<Offer>>,
    /// Gone through. Nothing brings it back.
    is_done: bool,
    page: usize,
    /// Its first picture is here.
    is_ready: bool,
    /// For how long nothing has stood in its way.
    clear: Duration,
    /// How many times in a row a picture could not be had.
    failures: u32,
    focus: FocusHandle,
    looking: Task<()>,
    retrying: Option<Task<()>>,
    _tips: Task<()>,
    _navigation: Option<Subscription>,
}

struct Installed(Entity<WhatsNew>);
impl Global for Installed {}

/// After `nav::install`: without a navigator it would never hear of another page.
pub(super) fn install(window: &Window, cx: &mut App) -> Entity<WhatsNew> {
    let window = window.window_handle();
    let card = cx.new(|cx| WhatsNew {
        window,
        artwork: session::artwork(cx),
        offer: None,
        is_done: false,
        page: 0,
        is_ready: false,
        clear: Duration::ZERO,
        failures: 0,
        focus: cx.focus_handle(),
        looking: Task::ready(()),
        retrying: None,
        _tips: Task::ready(()),
        _navigation: nav::on_change(cx, WhatsNew::moved),
    });
    cx.set_global(Installed(card.clone()));
    card
}

pub(super) fn card(cx: &App) -> Entity<WhatsNew> {
    cx.global::<Installed>().0.clone()
}

/// How long to wait after so many failures in a row, as `pictureRetry` in WhatsNewDialog.kt.
fn pause(failures: u32) -> Duration {
    Duration::from_secs((5_u64 << failures.min(4)).min(60))
}

impl WhatsNew {
    /// It has not been seen: this start of the app is its own, whether it can come up in it or not.
    pub(super) fn owe(&mut self, cx: &mut Context<Self>) {
        tips::hold(Hold::WhatsNew, true, cx);
        self._tips = cx.spawn(async move |card, cx| {
            cx.background_executor().timer(TIPS_WAIT).await;
            let _ = card.update(cx, |card, cx| {
                if !card.is_on_screen() {
                    tips::hold(Hold::WhatsNew, false, cx);
                }
            });
        });
    }

    pub(super) fn offer(&mut self, offer: Offer, cx: &mut Context<Self>) {
        if self.is_done || self.offer.is_some() || offer.pages.is_empty() {
            return;
        }
        self.offer = Some(Rc::new(offer));
        // Drawing it is what asks for its pictures.
        cx.notify();
    }

    fn is_on_screen(&self) -> bool {
        self.offer.is_some() && self.clear >= CLEAR
    }

    fn moved(&mut self, cx: &mut Context<Self>) {
        if nav::current(cx) != Route::Home {
            self.clear = Duration::ZERO;
            cx.notify();
        } else if self.is_ready && !self.is_on_screen() {
            self.look_out(cx);
        }
    }

    /// Waits on Home until nothing stands in its way.
    fn look_out(&mut self, cx: &mut Context<Self>) {
        let window = self.window;
        self.looking = cx.spawn(async move |card, cx| {
            loop {
                let goes_on = window.update(cx, |_, window, cx| {
                    card.update(cx, |card, cx| card.look(window, cx))
                });
                if !matches!(goes_on, Ok(Ok(true))) {
                    return;
                }
                cx.background_executor().timer(LOOK).await;
            }
        });
    }

    /// Whether it still has to be waited for.
    fn look(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(offer) = self.offer.clone() else {
            return false;
        };
        if nav::current(cx) != Route::Home {
            self.clear = Duration::ZERO;
            return false;
        }
        // A tip is a layer too, and in nobody's way.
        let is_blocked = open_layers(window, cx) > usize::from(tips::is_showing(cx))
            || player::fullscreen_lyrics(cx).read(cx).stands()
            || cx.has_active_drag();
        self.clear = if is_blocked {
            Duration::ZERO
        } else {
            self.clear + LOOK
        };
        if !self.is_on_screen() {
            return true;
        }
        tips::hold(Hold::WhatsNew, true, cx);
        usage::promo(&offer.id, "shown", cx);
        cx.notify();
        false
    }

    /// Asks for the first picture, the one in front and the one after it. Only while drawing: `Artwork` keeps what the
    /// view that is drawn has asked for, and forgets the rest.
    fn fetch(&mut self, offer: &Offer, window: &mut Window, cx: &mut Context<Self>) {
        let pages = offer.pages.len();
        let wanted = [Some(0), Some(self.page), turned(self.page, pages, true)];
        let (mut has_failed, mut is_coming) = (false, false);
        for page in wanted.into_iter().flatten() {
            let url = &offer.pages[page].picture;
            let (is_here, is_settled) = self.artwork.update(cx, |art, cx| {
                (
                    art.original(url, window, cx).is_some(),
                    art.settled(url, 0, 0),
                )
            });
            if is_here && page == 0 && !self.is_ready {
                self.is_ready = true;
                self.look_out(cx);
            } else if !is_here && is_settled {
                has_failed = true;
            } else if !is_here {
                is_coming = true;
            }
        }
        if !has_failed {
            // One that is asked for again has not come yet.
            if !is_coming {
                self.failures = 0;
            }
        } else if self.retrying.is_none() {
            let wait = pause(self.failures);
            self.failures += 1;
            self.retrying = Some(cx.spawn(async move |card, cx| {
                cx.background_executor().timer(wait).await;
                let _ = card.update(cx, |card, cx| {
                    card.retrying = None;
                    let Some(offer) = card.offer.clone() else {
                        return;
                    };
                    // Any of them may have failed meanwhile, and one that has not is left alone.
                    card.artwork.update(cx, |art, cx| {
                        for page in &offer.pages {
                            art.retry(&page.picture, cx);
                        }
                    });
                    cx.notify();
                });
            }));
        }
    }

    fn turn(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        // The button that was pressed may be gone on that page, and the keyboard with it.
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn finish(&mut self, changelog: bool, cx: &mut Context<Self>) {
        let Some(offer) = self.offer.take() else {
            return;
        };
        self.is_done = true;
        self.retrying = None;
        tips::hold(Hold::WhatsNew, false, cx);
        usage::promo(&offer.id, if changelog { "opened" } else { "closed" }, cx);
        if changelog && let Some(link) = &offer.changelog {
            cx.open_url(link);
        }
        cx.notify();
        let Some(client) = session::client(cx) else {
            return;
        };
        let told = api::home::whats_new_seen(&client);
        cx.spawn(async move |_, cx| {
            if let Err(error) = told.await {
                cx.update(|cx| session::fail(error, cx));
            }
        })
        .detach();
    }
}

impl Render for WhatsNew {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        let offer = self.offer.clone();
        if let Some(offer) = &offer {
            self.fetch(offer, window, cx);
        }
        let shown = offer.filter(|_| self.is_on_screen() && nav::current(cx) == Route::Home);
        let dialog = Dialog::new("whats-new").open(shown.is_some());
        let Some(offer) = shown else {
            return dialog;
        };
        let (page, pages) = (self.page, offer.pages.len());
        let (artwork, focus) = (self.artwork.clone(), self.focus.clone());
        let card = cx.weak_entity();
        let keys = card.clone();
        dialog
            .on_key(move |event, window, cx| {
                // The halves are where they are in every language, and so are the keys.
                let onward = match event.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                if let Some(to) = turned(page, pages, onward) {
                    let _ = keys.update(cx, |card, cx| card.turn(to, window, cx));
                }
            })
            .child(move || {
                let (turning, done) = (card.clone(), card.clone());
                let NewsPage { picture, title } = &offer.pages[page];
                WhatsNewCard {
                    artwork: artwork.clone(),
                    picture: picture.clone().into(),
                    title: title.clone().into(),
                    page,
                    pages,
                    has_changelog: offer.changelog.is_some(),
                    focus: focus.clone(),
                    turn: Rc::new(move |to, window, cx| {
                        let _ = turning.update(cx, |card, cx| card.turn(to, window, cx));
                    }),
                    done: Rc::new(move |changelog, _, cx| {
                        let _ = done.update(cx, |card, cx| card.finish(changelog, cx));
                    }),
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::pause;

    #[test]
    fn a_picture_that_fails_is_asked_for_less_and_less_often() {
        let waits = [0, 1, 2, 3, 4, 40].map(|failures| pause(failures).as_secs());
        assert_eq!(waits, [5, 10, 20, 40, 60, 60]);
    }
}

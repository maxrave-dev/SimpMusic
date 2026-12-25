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

//! A year of listening told as a reel of cards that run by themselves (WrappedScreen.kt).

mod timer;
mod year;

pub use year::{Reel, year};

use super::super::{nav, session, share, usage};
use crate::{
    artwork::Artwork,
    components::{
        Anchor,
        pages::Pages,
        share::SharedPicture,
        states::{LoadingIndicator, request_message},
        stats::PageMessage,
        wrapped::{self, Covers, ReelFooter, ReelHeader, ReelScrim, TooEarly, WrappedPoster},
    },
    i18n::figures::today,
    models::wrapped::{WrappedCard, WrappedYear},
    theme,
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};
use timer::Timer;

/// Held longer than this, a press only stops the reel.
const LONG_PRESS: Duration = Duration::from_millis(500);

enum State {
    Loading,
    Failed(SharedString),
    TooEarly(i64),
    Ready(Rc<WrappedYear>),
}

pub struct Wrapped {
    state: State,
    cards: Vec<WrappedCard>,
    pages: Pages,
    covers: Vec<Covers>,
    timer: Entity<Timer>,
    measure: Anchor,
    /// Since when the reel is held.
    pressed: Option<Instant>,
    sending: Option<Task<()>>,
    /// The card last counted.
    counted: Option<usize>,
    settling: Option<Task<()>>,
    /// The same for every card of one visit, so that a second save replaces the first.
    file: String,
    _load: Option<Task<()>>,
    _over: Subscription,
}

impl Wrapped {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let year = today().year();
        let now = cx.background_executor().now();
        let timer = cx.new(|_| Timer::default());
        let over = cx.subscribe(&timer, |this, _, _: &timer::Over, cx| {
            let next = this.pages.current(cx.background_executor().now()) + 1;
            this.go(next, cx);
        });
        let load = session::client(cx).map(|client| {
            let reel = year::year(client, year);
            cx.spawn(async move |this, cx| {
                let reel = reel.await;
                let _ = this.update(cx, |this: &mut Self, cx| this.loaded(reel, cx));
            })
        });
        Self {
            state: State::Loading,
            cards: Vec::new(),
            pages: Pages::new(0, 1, now),
            covers: Vec::new(),
            timer,
            measure: Anchor::default(),
            pressed: None,
            sending: None,
            counted: None,
            settling: None,
            file: share::file_name(&format!("SimpMusic_Wrapped_{year}")),
            _load: load,
            _over: over,
        }
    }

    fn loaded(&mut self, reel: anyhow::Result<Reel>, cx: &mut Context<Self>) {
        self.state = match reel {
            Ok(Reel::Ready(year)) => {
                self.cards = year.cards();
                let now = cx.background_executor().now();
                self.pages = Pages::new(0, self.cards.len(), now);
                self.covers.resize_with(self.cards.len(), Covers::default);
                State::Ready(Rc::new(*year))
            }
            Ok(Reel::NotEnough { active_days }) => State::TooEarly(active_days),
            Err(error) => State::Failed(request_message(error).into()),
        };
        cx.notify();
    }

    /// Past the last card the reel is over.
    fn go(&mut self, page: usize, cx: &mut Context<Self>) {
        if page >= self.cards.len() {
            return nav::back(cx);
        }
        let now = cx.background_executor().now();
        self.pages.go(page, now, cx.reduce_motion());
        cx.notify();
    }

    fn press(&mut self, cx: &mut Context<Self>) {
        self.pressed = Some(cx.background_executor().now());
        cx.notify();
    }
    /// Lifted over the reel: a short press goes on, or back on the left half.
    fn lift(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(since) = self.pressed.take() else {
            return;
        };
        cx.notify();
        let held = cx
            .background_executor()
            .now()
            .saturating_duration_since(since);
        let Some((at, bounds)) = at.zip(self.measure.bounds()) else {
            return;
        };
        if held >= LONG_PRESS {
            return;
        }
        // From where the reel is going: a second tap goes past the first one's card.
        let page = self.pages.page();
        if at.x > bounds.center().x {
            self.go(page + 1, cx);
        } else if page > 0 {
            self.go(page - 1, cx);
        }
    }

    fn swipe(&mut self, event: &ScrollEvent, width: f32, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if !self.pages.swipe(event, width, now, cx.reduce_motion()) {
            return;
        }
        cx.notify();
        let rest = cx.background_executor().timer(Pages::REST);
        self.settling = Some(cx.spawn(async move |this, cx| {
            rest.await;
            let _ = this.update(cx, |this, cx| {
                let now = cx.background_executor().now();
                this.pages.settle(now, cx.reduce_motion());
                cx.notify();
            });
        }));
    }

    /// The reel stands still while a picture is on its way out, or the next card would run off with the buttons.
    fn send(
        &mut self,
        picture: &SharedPicture,
        and_show: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.sending.is_some() {
            return;
        }
        usage::feature(
            if and_show {
                "wrapped_share"
            } else {
                "wrapped_save"
            },
            cx,
        );
        let done = share::send(picture, &self.file, and_show, window, cx);
        self.sending = Some(cx.spawn(async move |this, cx| {
            done.await;
            let _ = this.update(cx, |this, cx| {
                this.sending = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn sender(
        &self,
        picture: &SharedPicture,
        and_show: bool,
        cx: &mut Context<Self>,
    ) -> impl Fn(&mut Window, &mut App) + use<> {
        let (reel, picture) = (cx.weak_entity(), picture.clone());
        move |window, cx| {
            let _ = reel.update(cx, |reel, cx| reel.send(&picture, and_show, window, cx));
        }
    }

    fn reel(
        &mut self,
        year: &Rc<WrappedYear>,
        (width, height): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let now = cx.background_executor().now();
        let art = session::artwork(cx);
        let at = self.pages.at(now);
        let current = self.pages.current(now);
        let room = height - ReelHeader::HEIGHT;
        if self.pages.gliding(now) && !cx.is_test() {
            window.request_animation_frame();
        }
        let still = self.pressed.is_some() || self.sending.is_some() || self.pages.moving(now);
        if self.counted.replace(current) != Some(current) {
            usage::event("wrapped_card", &[("card", self.cards[current].name())], cx);
        }
        let is_last = self.cards[current] == WrappedCard::Share;
        self.timer.update(cx, |timer, cx| {
            timer.show(current, self.cards.len(), is_last, still, cx);
        });

        let mut shared = None;
        let mut cards = div()
            .absolute()
            .top(px(ReelHeader::HEIGHT))
            .left_0()
            .w_full()
            .h(px(room))
            .overflow_hidden();
        // The cards lie left to right in every language, as the bars over them do.
        for page in at.floor().max(0.) as usize..=at.ceil() as usize {
            let Some(card) = self.cards.get(page).copied() else {
                continue;
            };
            let covers = &mut self.covers[page];
            let slot = div()
                .absolute()
                .top_0()
                .left(px((page as f32 - at) * width))
                .w(px(width))
                .h(px(room));
            cards = cards.child(if card == WrappedCard::Share {
                let poster = WrappedPoster::draw(year, &art, covers, (width, room), window, cx);
                let save = self.sender(&poster.picture, false, cx);
                let send = self.sender(&poster.picture, true, cx);
                slot.child(poster.view(save, send, cx))
            } else {
                let size = (width, (room - ReelFooter::HEIGHT).max(1.));
                let picture = wrapped::picture(card, year, &art, covers, size, window, cx);
                let slot = slot.child(picture.view());
                if page == current {
                    shared = Some(picture);
                }
                slot
            });
            if self.covers[page].moving() && !cx.is_test() {
                window.request_animation_frame();
            }
        }

        let footer = shared.map(|picture| {
            let send = self.sender(&picture, true, cx);
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .w_full()
                .child(ReelFooter::new(current == 0, send))
        });
        div()
            .size_full()
            .relative()
            .child(self.touch(width, cx))
            .child(cards)
            .child(div().absolute().top_0().left_0().w_full().child(ReelScrim))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .child(ReelHeader::new(year.year, width, |_, cx| nav::back(cx))),
            )
            .child(
                div()
                    .absolute()
                    .top(px(ReelHeader::SEGMENTS))
                    .left_0()
                    .w_full()
                    .child(self.timer.clone()),
            )
            .children(footer)
    }

    /// Lies under the cards, whose own buttons keep a press from reaching it.
    fn touch(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("reel-touch")
            .test_support()
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.press(cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, _, cx| {
                    this.lift(Some(event.position), cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.lift(None, cx)),
            )
            .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                this.swipe(event, width, cx);
            }))
    }
}

impl Render for Wrapped {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        let cover = match &self.state {
            State::Ready(year) => year.top_artwork().map(str::to_owned),
            _ => None,
        };
        let color = cover.and_then(|url| art.update(cx, |art, cx| art.dominant(&url, window, cx)));
        let stage = wrapped::stage(color, window, cx);
        let bounds = self.measure.bounds();
        let center = || div().size_full().flex().items_center().justify_center();
        let content = theme::within(stage.clone(), || match (&self.state, bounds) {
            (State::Loading, _) | (State::Ready(_), None) => {
                center().child(LoadingIndicator::new("wrapped-loading"))
            }
            (State::Failed(message), _) => center().child(PageMessage(message.clone())),
            (State::TooEarly(days), _) => div()
                .size_full()
                .child(TooEarly::new(*days, |_, cx| nav::back(cx))),
            (State::Ready(year), Some(bounds)) => {
                let year = year.clone();
                let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                self.reel(&year, size, window, cx)
            }
        });
        let ground = theme::within(stage.clone(), || wrapped::floor(cx));
        div()
            .size_full()
            .child(theme::scoped(
                stage,
                ground.child(self.measure.measure()).child(content),
            ))
            .id("wrapped-page")
            .test_support()
    }
}

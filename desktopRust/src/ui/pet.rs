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
//! The agent as a pet, anywhere in the window (AgentPet.kt).

use super::{
    agent::{self, Agent},
    nav,
    player::{self, NowPlaying, loudness},
    session,
};
use crate::{
    api,
    components::pet::{Act, Pet, Speech, held, steady_beat},
    models::agent::{Chat, Mood},
    t,
    theme::{
        Theme,
        metrics::{MINI_PLAYER_HEIGHT, MINI_PLAYER_MARGIN},
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::time::{Duration, Instant};

/// Between it and the edges of the window.
const INSET: f32 = 8.;
/// How far from the right it stands before anybody has moved it.
const MARGIN: f32 = 18.;
/// Let go this close to the ground it stands on it.
const LANDS: f32 = 28.;
/// Moved less than this, it was pressed.
const SLOP: f32 = 4.;
/// How much of its width is air on either side of its headphones.
const AIR: f32 = 7.;

/// How far from the left and from the top it is, 0 to 1. Without the second it stands on the ground.
type Place = (f32, Option<f32>);

fn parsed(place: &str) -> Option<Place> {
    let side = |side: &str| {
        let side = side.parse::<f32>().ok()?;
        (0. ..=1.).contains(&side).then_some(side)
    };
    match place.split_once(',') {
        Some((x, y)) => Some((side(x)?, Some(side(y)?))),
        None => Some((side(place)?, None)),
    }
}

/// Where it can go: its upper left corner, from the upper left one of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Room {
    pub width: f32,
    pub height: f32,
    /// The bar of the window is above this.
    pub top: f32,
    /// Where the page ends on the right, and Now Playing may begin.
    pub page: f32,
    /// From where to where the capsule of the player is, which it can stand on.
    pub capsule: Option<(f32, f32)>,
}

impl Room {
    fn right(self) -> f32 {
        (self.width - INSET - Pet::WIDTH).max(INSET)
    }
    fn floor(self) -> f32 {
        (self.height - INSET - Pet::HEIGHT).max(self.top)
    }
    fn keep(self, (x, y): (f32, f32)) -> (f32, f32) {
        (
            x.clamp(INSET, self.right()),
            y.clamp(self.top, self.floor()),
        )
    }

    /// What it stands on at `x`: the player, or the edge of the page beside that.
    fn ground(self, x: f32) -> f32 {
        let is_over = |(from, to): (f32, f32)| x + Pet::WIDTH - AIR > from && x + AIR < to;
        if !self.capsule.is_some_and(is_over) {
            return self.floor();
        }
        let up = MINI_PLAYER_MARGIN + MINI_PLAYER_HEIGHT + Pet::HEIGHT;
        (self.height - up).max(self.top)
    }

    fn at(self, place: Option<Place>) -> (f32, f32) {
        let across = self.right() - INSET;
        let first = self.page - INSET - Pet::WIDTH - MARGIN;
        let x = place.map_or(first, |(x, _)| INSET + x * across);
        let x = x.clamp(INSET, self.right());
        let y = place.and_then(|(_, y)| y);
        let down = self.floor() - self.top;
        (x, y.map_or(self.ground(x), |y| self.top + y * down))
    }

    fn place(self, at: (f32, f32)) -> Place {
        let (x, y) = self.keep(at);
        let (across, down) = (self.right() - INSET, self.floor() - self.top);
        let stands = (y - self.ground(x)).abs() <= LANDS || down <= 0.;
        (
            if across > 0. {
                (x - INSET) / across
            } else {
                1.
            },
            (!stands).then(|| (y - self.top) / down),
        )
    }
}

#[derive(Clone, Copy)]
struct Held {
    /// From the pointer to its corner.
    grab: Point<Pixels>,
    from: Point<Pixels>,
    at: (f32, f32),
    moved: bool,
}

pub(super) struct PetView {
    /// The switch in Settings.
    is_on: bool,
    now: Entity<NowPlaying>,
    agent: Entity<Agent>,
    room: Room,
    /// Whether what it is over is on screen: nothing of it moves otherwise.
    shown: bool,
    place: Option<Place>,
    held: Option<Held>,
    /// The button that comes up now has let it go, and does not press it.
    dropped: bool,
    /// What it goes by, which is not always how the agent is, see `Act::mood`.
    mood: Mood,
    act: Act,
    /// Since when it does that, and since when nothing plays.
    since: Instant,
    quiet: Option<Instant>,
    /// Since when there is an answer.
    news: Option<(Mood, Instant)>,
    /// How far into that it was drawn last. Something else that moves does not have it move faster.
    at: f32,
    beat: f32,
    /// Has it drawn once it looks different.
    next: Option<Task<()>>,
    _changes: [Subscription; 3],
}

impl PetView {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let now = player::state(cx);
        let agent = agent::state(cx);
        Self {
            _changes: [
                cx.observe_in(&now, window, |pet, _, window, cx| pet.told(window, cx)),
                cx.observe_in(&agent, window, |pet, _, window, cx| pet.told(window, cx)),
                cx.observe_window_visibility(window, |pet, _, window, cx| pet.live(window, cx)),
            ],
            is_on: false,
            now,
            agent,
            room: Room::default(),
            shown: false,
            place: None,
            held: None,
            dropped: false,
            act: Act::Idle,
            since: cx.background_executor().now(),
            quiet: None,
            mood: Mood::Idle,
            news: None,
            at: 0.,
            beat: 0.,
            next: None,
        }
    }

    /// What the settings say. Where it stands is read once: from then on it is where the user has it.
    pub(super) fn chosen(&mut self, is_on: bool, place: &str, cx: &mut Context<Self>) {
        if self.place.is_none() {
            self.place = parsed(place);
        }
        if self.is_on != is_on {
            self.is_on = is_on;
            cx.notify();
        }
    }

    /// Whether it is there: with the agent, when the user wants it.
    pub(super) fn is_there(&self, cx: &App) -> bool {
        self.is_on && self.agent.read(cx).chat.is_on
    }

    pub(super) fn is_held(&self) -> bool {
        self.held.is_some_and(|held| held.moved)
    }

    /// Told as the window is drawn: what it can stand on, and whether that shows.
    pub(super) fn stands_in(
        &mut self,
        room: Room,
        shown: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.room = room;
        let shown = shown && self.is_there(cx);
        if self.shown != shown {
            self.shown = shown;
            self.live(window, cx);
        }
    }

    /// What it is to do, and after how many seconds that is over by itself.
    fn due(&mut self, now: Instant, cx: &App) -> (Act, f32) {
        let playing = self.now.read(cx).player.is_playing;
        self.quiet = (!playing).then(|| self.quiet.unwrap_or(now));
        let quiet = self.quiet.map_or(0., |since| (now - since).as_secs_f32());
        let chat = &self.agent.read(cx).chat;
        self.news = Act::news(chat.mood).map(|_| match self.news {
            Some((mood, since)) if mood == chat.mood => (mood, since),
            _ => (chat.mood, now),
        });
        let since = self.news.map_or(0., |(_, at)| (now - at).as_secs_f32());
        self.mood = Act::mood(chat.mood, chat.run.is_some(), since);
        let act = Act::new(self.mood, playing, quiet);
        let over = match (act, Act::news(chat.mood)) {
            (Act::Done | Act::Failed, Some(lasts)) => lasts - since,
            (Act::Idle, _) => Act::FALLS_ASLEEP - quiet,
            _ => f32::INFINITY,
        };
        (act, over)
    }

    /// Something of the player or the agent is new. Only another thing to do is a reason to move before its time.
    fn told(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if self.due(now, cx).0 == self.act && self.next.is_some() {
            cx.notify();
        } else {
            self.live(window, cx);
        }
    }

    /// Looks at what it is to do, and again when that looks different.
    fn live(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.next = None;
        let now = cx.background_executor().now();
        let (act, over) = self.due(now, cx);
        if !self.shown || !window.is_visible() {
            return;
        }
        if act != self.act {
            (self.act, self.since) = (act, now);
        }
        let still = cx.reduce_motion();
        let at = if still {
            0.
        } else {
            (now - self.since).as_secs_f32()
        };
        self.at = at;
        self.beat = if act.is_dance() && !still {
            let heard = loudness::sound(cx).bass();
            heard.unwrap_or_else(|| steady_beat(at))
        } else {
            0.
        };
        let rest = if still {
            over
        } else {
            self.pet(cx).rest().min(over)
        };
        if rest.is_finite() {
            // A little late rather than a little early, which would be nothing to draw yet.
            let wait = Duration::from_secs_f32(rest.max(0.) + 0.002);
            let timer = cx.background_executor().timer(wait);
            self.next = Some(cx.spawn_in(window, async move |pet, cx| {
                timer.await;
                let _ = pet.update_in(cx, |pet, window, cx| pet.live(window, cx));
            }));
        }
        cx.notify();
    }

    fn pet(&self, cx: &App) -> Pet {
        let scheme = Theme::current(cx).scheme;
        Pet {
            act: self.act,
            at: self.at,
            beat: self.beat,
            ink: scheme.inverse_surface,
            headphones: scheme.primary,
            edge: scheme.inverse_on_surface.opacity(0.3),
        }
    }

    fn drag(&mut self, to: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(held) = &mut self.held else { return };
        let Some(to) = to else {
            self.held = None;
            cx.notify();
            return;
        };
        if held.moved || (to - held.from).magnitude() > f64::from(SLOP) {
            held.moved = true;
            let at = to + held.grab;
            held.at = self.room.keep((at.x.into(), at.y.into()));
            cx.notify();
        }
    }

    fn let_go(&mut self, cx: &mut Context<Self>) {
        let Some(held) = self.held.take() else { return };
        cx.notify();
        // Else it was pressed, which it hears of by itself.
        self.dropped = held.moved;
        if !held.moved {
            return;
        }
        let place = self.room.place(held.at);
        self.place = Some(place);
        if let Some(client) = session::client(cx) {
            let kept = match place {
                (x, Some(y)) => format!("{x},{y}"),
                (x, None) => x.to_string(),
            };
            api::settings::keep_pet(&client, &kept);
        }
    }
}

fn says(mood: Mood, chat: &Chat) -> Option<String> {
    match mood {
        Mood::Working => chat.doing(),
        Mood::Waiting => Some(t!(agent_pet_waiting).into()),
        Mood::Run => {
            let until = chat.run.as_ref()?.until?;
            Some(t!(agent_run_until, agent::clock(until)))
        }
        _ => None,
    }
}

impl Render for PetView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The video and Wrapped have the whole window.
        if !self.is_there(cx) || nav::is_fullscreen(cx) {
            return div().into_any_element();
        }
        let place = self.held.filter(|held| held.moved).map(|held| held.at);
        let (x, y) = place.unwrap_or_else(|| self.room.at(self.place));
        let pet = self.pet(cx);
        let speech = says(self.mood, &self.agent.read(cx).chat).map(|says| {
            let speech = Speech {
                says: says.into(),
                ground: pet.ink,
                ink: Theme::current(cx).scheme.inverse_on_surface,
            };
            // On the side there is more room on, close to its head.
            let is_left = x + Pet::WIDTH / 2. > self.room.width / 2.;
            div()
                .absolute()
                .top(px(y - 6.))
                .max_w(px(self.room.width * 0.6))
                .map(|beside| match is_left {
                    true => beside.right(px(self.room.width - x - 6.)),
                    false => beside.left(px(x + Pet::WIDTH - 6.)),
                })
                .child(speech)
        });
        let (moved, up) = (cx.weak_entity(), cx.weak_entity());
        let figure = div()
            .id("pet")
            .test_support()
            .role(gpui_kit::Role::Button)
            .aria_label(t!(agent))
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(Pet::WIDTH))
            .h(px(Pet::HEIGHT))
            // What is under it gets none of its presses.
            .occlude()
            .cursor(match self.is_held() {
                true => CursorStyle::ClosedHand,
                false => CursorStyle::PointingHand,
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pet, event: &MouseDownEvent, _, cx| {
                    pet.held = Some(Held {
                        grab: point(px(x), px(y)) - event.position,
                        from: event.position,
                        at: (x, y),
                        moved: false,
                    });
                    cx.notify();
                }),
            )
            .on_click(cx.listener(|pet, _, _, cx| {
                if !std::mem::take(&mut pet.dropped) {
                    cx.defer(|cx| agent::show(false, cx));
                }
            }))
            .child(pet);
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(figure)
            .children(speech)
            .children(self.held.map(|_| {
                held(
                    move |to, _, cx| {
                        let _ = moved.update(cx, |pet, cx| pet.drag(to, cx));
                    },
                    move |_, cx| {
                        let _ = up.update(cx, |pet, cx| pet.let_go(cx));
                    },
                )
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Pet, Room, parsed};

    #[::core::prelude::v1::test]
    fn it_stands_on_the_player_and_beside_it_on_the_edge_of_the_page() {
        let room = Room {
            width: 1200.,
            height: 800.,
            top: 40.,
            page: 1200.,
            capsule: Some((190., 1010.)),
        };
        let floor = 800. - 8. - Pet::HEIGHT;
        let player = 800. - 80. - Pet::HEIGHT;
        assert_eq!(room.at(None), (1200. - 8. - Pet::WIDTH - 18., floor));
        // Let go close to what is under it, it stands there, and else it stays where it is.
        assert_eq!(room.place((600., player - 20.)).1, None);
        assert_eq!(
            room.at(Some(room.place((600., player - 20.)))),
            (600., player)
        );
        let high = room.place((-50., 200.));
        assert_eq!(room.at(Some(high)), (8., 200.));
        // The player goes, and it comes down.
        let quiet = Room {
            capsule: None,
            ..room
        };
        assert_eq!(quiet.at(Some(room.place((600., player)))), (600., floor));
        // In a narrow window the player reaches under it.
        let narrow = Room {
            width: 700.,
            page: 700.,
            capsule: Some((0., 700.)),
            ..room
        };
        assert_eq!(narrow.at(None).1, player);
        // Beside Now Playing it begins on the page, and goes over there when it is put there.
        let beside = Room {
            page: 780.,
            capsule: Some((0., 780.)),
            ..room
        };
        assert_eq!(beside.at(None).0, 780. - 8. - Pet::WIDTH - 18.);
        assert_eq!(beside.at(Some(beside.place((1000., 300.)))), (1000., 300.));
        assert_eq!(beside.at(Some(beside.place((1000., 730.)))), (1000., floor));
        // One smaller than the pet has no place to tell apart.
        let least = Room::default();
        assert_eq!(least.place((5., 5.)), (1., None));
    }

    #[::core::prelude::v1::test]
    fn a_place_is_one_share_or_two() {
        assert_eq!(parsed("0.5"), Some((0.5, None)));
        assert_eq!(parsed("0,0.25"), Some((0., Some(0.25))));
        for broken in ["", "1.5", "0.5,", "NaN", "0.1,0.2,0.3"] {
            assert_eq!(parsed(broken), None, "{broken}");
        }
    }
}

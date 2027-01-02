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
//! What a start of the app puts over Home: the log-in alert, one of four requests, and then a banner
//! (HomeScreen.kt:480–780).

use super::{
    links,
    promo::{self, Banner},
};
use crate::{
    api::{self, Client},
    artwork::Artwork,
    components::{
        dialog::{AlertDialog, Dialog, DialogAction},
        launch::{
            Act, LyricsConsent, PromoBanner, RepositoryText, ReviewText, TickRow, small_print,
        },
        open_layers,
    },
    i18n,
    models::launch::Launch as Facts,
    t,
    theme::typography::Role,
    ui::{
        nav::{self, Route},
        session::{self, Session},
        tips::{self, Hold},
        usage, whats_new,
    },
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

const REPOSITORY: &str = "https://github.com/maxrave-dev/SimpMusic";
const FOOTGUNS: &str = "https://github.com/maxrave-dev/kotlin-footguns";
const FOOTGUNS_PICTURE: &str = "https://opengraph.githubassets.com/1/maxrave-dev/kotlin-footguns";
const BLOG: &str = "https://www.simpmusic.org/blogs";

/// Home's own dialogs get this long to come up before a banner is looked for.
const SETTLE: Duration = Duration::from_millis(1000);
/// How long nothing may have stood in the banner's way before it comes, and how often that is looked at.
const CLEAR: Duration = Duration::from_millis(400);
const LOOK: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Request {
    Review,
    ShareLyrics,
    Blog,
    Footguns,
}

/// Which request the start numbered `opened` comes with.
fn request(opened: i32, shares_lyrics: bool, blog_seen: bool, starred: bool) -> Option<Request> {
    if (10..=50).contains(&opened) && opened % 10 == 0 {
        Some(Request::Review)
    } else if (opened == 1 || opened % 15 == 0) && opened <= 60 && !shares_lyrics {
        Some(Request::ShareLyrics)
    } else if opened == 5 {
        (!blog_seen).then_some(Request::Blog)
    } else if opened == 6 && !starred {
        Some(Request::Footguns)
    } else {
        None
    }
}

struct Pending {
    banner: Banner,
    /// What was kept of the banners shown before it.
    shown: Option<String>,
    /// For how long nothing has stood in its way.
    clear: Duration,
}

impl Pending {
    fn on_screen(&self) -> bool {
        self.clear >= CLEAR
    }
}

pub struct Launch {
    window: AnyWindowHandle,
    artwork: Entity<Artwork>,
    request: Option<Request>,
    log_in: bool,
    never_again: bool,
    consent: LyricsConsent,
    /// The alert is decided once, with the first answer.
    known: bool,
    /// Whether there will be a banner is settled.
    decided: bool,
    pending: Option<Pending>,
    reading: Task<()>,
    answering: Task<()>,
    deciding: Task<()>,
    _changed: Subscription,
}

impl Launch {
    pub fn new(artwork: Entity<Artwork>, window: &Window, cx: &mut Context<Self>) -> Self {
        // Home's tips come after everything Home has to say by itself.
        tips::hold(Hold::HomePromo, true, cx);
        Self {
            window: window.window_handle(),
            artwork,
            request: None,
            log_in: false,
            never_again: false,
            consent: LyricsConsent::default(),
            known: false,
            decided: false,
            pending: None,
            reading: Task::ready(()),
            answering: Task::ready(()),
            deciding: Task::ready(()),
            _changed: cx.observe_self(|launch, cx| {
                let busy = !launch.decided
                    || launch.pending.is_some()
                    || launch.request.is_some()
                    || launch.log_in;
                tips::hold(Hold::HomePromo, busy, cx);
            }),
        }
    }

    /// Asks which request is due, as Home does each time it comes to the front.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        #[cfg(feature = "hot")]
        if crate::hot::in_place() {
            self.decided = true;
            return cx.notify();
        }
        let facts = api::home::launch(&client);
        self.reading = cx.spawn(async move |launch, cx| {
            // Nothing is said when it cannot be read: these are only requests.
            if let Ok(facts) = facts.await {
                let _ = launch.update(cx, |launch, cx| launch.learn(&facts, cx));
            }
        });
    }

    fn learn(&mut self, facts: &Facts, cx: &mut Context<Self>) {
        self.request = request(
            facts.open_app_time,
            facts.shares_lyrics,
            facts.blog_seen,
            facts.footguns_starred,
        );
        if !std::mem::replace(&mut self.known, true) {
            self.log_in = facts.log_in_alert;
        }
        if !std::mem::replace(&mut cx.global_mut::<Session>().promo_decided, true) {
            self.decide(cx);
        } else if self.deciding.is_ready() {
            self.decided = true;
        }
        cx.notify();
    }

    /// Once in a start of the app, and over as soon as the user is busy or somewhere else.
    fn decide(&mut self, cx: &mut Context<Self>) {
        let window = self.window;
        self.deciding = cx.spawn(async move |launch, cx| {
            let timer = |cx: &AsyncApp, time| cx.background_executor().timer(time);
            if !Self::has_seen_news(&launch, cx).await {
                return;
            }
            timer(cx, SETTLE).await;
            // A newer release goes first, however long looking for it takes.
            while launch
                .update(cx, |_, cx| cx.global::<Session>().checking_release)
                .is_ok_and(|checking| checking)
            {
                timer(cx, LOOK).await;
            }
            let facts = launch.update(cx, |_, cx| {
                let client = session::client(cx).filter(|_| Self::waits(cx))?;
                Some(api::home::promos(&client))
            });
            let facts = match facts {
                Ok(Some(facts)) => facts.await.ok(),
                _ => None,
            };
            let _ =
                launch.update(cx, |launch, cx| {
                    launch.decided = true;
                    if let Some(facts) = facts.filter(|_| Self::waits(cx)) {
                        launch.pending = promo::choose(&facts, &promo::here(&i18n::language()))
                            .map(|banner| Pending {
                                banner,
                                shown: facts.shown,
                                clear: Duration::ZERO,
                            });
                    }
                    cx.notify();
                });
            loop {
                let goes_on = window.update(cx, |_, window, cx| {
                    launch.update(cx, |launch, cx| launch.look(window, cx))
                });
                if !matches!(goes_on, Ok(Ok(true))) {
                    return;
                }
                timer(cx, LOOK).await;
            }
        });
    }

    /// What's new always comes before a banner. As long as it has not been seen, this start of the app is its own and no
    /// banner is looked for, whether it can come up or not: this asks until it has what it shows.
    async fn has_seen_news(launch: &WeakEntity<Self>, cx: &mut AsyncApp) -> bool {
        let mut pause = Duration::from_secs(1);
        loop {
            let asked = launch.update(cx, |_, cx| {
                Some(api::home::whats_new(
                    &session::client(cx)?,
                    &i18n::language(),
                ))
            });
            // Without an answer nothing is known, least of all that it has been seen.
            let answer = match asked {
                Ok(Some(asked)) => asked.await.ok(),
                Ok(None) => None,
                Err(_) => return false,
            };
            if answer.as_ref().is_some_and(|answer| answer.seen) {
                return true;
            }
            let goes_on = launch.update(cx, |launch, cx| {
                let Some(answer) = answer else {
                    return !session::is_over(cx);
                };
                let card = whats_new::card(cx);
                if !std::mem::replace(&mut launch.decided, true) {
                    card.update(cx, |card, cx| card.owe(cx));
                    cx.notify();
                }
                let Some(offer) = answer.offer else {
                    return !session::is_over(cx);
                };
                card.update(cx, |card, cx| card.offer(offer, cx));
                false
            });
            if !matches!(goes_on, Ok(true)) {
                return false;
            }
            cx.background_executor().timer(pause).await;
            pause = (pause * 2).min(Duration::from_secs(60));
        }
    }

    fn waits(cx: &App) -> bool {
        !cx.global::<Session>().started && nav::current(cx) == Route::Home
    }

    /// Whether the banner still wants looking after.
    fn look(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(pending) = &mut self.pending else {
            return false;
        };
        let before = pending.on_screen();
        if nav::current(cx) != Route::Home || !before && cx.global::<Session>().started {
            self.pending = None;
            cx.notify();
            return false;
        }
        // Its own dialog is one of them once it is there; a tip is in nobody's way.
        let mine = usize::from(before) + usize::from(tips::is_showing(cx));
        if open_layers(window, cx) > mine {
            pending.clear = Duration::ZERO;
        } else if !before {
            pending.clear += LOOK;
        }
        if pending.on_screen() != before {
            if !before {
                usage::promo(&pending.banner.id, "shown", cx);
            }
            cx.notify();
        }
        true
    }

    /// Tells the server, and then asks what is due now that the count has moved on.
    fn answer(&mut self, tell: impl FnOnce(&Client) -> api::Request<()>, cx: &mut Context<Self>) {
        self.request = None;
        cx.notify();
        let Some(client) = session::client(cx) else {
            return;
        };
        let told = tell(&client);
        self.answering = cx.spawn(async move |launch, cx| {
            let told = told.await;
            let _ = launch.update(cx, |launch, cx| match told {
                Ok(()) => launch.read(cx),
                Err(error) => session::fail(error, cx),
            });
        });
    }

    fn later(&mut self, cx: &mut Context<Self>) {
        self.answer(api::home::later, cx);
    }

    fn close_log_in(&mut self, cx: &mut Context<Self>) {
        self.log_in = false;
        cx.notify();
        if self.never_again
            && let Some(client) = session::client(cx)
        {
            let told = api::home::no_log_in_alert(&client);
            cx.spawn(async move |_, cx| {
                if let Err(error) = told.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    /// Takes the banner away, and it counts as shown.
    fn put_away(&mut self, cx: &mut Context<Self>) -> Option<Banner> {
        let Pending { banner, shown, .. } = self.pending.take()?;
        cx.notify();
        let client = session::client(cx)?;
        let kept = promo::with_shown_here(shown.as_deref(), &banner.id);
        let told = api::home::promos_shown(&client, &kept);
        cx.spawn(async move |_, cx| {
            if let Err(error) = told.await {
                cx.update(|cx| session::fail(error, cx));
            }
        })
        .detach();
        Some(banner)
    }

    fn log_in_alert(&self, cx: &mut Context<Self>) -> AlertDialog {
        let launch = cx.weak_entity();
        let act = |act: fn(&mut Self, &mut Context<Self>)| {
            let launch = launch.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = launch.update(cx, act);
            }
        };
        let ticked = self.never_again;
        let turn: Act = Rc::new(act(|launch, cx| {
            launch.never_again = !launch.never_again;
            cx.notify();
        }));
        AlertDialog::new("log-in-alert", t!(warning))
            .open(self.log_in)
            // Pressed away, it says nothing about the next time.
            .on_dismiss(act(|launch, cx| {
                launch.log_in = false;
                cx.notify();
            }))
            .text(t!(log_in_warning))
            .child(move || {
                div().pt(px(4.)).child(TickRow {
                    id: "never-again",
                    label: t!(do_not_show_again),
                    role: Role::BodyMedium,
                    ticked,
                    small: false,
                    turn: turn.clone(),
                })
            })
            .action(DialogAction::new(t!(cancel), act(Self::close_log_in)))
            .action(DialogAction::new(
                t!(go_to_log_in_page),
                act(|launch, cx| {
                    launch.close_log_in(cx);
                    nav::open(Route::Login, cx);
                }),
            ))
    }

    /// The four requests, of which one at most is open.
    fn requests(&self, cx: &mut Context<Self>) -> [AlertDialog; 4] {
        let launch = cx.weak_entity();
        let act = |act: fn(&mut Self, &mut Context<Self>)| {
            let launch = launch.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = launch.update(cx, act);
            }
        };
        let dialog = |id: &'static str, title: &'static str, request| {
            AlertDialog::new(id, title)
                .role(Role::BodySmall)
                .title_role(Role::LabelSmall)
                .open(self.request == Some(request))
        };
        let later = || DialogAction::new(t!(later), act(Self::later));
        let review = {
            let launch = launch.clone();
            dialog("review", t!(enjoying_simpmusic), Request::Review)
                .logo()
                .child(move || {
                    let launch = launch.clone();
                    ReviewText {
                        follow: Rc::new(move |address, _, cx| {
                            let _ = launch.update(cx, |launch, cx| {
                                launch.answer(api::home::reviewed, cx);
                            });
                            cx.open_url(address);
                        }),
                    }
                })
                .action(later())
                .action(DialogAction::new(
                    t!(give_a_star),
                    act(|launch, cx| {
                        launch.answer(api::home::reviewed, cx);
                        cx.open_url(REPOSITORY);
                    }),
                ))
        };
        let blog_seen = |launch: &mut Self, cx: &mut Context<Self>| {
            launch.answer(api::home::blog_seen, cx);
        };
        let blog = dialog("blog", t!(blog_promo_title), Request::Blog)
            .logo()
            .on_dismiss(act(blog_seen))
            .child(|| small_print(t!(blog_promo_message)))
            .action(DialogAction::new(t!(later), act(blog_seen)))
            .action(DialogAction::new(
                t!(visit_blog),
                act(move |launch, cx| {
                    launch.answer(api::home::blog_seen, cx);
                    cx.open_url(BLOG);
                }),
            ));
        let artwork = self.artwork.clone();
        let footguns = dialog("footguns", t!(footguns_promo_title), Request::Footguns)
            .child(move || RepositoryText {
                artwork: artwork.clone(),
                picture: FOOTGUNS_PICTURE.into(),
                text: t!(footguns_promo_message).into(),
            })
            .action(later())
            .action(DialogAction::new(
                t!(give_a_star),
                act(|launch, cx| {
                    launch.answer(api::home::footguns_starred, cx);
                    cx.open_url(FOOTGUNS);
                }),
            ));
        let (consent, form) = (self.consent.clone(), launch.clone());
        let share = dialog(
            "share-lyrics",
            t!(help_build_lyrics_database),
            Request::ShareLyrics,
        )
        .child(move || {
            let launch = form.clone();
            consent.clone().on_change(move |consent, _, cx| {
                let _ = launch.update(cx, |launch, cx| {
                    launch.consent = consent;
                    cx.notify();
                });
            })
        })
        .action(later())
        .action(DialogAction::new(
            t!(ok),
            act(|launch, cx| {
                let (name, email) = launch.consent.contributor().unzip();
                launch.answer(
                    |client| api::home::share_lyrics(client, name.as_deref(), email.as_deref()),
                    cx,
                );
            }),
        ));
        [review, share, blog, footguns]
    }

    fn banner(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Dialog {
        // Without its picture there is no banner, and that does not count as shown.
        let failed = self.pending.as_ref().is_some_and(|pending| {
            let url = &pending.banner.picture;
            pending.on_screen()
                && self.artwork.update(cx, |art, cx| {
                    art.original(url, window, cx).is_none() && art.settled(url, 0, 0)
                })
        });
        if failed {
            self.pending = None;
            // The tips hear of it once this is drawn.
            let launch = cx.weak_entity();
            cx.defer(move |cx| {
                let _ = launch.update(cx, |_, cx| cx.notify());
            });
        }
        let shown = self.pending.as_ref().filter(|pending| pending.on_screen());
        let mut dialog = Dialog::new("promo").open(shown.is_some());
        if let Some(pending) = shown {
            let picture = SharedString::from(pending.banner.picture.clone());
            let (artwork, launch) = (self.artwork.clone(), cx.weak_entity());
            dialog = dialog.child(move || {
                let (opened, closed) = (launch.clone(), launch.clone());
                PromoBanner {
                    artwork: artwork.clone(),
                    picture: picture.clone(),
                    open: Rc::new(move |_, cx| {
                        let banner = opened.update(cx, Self::put_away).ok().flatten();
                        if let Some(banner) = banner {
                            usage::promo(&banner.id, "opened", cx);
                            links::open(&banner.link, cx);
                        }
                    }),
                    close: Rc::new(move |_, cx| {
                        let banner = closed.update(cx, Self::put_away).ok().flatten();
                        if let Some(banner) = banner {
                            usage::promo(&banner.id, "closed", cx);
                        }
                    }),
                }
            });
        }
        dialog
    }
}

impl Render for Launch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        div()
            .child(self.log_in_alert(cx))
            .children(self.requests(cx))
            .child(self.banner(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, request};

    #[test]
    fn a_start_comes_with_the_request_of_its_number() {
        // (starts, shares lyrics, blog seen, starred)
        let first = |opened| request(opened, false, false, false);
        for (opened, due) in [
            (0, Some(Request::ShareLyrics)),
            (1, Some(Request::ShareLyrics)),
            (2, None),
            (5, Some(Request::Blog)),
            (6, Some(Request::Footguns)),
            (10, Some(Request::Review)),
            (15, Some(Request::ShareLyrics)),
            (16, None),
            (30, Some(Request::Review)),
            (31, None),
            (45, Some(Request::ShareLyrics)),
            (46, None),
            (50, Some(Request::Review)),
            (56, None),
            (60, Some(Request::ShareLyrics)),
            (70, None),
            (75, None),
        ] {
            assert_eq!(first(opened), due, "start {opened}");
        }
    }

    #[test]
    fn what_was_answered_is_not_asked_again() {
        assert_eq!(request(15, true, false, false), None);
        assert_eq!(request(30, true, false, false), Some(Request::Review));
        assert_eq!(request(5, false, true, false), None);
        assert_eq!(request(6, false, false, true), None);
    }
}

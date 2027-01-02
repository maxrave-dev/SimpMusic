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

//! The taste card's state and what its buttons do (TasteViewModel.kt).

use crate::{
    api,
    artwork::Picture,
    components::taste::{TasteCard, TasteState},
    models::{
        taste::{Answer, Failure, FailureKind, Preview, Profile, Taste},
        wrapped::REQUIRED_DAYS,
    },
    t,
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::*;

#[derive(Default)]
enum Request {
    #[default]
    Idle,
    Running,
    Failed(Failure),
}

/// One for the page that shows the card, kept as long as the page.
#[derive(Default)]
pub struct TasteSource {
    tracking: bool,
    profile: Option<Profile>,
    preview: Option<Preview>,
    request: Request,
    reading: Option<Task<()>>,
    counting: Option<Task<()>>,
    asking: Option<Task<()>>,
    _shown: Option<Subscription>,
}

impl TasteSource {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            _shown: nav::on_change(cx, Self::refresh),
            ..Self::default()
        };
        this.refresh(cx);
        this
    }

    /// Asks again whether the card shows at all and whether a key is set: both change on other pages.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::taste::taste(&client);
        self.reading = Some(cx.spawn(async move |this, cx| {
            if let Ok(taste) = request.await {
                let _ = this.update(cx, |this, cx| this.apply(taste, cx));
            }
        }));
        // Counting reads a year of plays, so it is done once.
        if self.preview.is_none() && self.counting.is_none() {
            let request = api::taste::preview(&client);
            self.counting = Some(cx.spawn(async move |this, cx| {
                let answer = request.await;
                let _ = this.update(cx, |this, cx| {
                    this.preview = answer.ok();
                    this.counting = None;
                    cx.notify();
                });
            }));
        }
    }

    fn apply(&mut self, taste: Taste, cx: &mut Context<Self>) {
        self.tracking = taste.tracking;
        if !matches!(self.request, Request::Running) {
            self.profile = taste.profile;
        }
        // Back from Settings with a key: "not set up" has nothing left to say.
        if taste.configured
            && matches!(&self.request, Request::Failed(failure) if failure.kind == FailureKind::NotConfigured)
        {
            self.request = Request::Idle;
        }
        cx.notify();
    }

    /// Asks for a reading, or a new one. When a new one fails, the old one stays.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        if matches!(self.request, Request::Running) {
            return;
        }
        self.request = Request::Running;
        cx.notify();
        let answer = api::taste::ask(&client.patient());
        self.asking = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await.unwrap_or_else(|error| Answer {
                profile: None,
                error: Some(Failure {
                    kind: FailureKind::Temporary,
                    status_code: None,
                    message: Some(error.to_string()),
                }),
            });
            let _ = this.update(cx, |this, cx| this.answered(answer, cx));
        }));
    }

    fn answered(&mut self, answer: Answer, cx: &mut Context<Self>) {
        self.request = Request::Idle;
        if let Some(profile) = answer.profile {
            self.profile = Some(profile);
        } else if let Some(failure) = answer.error {
            if self.profile.is_some() {
                let message = match (failure.kind, failure.message) {
                    (FailureKind::NotConfigured, _) => t!(taste_not_configured_title).to_owned(),
                    (_, Some(message)) => message,
                    (_, None) => t!(taste_error_generic).to_owned(),
                };
                session::toast(message, cx);
            } else {
                self.request = Request::Failed(failure);
            }
        }
        cx.notify();
    }

    /// None hides the card: tracking is off, or the history has not been counted yet.
    fn state(&self) -> Option<TasteState> {
        if !self.tracking {
            return None;
        }
        if let Some(profile) = &self.profile {
            return Some(TasteState::Ready {
                profile: profile.clone(),
                again: matches!(self.request, Request::Running),
            });
        }
        match &self.request {
            Request::Running => return Some(TasteState::Waiting),
            Request::Failed(failure) => return Some(TasteState::Failed(failure.clone())),
            Request::Idle => (),
        }
        let so_far = self.preview.as_ref()?.active_days;
        Some(if so_far < REQUIRED_DAYS {
            TasteState::NotEnough {
                needed: REQUIRED_DAYS,
                so_far,
            }
        } else {
            TasteState::Invite
        })
    }

    /// Whether the card takes any room.
    pub fn is_shown(&self) -> bool {
        self.tracking
            && (self.profile.is_some()
                || self.preview.is_some()
                || !matches!(self.request, Request::Idle))
    }
}

/// "What's your music taste?", for the Your library tab, under its four cards. Takes the width it is given.
pub fn taste_card(source: &Entity<TasteSource>, cx: &App) -> AnyElement {
    let taste = source.read(cx);
    let Some(state) = taste.state() else {
        return div().into_any_element();
    };
    let images = match &state {
        TasteState::Ready { profile, .. } => profile.artist_images.clone(),
        _ => taste
            .preview
            .as_ref()
            .map(|preview| preview.artist_images.clone())
            .unwrap_or_default(),
    };
    let faces = images
        .into_iter()
        .map(|url| Picture::Remote(session::artwork(cx), url.into()))
        .collect();
    let [ask, share, copy] = std::array::from_fn(|_| source.downgrade());
    let reading =
        |source: &WeakEntity<TasteSource>, cx: &App| source.upgrade()?.read(cx).profile.clone();
    TasteCard::new("taste-card", state, faces)
        .on_ask(move |_, cx| {
            let _ = ask.update(cx, TasteSource::ask);
        })
        .on_settings(|_, cx| nav::open(Route::Settings, cx))
        .on_share(move |_, cx| {
            if let Some(profile) = reading(&share, cx) {
                super::taste(profile, cx);
            }
        })
        .on_copy(move |_, cx| {
            if let Some(profile) = reading(&copy, cx) {
                let text = format!("{}\n\n{}", profile.headline, profile.summary);
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                session::toast(t!(copied_to_clipboard), cx);
            }
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Failure, FailureKind, Preview, Profile, Request, TasteSource, TasteState};
    use jiff::civil::date;

    fn profile() -> Profile {
        Profile {
            headline: "Night driver".into(),
            summary: "Slow.".into(),
            artist_images: Vec::new(),
            generated_on: date(2026, 12, 20),
        }
    }
    fn counted(active_days: i64) -> TasteSource {
        TasteSource {
            tracking: true,
            preview: Some(Preview {
                active_days,
                artist_images: Vec::new(),
            }),
            ..TasteSource::default()
        }
    }

    #[test]
    fn the_card_goes_from_an_invitation_to_a_reading() {
        assert!(!TasteSource::default().is_shown());
        let uncounted = TasteSource {
            tracking: true,
            ..TasteSource::default()
        };
        assert!(!uncounted.is_shown());
        assert!(matches!(
            counted(29).state(),
            Some(TasteState::NotEnough {
                needed: 30,
                so_far: 29
            })
        ));
        let mut taste = counted(30);
        assert!(matches!(taste.state(), Some(TasteState::Invite)));
        taste.request = Request::Running;
        assert!(matches!(taste.state(), Some(TasteState::Waiting)));
        taste.request = Request::Failed(Failure {
            kind: FailureKind::Rejected,
            status_code: Some(401),
            message: None,
        });
        assert!(matches!(taste.state(), Some(TasteState::Failed(_))));
        taste.tracking = false;
        assert!(!taste.is_shown());
    }

    #[test]
    fn a_reading_stays_while_a_new_one_is_written() {
        let mut taste = counted(200);
        taste.profile = Some(profile());
        assert!(matches!(
            taste.state(),
            Some(TasteState::Ready { again: false, .. })
        ));
        taste.request = Request::Running;
        assert!(matches!(
            taste.state(),
            Some(TasteState::Ready { again: true, .. })
        ));
    }
}

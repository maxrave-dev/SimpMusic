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

//! The line the remote config puts under the lyrics.

use super::state::PlayerLyrics;
use crate::{
    api,
    models::launch::Promos,
    ui::{
        home::promo::{self, LyricsPromo},
        session, usage,
    },
};
use gpui_kit::*;

impl PlayerLyrics {
    pub(in crate::ui) fn promo(&self) -> Option<&LyricsPromo> {
        self.promo.as_ref()
    }

    /// Looks for it anew as a page of lyrics opens.
    pub(super) fn load_promo(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let facts = api::home::promos(&client);
        self.promo_task = Some(cx.spawn(async move |lyrics, cx| {
            let Ok(facts) = facts.await else { return };
            let _ = lyrics.update(cx, |lyrics, cx| {
                let promo = promo::under_lyrics(&facts);
                if lyrics.promo != promo {
                    lyrics.promo = promo;
                    cx.notify();
                }
            });
        }));
    }

    /// Opened or put away, it does not come back in this version of the app, on any page.
    pub(super) fn put_promo_away(&mut self, action: &str, cx: &mut Context<Self>) {
        let Some((promo, client)) = self.promo.take().zip(session::client(cx)) else {
            return;
        };
        usage::promo(&promo.id, action, cx);
        cx.notify();
        self.promo_task = Some(cx.spawn(async move |lyrics, cx| {
            // A banner may have been shown since it was read.
            let Ok(facts) = api::home::promos(&client).await else {
                return;
            };
            let shown = promo::with_shown_here(facts.shown.as_deref(), &promo.id);
            let told = api::home::promos_shown(&client, &shown);
            if told.await.is_ok() {
                // There may be another one after it.
                let _ = lyrics.update(cx, |lyrics, cx| {
                    lyrics.promo = promo::under_lyrics(&Promos {
                        shown: Some(shown),
                        ..facts
                    });
                    cx.notify();
                });
            }
        }));
    }
}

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

//! What the page of browser profiles knows, and what that makes each of its rows (BrowserLoginViewModel.kt and
//! BrowserLoginPanel of LogInScreen.kt).

use crate::{
    models::account::{Failure, Profile, ProfileStatus, SignedIn},
    t,
};
use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Problem {
    Failed(Failure),
    /// The service did not take the cookies that were read.
    Rejected,
}

pub(super) struct State {
    pub loading: bool,
    pub profiles: Vec<Profile>,
    /// The profile being imported from.
    pub importing: Option<String>,
    problem: Option<Problem>,
    /// The profile `problem` is about.
    failed: Option<String>,
    /// The system's settings were opened from here: look again once the window is back.
    pub awaiting_access: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            loading: true,
            profiles: Vec::new(),
            importing: None,
            problem: None,
            failed: None,
            awaiting_access: false,
        }
    }
}

/// What a browser's row shows and does.
#[derive(Debug, PartialEq)]
pub(super) struct Row {
    pub subtitle: SharedString,
    pub enabled: bool,
    /// It opens the system's settings instead of importing.
    pub needs_access: bool,
}

impl State {
    pub fn busy(&self) -> bool {
        self.loading || self.importing.is_some()
    }

    /// There is nothing to choose from, and nothing went wrong looking for it.
    pub fn found_nothing(&self) -> bool {
        !self.loading && self.profiles.is_empty() && self.problem.is_none()
    }

    /// False while an import is on its way, which a new list would pull the rug from under.
    pub fn look(&mut self) -> bool {
        if self.importing.is_some() {
            return false;
        }
        self.loading = true;
        self.forget();
        self.awaiting_access = false;
        true
    }

    pub fn found(&mut self, profiles: Option<Vec<Profile>>) {
        self.loading = false;
        match profiles {
            Some(profiles) => self.profiles = profiles,
            None => self.problem = Some(Problem::Failed(Failure::InvalidData)),
        }
    }

    pub fn import(&mut self, profile: &Profile) -> bool {
        if self.busy() {
            return false;
        }
        self.importing = Some(profile.id.clone());
        self.forget();
        true
    }

    /// Whether the sign-in is done. No answer at all is as good as one that could not be read.
    pub fn imported(&mut self, answer: Option<SignedIn>) -> bool {
        let profile = self.importing.take();
        let answer = answer.unwrap_or(SignedIn {
            accepted: false,
            failure: Some(Failure::InvalidData),
        });
        if let Some(failure) = answer.failure {
            self.problem = Some(Problem::Failed(failure));
            self.failed = profile;
        } else if !answer.accepted {
            self.problem = Some(Problem::Rejected);
        }
        answer.accepted
    }

    fn forget(&mut self) {
        self.problem = None;
        self.failed = None;
    }

    /// Only a Mac has settings to open for this, and only a file that may not be read is helped by them: a refused
    /// keychain is not.
    fn needs_access(&self, profile: &Profile, mac: bool) -> bool {
        mac && (profile.status == ProfileStatus::PermissionRequired
            || self.problem == Some(Problem::Failed(Failure::FileAccessDenied))
                && self.failed.as_ref() == Some(&profile.id))
    }

    pub fn row(&self, profile: &Profile, service: &str, mac: bool) -> Row {
        Row {
            subtitle: match profile.status {
                ProfileStatus::CookiesFound => t!(browser_login_found, service).into(),
                ProfileStatus::NoCookies => t!(browser_login_missing, service).into(),
                ProfileStatus::PermissionRequired => permission(mac).into(),
                ProfileStatus::Unreadable => t!(browser_login_unreadable).into(),
                ProfileStatus::Unsupported => t!(browser_login_unsupported).into(),
            },
            enabled: !self.busy() && profile.status != ProfileStatus::Unsupported,
            needs_access: self.needs_access(profile, mac),
        }
    }

    pub fn problem(&self, service: &str, mac: bool) -> Option<SharedString> {
        Some(match self.problem? {
            Problem::Rejected => t!(browser_login_rejected).into(),
            Problem::Failed(failure) => match failure {
                Failure::FileAccessDenied => permission(mac).into(),
                Failure::AccessDenied => t!(browser_login_permission).into(),
                Failure::KeyUnavailable => t!(browser_login_key_unavailable).into(),
                Failure::UnsupportedEncryption => t!(browser_login_unsupported).into(),
                Failure::DatabaseBusy => t!(browser_login_busy).into(),
                Failure::NoCookies => t!(browser_login_missing, service).into(),
                Failure::InvalidData => t!(browser_login_unreadable).into(),
            },
        })
    }

    /// The profiles under the names of their browsers, in the order they came.
    pub fn browsers(&self) -> Vec<(&str, Vec<&Profile>)> {
        let mut browsers: Vec<(&str, Vec<&Profile>)> = Vec::new();
        for profile in &self.profiles {
            match browsers
                .iter_mut()
                .find(|(name, _)| *name == profile.browser)
            {
                Some((_, profiles)) => profiles.push(profile),
                None => browsers.push((&profile.browser, vec![profile])),
            }
        }
        browsers
    }
}

fn permission(mac: bool) -> &'static str {
    if mac {
        t!(browser_login_full_disk_access)
    } else {
        t!(browser_login_permission)
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, State};
    use crate::{
        models::account::{Failure, Profile, ProfileStatus, SignedIn},
        t,
    };

    fn profile(id: &str, status: ProfileStatus) -> Profile {
        Profile {
            id: id.into(),
            browser: id.split('-').next().unwrap().to_uppercase(),
            name: "Default".into(),
            status,
            keychain: false,
        }
    }

    fn listing(profiles: &[Profile]) -> State {
        let mut state = State::default();
        state.found(Some(profiles.to_vec()));
        state
    }

    fn failed(state: &mut State, at: &Profile, failure: Failure) {
        assert!(state.import(at));
        assert!(!state.imported(Some(SignedIn {
            accepted: false,
            failure: Some(failure),
        })));
    }

    #[test]
    fn a_row_says_what_was_found_and_whether_it_can_be_pressed() {
        let state = State {
            loading: false,
            ..State::default()
        };
        for (status, mac, subtitle, enabled, needs_access) in [
            (
                ProfileStatus::CookiesFound,
                true,
                t!(browser_login_found, "YouTube"),
                true,
                false,
            ),
            (
                ProfileStatus::NoCookies,
                true,
                t!(browser_login_missing, "YouTube"),
                true,
                false,
            ),
            (
                ProfileStatus::PermissionRequired,
                true,
                t!(browser_login_full_disk_access).to_owned(),
                true,
                true,
            ),
            // Nothing but a Mac has System Settings to open.
            (
                ProfileStatus::PermissionRequired,
                false,
                t!(browser_login_permission).to_owned(),
                true,
                false,
            ),
            (
                ProfileStatus::Unreadable,
                true,
                t!(browser_login_unreadable).to_owned(),
                true,
                false,
            ),
            (
                ProfileStatus::Unsupported,
                true,
                t!(browser_login_unsupported).to_owned(),
                false,
                false,
            ),
        ] {
            assert_eq!(
                state.row(&profile("chrome", status), "YouTube", mac),
                Row {
                    subtitle: subtitle.into(),
                    enabled,
                    needs_access
                },
                "{status:?}, mac: {mac}"
            );
        }
    }

    #[test]
    fn a_file_denied_after_it_was_found_offers_settings_on_its_own_row_only() {
        let (chrome, zen) = (
            profile("chrome", ProfileStatus::CookiesFound),
            profile("zen", ProfileStatus::CookiesFound),
        );
        let mut state = listing(&[chrome.clone(), zen.clone()]);
        failed(&mut state, &chrome, Failure::FileAccessDenied);
        assert!(state.row(&chrome, "YouTube", true).needs_access);
        assert!(!state.row(&zen, "YouTube", true).needs_access);
        assert!(!state.row(&chrome, "YouTube", false).needs_access);
        assert_eq!(
            state.problem("YouTube", true).as_deref(),
            Some(t!(browser_login_full_disk_access))
        );
    }

    #[test]
    fn a_refused_keychain_is_not_called_a_matter_of_disk_access() {
        let chrome = profile("chrome", ProfileStatus::CookiesFound);
        let mut state = listing(std::slice::from_ref(&chrome));
        failed(&mut state, &chrome, Failure::AccessDenied);
        assert!(!state.row(&chrome, "YouTube", true).needs_access);
        assert_eq!(
            state.problem("YouTube", true).as_deref(),
            Some(t!(browser_login_permission))
        );
    }

    #[test]
    fn one_import_at_a_time_and_no_new_list_under_it() {
        let chrome = profile("chrome", ProfileStatus::CookiesFound);
        let mut state = State::default();
        assert!(!state.import(&chrome), "the list is still coming");
        state.found(Some(vec![chrome.clone()]));
        assert!(state.import(&chrome) && !state.import(&chrome) && !state.look());
        assert!(!state.row(&chrome, "YouTube", true).enabled);
        assert!(state.imported(Some(SignedIn {
            accepted: true,
            failure: None
        })));
        assert_eq!(state.problem("YouTube", true), None);
    }

    #[test]
    fn a_refusal_and_a_silence_are_told_apart_and_gone_with_the_next_try() {
        let chrome = profile("chrome", ProfileStatus::CookiesFound);
        let mut state = listing(std::slice::from_ref(&chrome));
        assert!(state.import(&chrome) && !state.imported(Some(SignedIn::default())));
        assert_eq!(
            state.problem("YouTube", true).as_deref(),
            Some(t!(browser_login_rejected))
        );
        assert!(state.import(&chrome) && !state.imported(None));
        assert_eq!(
            state.problem("YouTube", true).as_deref(),
            Some(t!(browser_login_unreadable))
        );
        assert!(state.look() && state.problem("YouTube", true).is_none());
        assert_eq!(
            state.profiles,
            [chrome],
            "the old list stands until the new one"
        );
    }

    #[test]
    fn the_guide_is_for_no_browser_and_not_for_a_failure() {
        assert!(!State::default().found_nothing());
        assert!(listing(&[]).found_nothing());
        let mut state = State::default();
        state.found(None);
        assert!(!state.found_nothing());
    }

    #[test]
    fn profiles_stand_under_their_browser() {
        let state = listing(&[
            profile("chrome-1", ProfileStatus::CookiesFound),
            profile("chrome-2", ProfileStatus::NoCookies),
            profile("safari-1", ProfileStatus::PermissionRequired),
        ]);
        let shown: Vec<_> = state
            .browsers()
            .into_iter()
            .map(|(name, profiles)| (name, profiles.len()))
            .collect();
        assert_eq!(shown, [("CHROME", 2), ("SAFARI", 1)]);
    }
}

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

//! What the two kinds of sync with a phone are doing (SyncRoutes.kt).

use serde::{Deserialize, Serialize};

/// Where on this computer's networks a phone may reach it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub interface_name: String,
    pub ip: String,
}

/// The code to scan. Its link holds a one-time key and stays with the server, which sends only what to draw.
#[derive(Clone, Deserialize, PartialEq)]
pub struct Invite {
    pub qr: Vec<String>,
    pub addresses: Vec<Address>,
    pub selected: Address,
}

/// The phone's sign-ins on their way here.
#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(tag = "step", rename_all = "kebab-case")]
pub enum LoginSync {
    #[default]
    Starting,
    Waiting {
        invite: Invite,
    },
    Connected,
    Done {
        services: Vec<String>,
    },
    Expired,
    Rejected {
        message: String,
    },
    NoNetwork,
    Failed {
        message: String,
    },
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub os: String,
    pub last_sync_at: Option<i64>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Problem {
    PortInUse,
    WindowsPublicNetwork,
    /// The rest of them are a phone's to have.
    #[serde(other)]
    Failed,
}

#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(tag = "step", rename_all = "kebab-case")]
pub enum Pairing {
    #[default]
    Idle,
    Starting,
    Waiting {
        invite: Invite,
    },
    Paired {
        name: String,
    },
    NoNetwork,
    Failed {
        problem: Problem,
        message: String,
    },
}

/// Another device's settings that differ from this one's, by the names they are stored under.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OtherSettings {
    pub from_name: String,
    pub keys: Vec<String>,
}

/// The phones paired with this computer.
#[derive(Clone, Default, Deserialize, PartialEq)]
pub struct LibrarySync {
    pub peers: Vec<Peer>,
    pub problem: Option<Problem>,
    pub pairing: Pairing,
    pub settings: Option<OtherSettings>,
}

/// Sign-ins a paired phone sent, waiting for a yes or a no here; from nobody when none wait.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PendingLogins {
    pub from_name: Option<String>,
    pub services: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::{LibrarySync, LoginSync, Pairing, PendingLogins, Problem};
    use crate::models::player::Event;

    fn event(json: &str) -> Event {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn every_step_of_a_sign_in_from_a_phone_is_understood() {
        // As SyncRoutes.kt writes them: every field each time, whichever step it is.
        let step = |step: &str, invite: &str, message: &str| {
            let json = format!(
                r#"{{"type":"login-sync","step":"{step}","invite":{invite},"services":["Spotify"],"message":"{message}"}}"#
            );
            match event(&json) {
                Event::LoginSync(state) => state,
                _ => panic!("{step} is another event"),
            }
        };
        let invite = r#"{"qr":["10","01"],"addresses":[{"interfaceName":"en0","ip":"a"},{"interfaceName":"en1","ip":"b"}],"selected":{"interfaceName":"en1","ip":"b"}}"#;
        assert!(step("starting", "null", "") == LoginSync::Starting);
        assert!(step("connected", "null", "") == LoginSync::Connected);
        assert!(step("expired", "null", "") == LoginSync::Expired);
        assert!(step("no-network", "null", "") == LoginSync::NoNetwork);
        let LoginSync::Waiting { invite } = step("waiting", invite, "") else {
            panic!("a code is waiting to be scanned");
        };
        assert_eq!(invite.selected, invite.addresses[1]);
        assert_eq!(invite.qr.len(), 2);
        assert!(
            matches!(step("done", "null", ""), LoginSync::Done { services } if services == ["Spotify"])
        );
        assert!(
            matches!(step("failed", "null", "why"), LoginSync::Failed { message } if message == "why")
        );
        assert!(
            matches!(step("rejected", "null", "why"), LoginSync::Rejected { message } if message == "why")
        );
    }

    #[test]
    fn the_state_of_the_paired_phones_is_understood() {
        let json = |pairing: &str| {
            format!(
                r#"{{"type":"library-sync","peers":[{{"id":"1","name":"Phone","os":"Android 17","lastSyncAt":null}}],
                "problem":"WINDOWS_PUBLIC_NETWORK","pairing":{pairing},"settings":{{"fromName":"Phone","keys":["quality"]}}}}"#
            )
        };
        let pairing = |step: &str, problem: &str| {
            json(&format!(
                r#"{{"step":"{step}","invite":null,"name":"Phone","problem":{problem},"message":"why"}}"#
            ))
        };
        let read = |json: String| -> LibrarySync {
            match event(&json) {
                Event::LibrarySync(state) => state,
                _ => panic!("another event"),
            }
        };
        let idle = read(pairing("idle", "null"));
        assert_eq!(idle.problem, Some(Problem::WindowsPublicNetwork));
        assert_eq!(idle.peers[0].last_sync_at, None);
        assert_eq!(idle.settings.unwrap().keys, ["quality"]);
        assert!(idle.pairing == Pairing::Idle);
        assert!(
            matches!(read(pairing("paired", "null")).pairing, Pairing::Paired { name } if name == "Phone")
        );
        for (name, problem) in [
            ("PORT_IN_USE", Problem::PortInUse),
            ("FAILED", Problem::Failed),
            ("UNREACHABLE", Problem::Failed),
        ] {
            let state = read(pairing("failed", &format!(r#""{name}""#)));
            assert!(
                matches!(state.pairing, Pairing::Failed { problem: it, .. } if it == problem),
                "{name}"
            );
        }
    }

    #[test]
    fn what_a_phone_sent_waits_under_its_name() {
        let read = |json: &str| match event(json) {
            Event::PendingLogins(pending) => pending,
            _ => panic!("another event"),
        };
        let none = read(r#"{"type":"pending-logins","fromName":null,"services":[]}"#);
        assert_eq!(none, PendingLogins::default());
        let some = read(r#"{"type":"pending-logins","fromName":"Phone","services":["Last.fm"]}"#);
        assert_eq!(some.from_name.as_deref(), Some("Phone"));
        assert!(matches!(event(r#"{"type":"account"}"#), Event::Account));
        assert!(matches!(
            event(r#"{"type":"session-expired","expired":true}"#),
            Event::SessionExpired { expired: true }
        ));
    }
}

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

//! Signing in, as the server tells it (AccountRoutes.kt). No cookie or token is among it.

use serde::{Deserialize, Serialize};

/// A saved YouTube account.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub email: String,
    pub name: String,
    pub thumbnail: String,
    pub in_use: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProfileStatus {
    CookiesFound,
    NoCookies,
    PermissionRequired,
    Unreadable,
    Unsupported,
}

/// A browser's profile. It goes back as it came when it is the one to import from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Profile {
    pub id: String,
    pub browser: String,
    pub name: String,
    pub status: ProfileStatus,
    /// macOS asks before its cookies can be read.
    pub keychain: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Failure {
    FileAccessDenied,
    AccessDenied,
    KeyUnavailable,
    UnsupportedEncryption,
    DatabaseBusy,
    InvalidData,
    NoCookies,
}

/// Neither accepted nor failed: the service refused the sign-in.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct SignedIn {
    pub accepted: bool,
    #[serde(default)]
    pub failure: Option<Failure>,
}

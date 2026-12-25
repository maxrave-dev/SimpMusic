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

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum LikeState {
    #[default]
    None,
    Liked,
    Disliked,
}

/// A YouTube comment. The actions and tokens are what YouTube takes back; none of them is ever shown.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub author_avatar: Option<String>,
    pub is_verified: bool,
    pub text: String,
    pub published_time: String,
    pub like_count: String,
    /// What the count reads once this account likes it.
    pub like_count_liked: String,
    pub like_state: LikeState,
    pub is_hearted: bool,
    pub replies_label: Option<String>,
    pub replies_token: Option<String>,
    pub like_action: Option<String>,
    pub unlike_action: Option<String>,
    pub dislike_action: Option<String>,
    pub undislike_action: Option<String>,
    pub reply_params: Option<String>,
    pub reply_placeholder: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CommentsHeader {
    pub count: Option<String>,
    /// None when YouTube offers no comment box: signed out, or no channel.
    pub create_params: Option<String>,
    pub placeholder: Option<String>,
    pub user_avatar: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsPage {
    pub header: Option<CommentsHeader>,
    pub comments: Vec<Comment>,
    pub next_token: Option<String>,
    pub next_label: Option<String>,
}

/// `page` is None when the song's comments are turned off.
#[derive(Deserialize)]
pub struct Comments {
    pub page: Option<CommentsPage>,
}

/// `comment` is None when YouTube took it but did not send it back.
#[derive(Deserialize)]
pub struct PostedComment {
    pub comment: Option<Comment>,
}

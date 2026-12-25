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

//! What the comments of a song are doing, without asking for any of it (CommentsViewModel.kt).

use crate::models::comments::{Comment, CommentsHeader, CommentsPage, LikeState};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Loading,
    Loaded,
    TurnedOff,
    Failed,
}

#[derive(Clone, Debug, Default)]
pub struct Thread {
    pub items: Vec<Comment>,
    pub open: bool,
    pub loading: bool,
    pub next_token: Option<String>,
    pub next_label: Option<String>,
}

#[derive(Default)]
pub struct State {
    pub video_id: Option<String>,
    pub signed_in: bool,
    pub status: Status,
    pub header: CommentsHeader,
    pub comments: Vec<Comment>,
    pub next_token: Option<String>,
    pub loading_more: bool,
    /// Loading the next page failed: it waits for a click instead of trying again at every scroll.
    pub more_failed: bool,
    /// By the id of the comment they are under.
    pub threads: HashMap<String, Thread>,
    pub replying_to: Option<Comment>,
    /// The thread the reply joins: a reply to a reply joins the one it stands in.
    thread: Option<String>,
    pub posting: bool,
    sent: usize,
}

/// Goes on without the comments that are there already: YouTube repeats some, from one page to the next.
fn distinct(comments: impl IntoIterator<Item = Comment>) -> Vec<Comment> {
    let mut seen = HashSet::new();
    comments
        .into_iter()
        .filter(|comment| seen.insert(comment.id.clone()))
        .collect()
}

/// What to send for a new comment or a reply.
#[derive(Debug, PartialEq, Eq)]
pub struct Post {
    pub params: String,
    pub text: String,
    pub is_reply: bool,
}

/// Writing needs a channel, which this account does not have.
#[derive(Debug, PartialEq, Eq)]
pub struct NoChannel;

impl State {
    pub fn new(video_id: String, signed_in: bool) -> Self {
        Self {
            video_id: Some(video_id),
            signed_in,
            ..Self::default()
        }
    }

    /// Whether what is here can stay for this song: a page read signed out has no box to write in.
    pub fn is_of(&self, video_id: &str, signed_in: bool) -> bool {
        self.video_id.as_deref() == Some(video_id)
            && self.signed_in == signed_in
            && self.status != Status::Failed
    }

    /// The first page, or None where the comments are turned off.
    pub fn loaded(&mut self, page: Option<CommentsPage>) {
        let Some(page) = page else {
            self.status = Status::TurnedOff;
            return;
        };
        self.status = Status::Loaded;
        self.header = page.header.unwrap_or_default();
        self.comments = distinct(page.comments);
        self.next_token = page.next_token;
    }

    /// The token of the next page, when there is one to ask for now.
    pub fn start_more(&mut self) -> Option<String> {
        if self.status != Status::Loaded || self.loading_more {
            return None;
        }
        let token = self.next_token.clone()?;
        self.loading_more = true;
        self.more_failed = false;
        Some(token)
    }

    pub fn more_loaded(&mut self, page: Option<CommentsPage>) {
        self.loading_more = false;
        let Some(page) = page else {
            self.more_failed = true;
            return;
        };
        let before = self.comments.len();
        self.comments = distinct(self.comments.drain(..).chain(page.comments));
        // A page with nothing new means the comments have come round, and its token leads round again.
        self.next_token = page.next_token.filter(|_| self.comments.len() > before);
    }

    /// Opens or closes a comment's replies. The token comes back the first time, when they are still to be read.
    pub fn toggle_replies(&mut self, id: &str) -> Option<String> {
        if let Some(thread) = self.threads.get_mut(id)
            && (!thread.items.is_empty() || thread.loading)
        {
            thread.open = !thread.open;
            return None;
        }
        let comment = self.comments.iter().find(|comment| comment.id == id)?;
        let token = comment.replies_token.clone()?;
        self.start_thread(id);
        Some(token)
    }

    pub fn start_more_replies(&mut self, id: &str) -> Option<String> {
        let thread = self.threads.get(id).filter(|thread| !thread.loading)?;
        let token = thread.next_token.clone()?;
        self.start_thread(id);
        Some(token)
    }

    fn start_thread(&mut self, id: &str) {
        let thread = self.threads.entry(id.into()).or_default();
        thread.open = true;
        thread.loading = true;
    }

    pub fn replies_loaded(&mut self, id: &str, page: Option<CommentsPage>, append: bool) {
        let thread = self.threads.entry(id.into()).or_default();
        thread.loading = false;
        let Some(page) = page else {
            thread.open = !thread.items.is_empty();
            return;
        };
        let before = std::mem::take(&mut thread.items);
        let kept = if append { before } else { Vec::new() };
        // A reply posted from here must not show twice once its page comes.
        thread.items = distinct(kept.into_iter().chain(page.comments));
        thread.next_token = page.next_token;
        thread.next_label = page.next_label;
    }

    fn find(&mut self, id: &str) -> Option<&mut Comment> {
        self.comments
            .iter_mut()
            .chain(
                self.threads
                    .values_mut()
                    .flat_map(|thread| &mut thread.items),
            )
            .find(|comment| comment.id == id)
    }

    /// Shows the reaction at once. What to send comes back, with what to go back to if YouTube does not take it.
    pub fn react(
        &mut self,
        id: &str,
        reaction: LikeState,
    ) -> Option<Result<(String, LikeState), NoChannel>> {
        let comment = self.find(id)?;
        let before = comment.like_state;
        let target = if before == reaction {
            LikeState::None
        } else {
            reaction
        };
        let action = match (target, before) {
            (LikeState::Liked, _) => &comment.like_action,
            (LikeState::Disliked, _) => &comment.dislike_action,
            (LikeState::None, LikeState::Liked) => &comment.unlike_action,
            (LikeState::None, _) => &comment.undislike_action,
        };
        let Some(action) = action.clone() else {
            return Some(Err(NoChannel));
        };
        comment.like_state = target;
        Some(Ok((action, before)))
    }

    pub fn react_failed(&mut self, id: &str, before: LikeState) {
        if let Some(comment) = self.find(id) {
            comment.like_state = before;
        }
    }

    pub fn start_reply(&mut self, id: &str) -> Result<(), NoChannel> {
        let Some(comment) = self.find(id).map(|comment| comment.clone()) else {
            return Ok(());
        };
        if comment.reply_params.is_none() {
            return Err(NoChannel);
        }
        let inside = |thread: &&Thread| thread.items.iter().any(|reply| reply.id == id);
        let thread = if self.comments.iter().any(|comment| comment.id == id) {
            None
        } else {
            self.threads
                .iter()
                .find(|(_, thread)| inside(thread))
                .map(|(root, _)| root.clone())
        };
        self.thread = Some(thread.unwrap_or_else(|| id.to_owned()));
        self.replying_to = Some(comment);
        Ok(())
    }

    pub fn cancel_reply(&mut self) {
        self.replying_to = None;
        self.thread = None;
    }

    pub fn start_post(&mut self, text: &str) -> Option<Result<Post, NoChannel>> {
        let text = text.trim();
        if text.is_empty() || self.posting {
            return None;
        }
        let params = match &self.replying_to {
            Some(comment) => &comment.reply_params,
            None => &self.header.create_params,
        };
        let Some(params) = params.clone() else {
            return Some(Err(NoChannel));
        };
        self.posting = true;
        Some(Ok(Post {
            params,
            text: text.to_owned(),
            is_reply: self.replying_to.is_some(),
        }))
    }

    /// YouTube has it. Its answer normally carries the comment; without it, the words show as they were sent.
    pub fn posted(&mut self, comment: Option<Comment>, text: &str) {
        self.posting = false;
        let comment = comment.unwrap_or_else(|| {
            self.sent += 1;
            Comment {
                id: format!("local-{}", self.sent),
                author_avatar: self.header.user_avatar.clone(),
                text: text.to_owned(),
                ..Comment::default()
            }
        });
        let Some(root) = self.replying_to.take().and(self.thread.take()) else {
            let old = std::mem::take(&mut self.comments);
            self.comments = distinct(std::iter::once(comment).chain(old));
            return;
        };
        let known = self
            .threads
            .get(&root)
            .is_some_and(|thread| !thread.items.is_empty() || thread.next_token.is_some());
        if !known {
            // A thread never opened keeps its own token, so that the replies in it can still be read.
            let top = self.comments.iter().find(|comment| comment.id == root);
            let thread = Thread {
                next_token: top.and_then(|comment| comment.replies_token.clone()),
                next_label: top.and_then(|comment| comment.replies_label.clone()),
                ..Thread::default()
            };
            self.threads.insert(root.clone(), thread);
        }
        let thread = self.threads.entry(root).or_default();
        thread.open = true;
        let old = std::mem::take(&mut thread.items);
        thread.items = distinct(std::iter::once(comment).chain(old));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment(id: &str) -> Comment {
        Comment {
            id: id.into(),
            replies_token: Some(format!("replies of {id}")),
            like_action: Some(format!("like {id}")),
            unlike_action: Some(format!("unlike {id}")),
            reply_params: Some(format!("reply to {id}")),
            ..Comment::default()
        }
    }
    fn page(ids: &str, next: Option<&str>) -> CommentsPage {
        CommentsPage {
            comments: ids.split_whitespace().map(comment).collect(),
            next_token: next.map(Into::into),
            header: Some(CommentsHeader {
                create_params: Some("create".into()),
                ..CommentsHeader::default()
            }),
            ..CommentsPage::default()
        }
    }
    fn open(ids: &str, next: Option<&str>) -> State {
        let mut state = State::new("song".into(), true);
        state.loaded(Some(page(ids, next)));
        state
    }
    fn ids(comments: &[Comment]) -> String {
        let ids: Vec<_> = comments.iter().map(|comment| &*comment.id).collect();
        ids.join(" ")
    }

    #[test]
    fn repeated_comments_are_dropped_and_a_page_of_them_is_the_last() {
        let mut state = open("a b a", Some("2"));
        assert_eq!(ids(&state.comments), "a b");
        assert_eq!(state.start_more().as_deref(), Some("2"));
        assert_eq!(state.start_more(), None, "one page at a time");
        state.more_loaded(Some(page("b c", Some("3"))));
        assert_eq!(ids(&state.comments), "a b c");
        assert_eq!(state.start_more().as_deref(), Some("3"));
        state.more_loaded(Some(page("a c", Some("4"))));
        assert_eq!(state.next_token, None, "the comments have come round");
    }

    #[test]
    fn a_page_that_fails_waits_to_be_asked_for_again() {
        let mut state = open("a", Some("2"));
        state.start_more();
        state.more_loaded(None);
        assert!(state.more_failed && !state.loading_more);
        assert_eq!(state.start_more().as_deref(), Some("2"));
        assert!(!state.more_failed);
    }

    #[test]
    fn replies_are_read_once_and_then_only_opened_and_closed() {
        let mut state = open("a", None);
        assert_eq!(state.toggle_replies("a").as_deref(), Some("replies of a"));
        state.replies_loaded("a", Some(page("r1", Some("more"))), false);
        assert_eq!(state.toggle_replies("a"), None);
        assert!(!state.threads["a"].open);
        assert_eq!(state.toggle_replies("a"), None);
        assert_eq!(state.start_more_replies("a").as_deref(), Some("more"));
        state.replies_loaded("a", Some(page("r1 r2", None)), true);
        assert_eq!(ids(&state.threads["a"].items), "r1 r2");
        let mut failed = open("a", None);
        failed.toggle_replies("a");
        failed.replies_loaded("a", None, false);
        assert!(!failed.threads["a"].open);
    }

    #[test]
    fn a_reaction_shows_at_once_and_goes_back_when_it_is_refused() {
        let mut state = open("a", None);
        let (action, before) = state.react("a", LikeState::Liked).unwrap().unwrap();
        assert_eq!((&*action, before), ("like a", LikeState::None));
        assert_eq!(state.comments[0].like_state, LikeState::Liked);
        state.react_failed("a", before);
        assert_eq!(state.comments[0].like_state, LikeState::None);
        state.react("a", LikeState::Liked);
        let (action, _) = state.react("a", LikeState::Liked).unwrap().unwrap();
        assert_eq!(action, "unlike a");
        // No channel, no command to dislike with.
        assert_eq!(state.react("a", LikeState::Disliked), Some(Err(NoChannel)));
        assert_eq!(state.comments[0].like_state, LikeState::None);
    }

    #[test]
    fn a_reply_to_a_reply_joins_its_thread() {
        let mut state = open("a b", None);
        state.toggle_replies("a");
        state.replies_loaded("a", Some(page("r1", None)), false);
        state.start_reply("r1").unwrap();
        let post = state.start_post("  hello ").unwrap().unwrap();
        assert_eq!(post.params, "reply to r1");
        assert!(post.is_reply && post.text == "hello");
        assert_eq!(state.start_post("again"), None, "one at a time");
        state.posted(Some(comment("mine")), "hello");
        assert_eq!(ids(&state.threads["a"].items), "mine r1");
        assert!(state.replying_to.is_none() && !state.posting);
    }

    #[test]
    fn a_first_reply_leaves_the_others_in_the_thread_to_be_read() {
        let mut state = open("a", None);
        state.start_reply("a").unwrap();
        state.start_post("hi").unwrap().unwrap();
        state.posted(None, "hi");
        let thread = &state.threads["a"];
        assert_eq!(ids(&thread.items), "local-1");
        assert!(thread.open);
        assert_eq!(thread.next_token.as_deref(), Some("replies of a"));
        let post = state.start_post("top").unwrap().unwrap();
        assert!(post.params == "create" && !post.is_reply);
        state.posted(None, "top");
        assert_eq!(ids(&state.comments), "local-2 a");
    }

    #[test]
    fn signing_in_reads_the_page_again() {
        let mut state = open("a", None);
        assert!(state.is_of("song", true));
        assert!(!state.is_of("song", false) && !state.is_of("other", true));
        state.status = Status::Failed;
        assert!(!state.is_of("song", true));
    }
}

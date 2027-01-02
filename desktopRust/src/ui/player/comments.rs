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

mod state;

use self::state::{NoChannel, State, Status, Thread};
use super::{NowPlaying, close_panel};
use crate::{
    api,
    artwork::{Artwork, Picture},
    components::{
        comment::{CommentBox, CommentLink, CommentRow, CommentsHeader, CommentsNotice, Reaction},
        dialog::{AlertDialog, DialogAction},
        pad_inline,
        scrollbar::Scrollbar,
        sheet::Sheet,
    },
    models::comments::{Comment, CommentsPage, LikeState},
    t,
    theme::{self, Theme},
    ui::{
        menus::Act,
        nav::{self, Route},
        session,
    },
};
use anyhow::Result;
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::{cell::Cell, collections::HashMap, future::Future, rc::Rc};

const GUTTER: f32 = 20.;

/// YouTube's comments of the song playing. It opens half way and drags up to full height, with the box to write in
/// at the bottom of whatever part of it shows.
///
/// Reading needs no account. Writing needs YouTube: signed out, every way of it asks to log in instead.
pub(crate) struct CommentsSheet {
    open: bool,
    asking: bool,
    expand: Rc<Cell<bool>>,
    talk: Entity<Talk>,
}

impl CommentsSheet {
    pub(super) fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        let sheet = cx.weak_entity();
        let expand = Rc::<Cell<bool>>::default();
        Self {
            open: false,
            asking: false,
            talk: cx.new(|cx| Talk::new(now, sheet, expand.clone(), cx)),
            expand,
        }
    }

    pub(super) fn show(&mut self, draft: SharedString, cx: &mut Context<Self>) {
        let shown = self.talk.update(cx, |talk, cx| talk.opened(draft, cx));
        self.open = shown;
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.asking = false;
        self.talk.update(cx, |talk, _| talk.open = false);
        cx.notify();
    }

    fn ask(&mut self, asking: bool, cx: &mut Context<Self>) {
        self.asking = asking;
        cx.notify();
    }

    fn log_in(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        close_panel(cx);
        nav::open(Route::Login, cx);
    }
}

impl Render for CommentsSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let talk = self.talk.clone();
        let on = |act: fn(&mut Self, &mut Context<Self>)| {
            let sheet = cx.weak_entity();
            move |_: &mut Window, cx: &mut App| {
                let _ = sheet.update(cx, act);
            }
        };
        let dialog = AlertDialog::new("comments-log-in-dialog", t!(log_in))
            .open(self.open && self.asking)
            .text(t!(comments_log_in_message))
            .on_dismiss(on(|sheet, cx| sheet.ask(false, cx)))
            .action(DialogAction::new(
                t!(cancel),
                on(|sheet, cx| sheet.ask(false, cx)),
            ))
            .action(DialogAction::new(t!(go_to_log_in_page), on(Self::log_in)));
        let sheet = Sheet::new("comments-sheet")
            .half_open()
            .rows(self.talk.read(cx).list.clone())
            .expand(self.expand.clone())
            .label(t!(comments))
            .open(self.open)
            .on_dismiss(on(Self::close))
            .child(move || talk.clone());
        theme::scoped(
            Theme::current(cx).force_dark(),
            div().child(sheet).child(theme::scoped(
                Theme::current(cx).force_dark().sheet(),
                dialog,
            )),
        )
    }
}

struct Talk {
    now: Entity<NowPlaying>,
    sheet: WeakEntity<CommentsSheet>,
    expand: Rc<Cell<bool>>,
    open: bool,
    state: State,
    draft: SharedString,
    list: ListState,
    /// What the list was last told of: how many comments, and the first of them.
    listed: (usize, Option<String>),
    page: Option<Task<()>>,
    more: Option<Task<()>>,
    threads: HashMap<String, Task<()>>,
    reactions: HashMap<String, Task<()>>,
    post: Option<Task<()>>,
    _changes: Subscription,
}

impl Talk {
    fn new(
        now: Entity<NowPlaying>,
        sheet: WeakEntity<CommentsSheet>,
        expand: Rc<Cell<bool>>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            // The sheet follows the song: skipping while it is open reads the new one's comments.
            _changes: cx.observe(&now, |this, _, cx| {
                if this.open {
                    this.follow(cx);
                }
            }),
            now,
            sheet,
            expand,
            open: false,
            state: State::default(),
            draft: SharedString::default(),
            list: ListState::new(1, ListAlignment::Top, px(300.)),
            listed: (0, None),
            page: None,
            more: None,
            threads: HashMap::new(),
            reactions: HashMap::new(),
            post: None,
        }
    }

    /// False when nothing plays: there is nothing to show then.
    fn opened(&mut self, draft: SharedString, cx: &mut Context<Self>) -> bool {
        self.open = self.now.read(cx).player.video_id.is_some();
        if self.open {
            self.follow(cx);
            self.draft = draft;
            self.list.scroll_to(ListOffset::default());
        }
        self.open
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let signed_in = now.session.signed_in;
        if let Some(id) = now.player.video_id.clone()
            && !self.state.is_of(&id, signed_in)
        {
            self.load(id, signed_in, cx);
        }
    }

    fn load(&mut self, id: String, signed_in: bool, cx: &mut Context<Self>) {
        // Text typed for one song must not be sent to the next one.
        if self.state.video_id.as_ref() != Some(&id) {
            self.draft = SharedString::default();
        }
        self.more = None;
        self.threads.clear();
        self.reactions.clear();
        self.post = None;
        self.state = State::new(id.clone(), signed_in);
        self.list.scroll_to(ListOffset::default());
        let Some(client) = session::client(cx) else {
            self.state.status = Status::Failed;
            return cx.notify();
        };
        let request = api::player::comments(&client, &id);
        self.page = Some(Self::ask(request, cx, |this, answer, _| match answer {
            Ok(comments) => this.state.loaded(comments.page),
            Err(_) => this.state.status = Status::Failed,
        }));
        cx.notify();
    }

    /// Runs a request and hands its answer over, and draws whatever has come of it.
    fn ask<T: 'static>(
        request: impl Future<Output = Result<T>> + 'static,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Result<T>, &mut Context<Self>) + 'static,
    ) -> Task<()> {
        cx.spawn(async move |weak, cx| {
            let answer = request.await;
            let _ = weak.update(cx, |this, cx| {
                done(this, answer, cx);
                cx.notify();
            });
        })
    }

    fn page_of(
        token: &str,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Option<CommentsPage>, &mut Context<Self>) + 'static,
    ) -> Option<Task<()>> {
        let request = api::player::comments_page(&session::client(cx)?, token);
        Some(Self::ask(request, cx, |this, answer, cx| {
            done(this, answer.ok(), cx);
        }))
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.video_id.clone() {
            self.load(id, self.state.signed_in, cx);
        }
    }

    fn load_more(&mut self, cx: &mut Context<Self>) {
        if let Some(token) = self.state.start_more() {
            self.more = Self::page_of(&token, cx, |this, page, _| this.state.more_loaded(page));
        }
    }

    fn toggle_replies(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(token) = self.state.toggle_replies(id) {
            self.load_replies(id, &token, false, cx);
        }
        cx.notify();
    }

    fn more_replies(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(token) = self.state.start_more_replies(id) {
            self.load_replies(id, &token, true, cx);
        }
        cx.notify();
    }

    fn load_replies(&mut self, id: &str, token: &str, append: bool, cx: &mut Context<Self>) {
        let root = id.to_owned();
        let task = Self::page_of(token, cx, move |this, page, cx| {
            if page.is_none() {
                session::toast(t!(comments_load_error), cx);
            }
            this.state.replies_loaded(&root, page, append);
        });
        if let Some(task) = task {
            self.threads.insert(id.into(), task);
        }
    }

    /// Signed out, every way of writing asks to log in first.
    fn may_write(&self, cx: &mut Context<Self>) -> bool {
        let signed_in = self.now.read(cx).session.signed_in;
        if !signed_in {
            let _ = self.sheet.update(cx, |sheet, cx| sheet.ask(true, cx));
        }
        signed_in
    }

    fn react(&mut self, id: &str, reaction: LikeState, cx: &mut Context<Self>) {
        if !self.may_write(cx) || self.reactions.contains_key(id) {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        match self.state.react(id, reaction) {
            None => {}
            // Signed in without a channel, YouTube gives nothing to send.
            Some(Err(NoChannel)) => session::toast(t!(comments_need_channel), cx),
            Some(Ok((action, before))) => {
                let request = api::player::comment_action(&client, &action);
                let comment = id.to_owned();
                let task = Self::ask(request, cx, move |this, answer, cx| {
                    this.reactions.remove(&comment);
                    if answer.is_err() {
                        this.state.react_failed(&comment, before);
                        session::toast(t!(error), cx);
                    }
                });
                self.reactions.insert(id.into(), task);
            }
        }
        cx.notify();
    }

    fn reply(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.may_write(cx) && self.state.start_reply(id) == Err(NoChannel) {
            session::toast(t!(comments_need_channel), cx);
        }
        cx.notify();
    }

    fn post(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        match self.state.start_post(&self.draft) {
            None => {}
            Some(Err(NoChannel)) => session::toast(t!(comments_need_channel), cx),
            Some(Ok(post)) => {
                let text = post.text;
                let request =
                    api::player::post_comment(&client, &post.params, &text, post.is_reply);
                self.post = Some(Self::ask(request, cx, move |this, answer, cx| {
                    match answer {
                        Ok(posted) => {
                            this.state.posted(posted.comment, &text);
                            this.draft = SharedString::default();
                        }
                        // The words stay in the box.
                        Err(_) => {
                            this.state.posting = false;
                            session::toast(t!(comment_post_error), cx);
                        }
                    }
                }));
            }
        }
        cx.notify();
    }

    fn row(
        &self,
        comment: &Comment,
        reply: bool,
        width: f32,
        cx: &mut Context<Self>,
    ) -> CommentRow {
        let art = session::artwork(cx);
        let id = &comment.id;
        let on = |act: fn(&mut Self, &str, &mut Context<Self>)| -> Act {
            let (talk, id) = (cx.weak_entity(), id.clone());
            Rc::new(move |_, cx| {
                let _ = talk.update(cx, |talk, cx| act(talk, &id, cx));
            })
        };
        let now = self.now.clone();
        let liked = comment.like_state == LikeState::Liked;
        CommentRow {
            id: ElementId::Name(format!("comment-{id}").into()),
            reply,
            width,
            avatar: comment
                .author_avatar
                .clone()
                .map_or(Picture::None, |url| Picture::Remote(art, url.into())),
            author: comment.author.clone().into(),
            verified: comment.is_verified,
            time: comment.published_time.clone().into(),
            text: comment.text.clone().into(),
            reaction: match comment.like_state {
                LikeState::None => Reaction::None,
                LikeState::Liked => Reaction::Liked,
                LikeState::Disliked => Reaction::Disliked,
            },
            likes: if liked {
                comment.like_count_liked.clone()
            } else {
                comment.like_count.clone()
            }
            .into(),
            hearted: comment.is_hearted,
            on_time: Rc::new(move |written, _, cx| {
                now.update(cx, |now, cx| now.seek_to_time(written, cx));
            }),
            on_url: Rc::new(|url, _, cx| cx.open_url(url)),
            on_like: on(|talk, id, cx| talk.react(id, LikeState::Liked, cx)),
            on_dislike: on(|talk, id, cx| talk.react(id, LikeState::Disliked, cx)),
            on_reply: on(Self::reply),
            footer: Vec::new(),
        }
    }

    /// A comment with the replies under it that are open.
    fn comment(&self, comment: &Comment, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let id = &comment.id;
        let talk = cx.weak_entity();
        let link = |name: &str, label: &str, act: fn(&mut Self, &str, &mut Context<Self>)| {
            let (talk, root) = (talk.clone(), id.clone());
            CommentLink::new(
                ElementId::Name(format!("{name}-{id}").into()),
                label.to_owned(),
                move |_, cx| {
                    let _ = talk.update(cx, |talk, cx| act(talk, &root, cx));
                },
            )
        };
        let mut footer = Vec::new();
        if let Some(label) = &comment.replies_label {
            let link = link("replies", label, Self::toggle_replies);
            footer.push(div().pt(px(8.)).child(link).into_any_element());
        }
        let inner = width - 36. - 12.;
        let thread = self.state.threads.get(id).filter(|thread| thread.open);
        if let Some(Thread {
            items,
            loading,
            next_token,
            next_label,
            ..
        }) = thread
        {
            for reply in items {
                let row = self.row(reply, true, inner, cx);
                footer.push(div().pt(px(10.)).child(row).into_any_element());
            }
            if *loading {
                footer.push(CommentsNotice::Replies.into_any_element());
            } else if let Some(label) = next_label.as_ref().filter(|_| next_token.is_some()) {
                let rtl = LayoutDirection::global(cx).is_rtl();
                let link = link("more-replies", label, Self::more_replies);
                let link = pad_inline(div(), 34., 0., rtl).pt(px(8.)).child(link);
                footer.push(link.into_any_element());
            }
        }
        CommentRow {
            footer,
            ..self.row(comment, false, width, cx)
        }
        .into_any_element()
    }

    fn list_row(&mut self, index: usize, width: f32, cx: &mut Context<Self>) -> AnyElement {
        if let Some(comment) = self.state.comments.get(index).cloned() {
            return div()
                .px(px(GUTTER))
                .py(px(10.))
                .child(self.comment(&comment, width - 2. * GUTTER, cx))
                .into_any_element();
        }
        if self.state.more_failed {
            let talk = cx.weak_entity();
            return CommentsNotice::MoreFailed(Rc::new(move |_, cx| {
                let _ = talk.update(cx, |talk, cx| {
                    talk.load_more(cx);
                    cx.notify();
                });
            }))
            .into_any_element();
        }
        if self.state.next_token.is_some() {
            return CommentsNotice::More.into_any_element();
        }
        div().h(px(24.)).into_any_element()
    }

    fn body(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let talk = cx.weak_entity();
        match self.state.status {
            Status::Loading => CommentsNotice::Loading.into_any_element(),
            Status::TurnedOff => CommentsNotice::TurnedOff.into_any_element(),
            Status::Failed => CommentsNotice::Failed(Rc::new(move |_, cx| {
                let _ = talk.update(cx, Self::retry);
            }))
            .into_any_element(),
            Status::Loaded => {
                self.count_rows();
                div()
                    .size_full()
                    .relative()
                    .child(
                        list(self.list.clone(), move |index, _, cx| {
                            talk.update(cx, |talk, cx| talk.list_row(index, width, cx))
                                .unwrap_or_else(|_| Empty.into_any_element())
                        })
                        .size_full(),
                    )
                    .child(Scrollbar::vertical("comments-scrollbar", self.list.clone()))
                    .into_any_element()
            }
        }
    }

    /// Tells the list of the comments that have come, without moving it from the ones being read.
    fn count_rows(&mut self) {
        let first = self
            .state
            .comments
            .first()
            .map(|comment| comment.id.clone());
        let now = (self.state.comments.len(), first);
        if now == self.listed {
            return;
        }
        let before = std::mem::replace(&mut self.listed, now);
        let (old, new) = (before.0, self.listed.0);
        if before.1 == self.listed.1 && new > old {
            self.list.splice(old..old, new - old);
        } else if new == old + 1 && old > 0 {
            self.list.splice(0..0, 1);
        } else {
            // Other comments altogether, read from the first one.
            self.list.splice(0..old, new);
            self.list.scroll_to(ListOffset::default());
        }
    }

    /// Asks for the next page as the list nears its end.
    fn watch_end(&mut self, window: &Window, cx: &mut Context<Self>) {
        let total = self.state.comments.len() + 1;
        let wanted = self.state.status == Status::Loaded
            && !self.state.more_failed
            && !self.state.loading_more
            && self.state.next_token.is_some();
        if !wanted {
            return;
        }
        let bottom = self.list.viewport_bounds().bottom();
        let near = self
            .list
            .bounds_for_item(total.saturating_sub(4))
            .is_some_and(|row| row.top() < bottom);
        if near || total <= 4 {
            cx.defer_in(window, |talk, _, cx| {
                talk.load_more(cx);
                cx.notify();
            });
        }
    }
}

impl Render for Talk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        self.watch_end(window, cx);
        // As wide as the list came out last; before it has, as wide as it is going to be.
        let width = match f32::from(self.list.viewport_bounds().size.width) {
            0. => Sheet::content_width(window.viewport_size().width.into(), cx),
            width => width,
        };
        let loaded = self.state.status == Status::Loaded;
        let count = self.state.header.count.clone().filter(|_| loaded);
        let sheet = self.sheet.clone();
        let header = CommentsHeader::new(count, move |_, cx| {
            let _ = sheet.update(cx, CommentsSheet::close);
        });
        let on = |act: fn(&mut Self, &mut Context<Self>)| -> Act {
            let talk = cx.weak_entity();
            Rc::new(move |_, cx| {
                let _ = talk.update(cx, act);
            })
        };
        let replying = self.state.replying_to.as_ref();
        let placeholder = replying
            .and_then(|comment| comment.reply_placeholder.clone())
            .or_else(|| self.state.header.placeholder.clone())
            .unwrap_or_default();
        let typed = cx.weak_entity();
        // Nothing to write into until the comments are in: loading, failed, or turned off.
        let field = loaded.then(|| CommentBox {
            signed_in: self.now.read(cx).session.signed_in,
            avatar: self
                .state
                .header
                .user_avatar
                .clone()
                .map_or(Picture::None, |url| Picture::Remote(art, url.into())),
            draft: self.draft.clone(),
            placeholder: placeholder.into(),
            replying_to: replying.map(|comment| comment.author.clone().into()),
            posting: self.state.posting,
            on_type: Rc::new(move |text, _, cx| {
                let _ = typed.update(cx, |talk, cx| {
                    talk.draft = text;
                    cx.notify();
                });
            }),
            on_focus: on(|talk, cx| {
                talk.expand.set(true);
                cx.notify();
            }),
            on_cancel_reply: on(|talk, cx| {
                talk.state.cancel_reply();
                cx.notify();
            }),
            on_post: on(Self::post),
            on_log_in: on(|talk, cx| {
                talk.may_write(cx);
            }),
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h_0().child(self.body(width, cx)))
            .children(field)
    }
}

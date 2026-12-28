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

//! What is written in the search field and where that leads. The field stands in the bar over the window, on whatever
//! page is open, so there is one of it for the app; the page shows what comes of it.

use super::{
    data::{SearchData, kept},
    link::{Link, link},
};
use crate::{
    api,
    components::text_field::SearchBar,
    t,
    ui::{
        home::links,
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{
    base::input::{InputEvent, InputState},
    prelude::*,
    *,
};

pub(crate) struct Field {
    data: Entity<SearchData>,
    pub(super) editor: Entity<InputState>,
    /// Whether what stands under the field is about what is being written: it goes once a search is on its way.
    pub(super) writing: bool,
    /// Pressed on another page, it opens the search as it rests: the moods to browse, or what was found last.
    arriving: bool,
    opening: Option<Task<()>>,
    _written: Subscription,
}

struct Shared(Entity<Field>);
impl Global for Shared {}

pub(crate) fn field(window: &mut Window, cx: &mut App) -> Entity<Field> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let field = cx.new(|cx| Field::new(window, cx));
    cx.set_global(Shared(field.clone()));
    field
}

impl Field {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| InputState::new(window, cx));
        Self {
            data: kept(cx),
            _written: cx.subscribe_in(&editor, window, Self::written),
            editor,
            writing: false,
            arriving: false,
            opening: None,
        }
    }

    fn written(
        &mut self,
        editor: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                self.writing = true;
                self.show(window, cx);
                self.suggest(cx);
            }
            // Off the search it changes nothing: a dialog that closes over another page gives the focus back too.
            InputEvent::Focus => {
                let arriving = std::mem::take(&mut self.arriving);
                self.writing |= !arriving && nav::current(cx) == Route::Search;
            }
            InputEvent::Blur => {}
            InputEvent::PressEnter { .. } => {
                let text = editor.read(cx).value();
                self.submit(&text, window, cx);
            }
        }
        cx.notify();
    }

    fn pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.arriving = nav::current(cx) != Route::Search;
        self.writing = !self.arriving;
        self.show(window, cx);
    }

    /// What comes of the field is on the page of the search, whatever page is open.
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if nav::current(cx) != Route::Search {
            nav::to_tab(Route::Search, cx);
            // A page that comes to the front takes the focus from everything.
            let editor = self.editor.clone();
            window.defer(cx, move |window, cx| {
                editor.update(cx, |editor, cx| editor.focus(window, cx));
            });
        }
        cx.notify();
    }

    fn suggest(&mut self, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).value();
        if !text.is_empty() {
            self.data.update(cx, |data, cx| data.suggest(&text, cx));
        }
    }

    fn submit(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        match link(text) {
            Some(link) => {
                window.blur(cx);
                self.open(link, cx);
            }
            None if !text.is_empty() => self.search(text, window, cx),
            None => {}
        }
    }

    fn open(&mut self, link: Link, cx: &mut Context<Self>) {
        links::follow_newer(cx);
        let id = match link {
            Link::Song(id) => id,
            Link::Page(route) => return nav::open(route, cx),
            Link::List(id) => return links::open_list(&id, cx),
            Link::Unsupported => return session::toast(t!(this_link_is_not_supported), cx),
        };
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let opened = api::search::open_link(&client, &id);
        self.opening = Some(cx.spawn(async move |_, cx| {
            if let Err(error) = opened.await {
                cx.update(|cx| session::toast(format!("{}: {error}", t!(error)), cx));
            }
        }));
    }

    fn put(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            if editor.value() != text {
                editor.set_value(text.to_owned(), window, cx);
            }
        });
    }

    /// Looks `query` up, and remembers it.
    pub(super) fn search(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.put(query, window, cx);
        window.blur(cx);
        self.writing = false;
        if nav::current(cx) != Route::Search {
            nav::to_tab(Route::Search, cx);
        }
        self.data.update(cx, |data, cx| {
            data.remember(query, cx);
            data.search(query, cx);
        });
        cx.notify();
    }

    /// Goes on writing from `query` (the arrow at the end of a row).
    pub(super) fn write_on(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        let same = self.editor.read(cx).value() == query;
        self.put(query, window, cx);
        self.editor
            .update(cx, |editor, cx| editor.focus(window, cx));
        self.writing = true;
        if !same {
            self.suggest(cx);
        }
        cx.notify();
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.writing = false;
        window.blur(cx);
        cx.notify();
    }

    /// The field itself, for the bar.
    pub(crate) fn bar(&self, window: &Window, cx: &mut Context<Self>) -> SearchBar {
        let act = |act: fn(&mut Self, &mut Window, &mut Context<Self>), cx: &Context<Self>| {
            let weak = cx.weak_entity();
            move |window: &mut Window, cx: &mut App| {
                let _ = weak.update(cx, |field, cx| act(field, window, cx));
            }
        };
        let editor = self.editor.read(cx);
        let written = !editor.value().is_empty();
        let focused = editor.focus_handle(cx).is_focused(window);
        let bar = SearchBar::new(
            "search-field",
            &self.editor,
            vec![t!(what_do_you_want_to_listen_to).into()],
        )
        .on_press(act(Self::pressed, cx))
        .on_clear(act(
            |field, window, cx| {
                field.put("", window, cx);
                field.stop(window, cx);
            },
            cx,
        ))
        .on_browse(act(
            |field, window, cx| {
                field.stop(window, cx);
                nav::to_tab(Route::Search, cx);
            },
            cx,
        ));
        if self.writing && (focused || written) && nav::current(cx) == Route::Search {
            bar.on_back(act(Self::stop, cx))
        } else {
            bar
        }
    }
}

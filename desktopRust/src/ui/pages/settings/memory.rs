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

//! What the agent remembers about the user, each to be taken away by itself or all at once (AgentMemoryScreen.kt).

use super::{
    alert::Alert,
    frame::{Frame, Page, end_of_page},
    rows::Rows,
};
use crate::{
    api,
    components::{
        button::{Button, ButtonKind},
        effect_controls::caption,
        icon_button::IconButton,
        setting::{SettingGroup, SettingItem},
    },
    i18n::figures,
    icons::Icon,
    models::settings::Memory as Remembered,
    t,
    theme::Theme,
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

/// The bar with what the page is about, the two kinds, and the end of the page.
const ITEMS: usize = 4;

pub struct Memory {
    frame: Frame,
}

impl Page for Memory {
    fn frame(&mut self) -> &mut Frame {
        &mut self.frame
    }
    fn changed(&mut self, _: &mut Context<Self>) {
        self.frame.scroll.remeasure();
    }
}

impl Memory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            frame: Frame::new("agent-memory", || t!(agent_memory), ITEMS, cx),
        }
    }

    fn top(&self, rows: &Rows, cx: &App) -> Div {
        let empty = rows.settings.memories.is_empty();
        let store = rows.store.clone();
        let clear = Button::new("agent-memory-clear", t!(agent_memory_clear))
            .kind(ButtonKind::Text)
            .color(Theme::current(cx).scheme.on_surface)
            .on_click(rows.asks(move |_| {
                let store = store.clone();
                Alert::question(
                    t!(agent_memory_clear_question),
                    t!(agent_memory_clear_text),
                    t!(agent_memory_clear),
                    move |_, cx| {
                        store.update(cx, |store, cx| store.write(api::agent::forget_all, cx));
                    },
                )
            }));
        let about = if empty {
            t!(agent_memory_empty)
        } else {
            t!(agent_memory_summary)
        };
        div().w_full().child(self.frame.bar()).child(
            div()
                .px(px(8.))
                .py(px(4.))
                .flex()
                .items_center()
                .when(LayoutDirection::global(cx).is_rtl(), |row| {
                    row.flex_row_reverse()
                })
                .child(div().flex_1().min_w_0().child(caption(about, cx)))
                .children((!empty).then_some(clear)),
        )
    }
}

fn group(rows: &Rows, title: &'static str, kind: &str) -> Option<SettingGroup> {
    let some = rows.settings.memories.iter().filter(|it| it.kind == kind);
    let mut group = None;
    for memory in some {
        let so_far = group.unwrap_or_else(|| rows.group(title));
        group = Some(so_far.row(row(rows, memory)));
    }
    group
}

fn row(rows: &Rows, memory: &Remembered) -> SettingItem {
    let (id, store) = (memory.id, rows.store.clone());
    let day = jiff::Timestamp::from_millisecond(memory.created_at).map_or_else(
        |_| String::new(),
        |at| figures::day_short(at.to_zoned_datetime(jiff::tz::TimeZone::system()).date()),
    );
    let forget = IconButton::new(
        ("agent-forget", id as u64),
        Icon::Close,
        t!(agent_memory_forget),
    )
    .icon_size(20.)
    .on_click(move |_, _, cx| {
        store.update(cx, |store, cx| {
            store.write(move |client| api::agent::forget(client, id), cx);
        });
    });
    SettingItem::new(
        SharedString::from(format!("agent-memory-{id}")),
        memory.text.clone(),
        day,
    )
    .trailing(forget)
}

impl Render for Memory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self
            .frame
            .rows(WeakEntity::new_invalid(), SharedString::default(), window);
        let pinned = self.frame.scroll.logical_scroll_top().item_ix > 0;
        let page = cx.entity();
        self.frame.show(
            pinned,
            None,
            move |index, _, cx| {
                let kind = |title, kind| {
                    group(&rows, title, kind)
                        .map_or_else(|| div().into_any_element(), IntoElement::into_any_element)
                };
                match index {
                    0 => page.read(cx).top(&rows, cx).into_any_element(),
                    1 => kind(t!(agent_memory_likes), "likes"),
                    2 => kind(t!(agent_memory_asked), "asked"),
                    _ => end_of_page().into_any_element(),
                }
            },
            [],
            cx,
        )
    }
}

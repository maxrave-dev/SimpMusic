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

//! The app's log on disk, read back for a person (AppLogScreen.kt). Nothing here holds the log while the page is
//! away: the files are the log, and the page only follows them while it is in front.

mod tail;

use super::{end_of_page, scrollbar};
use crate::{
    api::{self, duties::LogFiles},
    components::{
        Act, Anchor,
        app_log::{EmptyLog, ErrorCard, FollowButton, LogMeta, LogRow, LogTabs},
        chip::Chip,
        icon_button::IconButton,
        text_field::SearchField,
        top_bar::TopBar,
    },
    icons::Icon,
    t,
    theme::Theme,
    ui::{nav, session, share},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::{
    collections::HashSet,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};
use tail::{Line, Tail, clock, export, export_name, rank};

const POLL: Duration = Duration::from_secs(1);
/// The live view never holds more than this; the export always takes the whole files.
const SHOWN_LINES: usize = 5_000;
/// From here on the search, the levels and a line's parts stand side by side.
const WIDE: f32 = 840.;

type Lines = Rc<Vec<Arc<Line>>>;

pub struct AppLog {
    measure: Anchor,
    files: LogFiles,
    /// The whole log and the errors. A look at the files that was given up may still be under way.
    tails: Option<Arc<Mutex<[Tail; 2]>>>,
    app: Vec<Arc<Line>>,
    errors: Vec<Arc<Line>>,
    /// What passes the filters, the errors newest first.
    shown: Lines,
    shown_errors: Lines,
    error_count: usize,
    errors_only: bool,
    level: char,
    query: SharedString,
    paused: bool,
    /// Clearing hides what came before instead of deleting it: the writer keeps the file open.
    cleared: i64,
    /// Keeps the newest line in view as lines come. Scrolling up turns it off and reaching the end turns it on.
    follow: bool,
    expanded: HashSet<u64>,
    list: ListState,
    error_list: ListState,
    look: Option<Task<()>>,
    export: Option<Task<()>>,
    _nav: Option<Subscription>,
}

impl AppLog {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::watch);
        let list = ListState::new(1, ListAlignment::Top, px(200.));
        let page = cx.weak_entity();
        // Only a person scrolling gets here, not the jumps that keep the end in view.
        list.set_scroll_handler(move |_, _, cx| {
            let page = page.clone();
            // The list is still being scrolled while it tells.
            cx.defer(move |cx| {
                let _ = page.update(cx, |page, cx| {
                    let follow = ends_in_view(&page.list);
                    if std::mem::replace(&mut page.follow, follow) != follow {
                        cx.notify();
                    }
                });
            });
        });
        let mut page = Self {
            measure: Anchor::default(),
            files: LogFiles::default(),
            tails: None,
            app: Vec::new(),
            errors: Vec::new(),
            shown: Rc::default(),
            shown_errors: Rc::default(),
            error_count: 0,
            errors_only: false,
            level: 'I',
            query: SharedString::default(),
            paused: false,
            cleared: 0,
            follow: true,
            expanded: HashSet::new(),
            list,
            error_list: ListState::new(1, ListAlignment::Top, px(200.)),
            look: None,
            export: None,
            _nav: nav::on_change(cx, Self::watch),
        };
        page.look(cx);
        page
    }

    /// Follows the files while the page is in front and nobody paused it.
    fn watch(&mut self, cx: &mut Context<Self>) {
        if self.paused || !nav::is_current(cx.entity_id(), cx) {
            self.look = None;
        } else if self.look.is_none() {
            self.look(cx);
        }
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        self.look = Some(cx.spawn(async move |page, cx| {
            let mut told = false;
            while page
                .read_with(cx, |page, _| page.tails.is_none())
                .unwrap_or(false)
            {
                // A server that was started again has another client.
                if let Some(client) = cx.update(|cx| session::client(cx)) {
                    match api::duties::log_files(&client).await {
                        Ok(files) => {
                            let _ = page.update(cx, |page, _| page.follow_files(files));
                            break;
                        }
                        Err(error) => {
                            if !std::mem::replace(&mut told, true) {
                                cx.update(|cx| session::fail(error, cx));
                            }
                        }
                    }
                }
                cx.background_executor().timer(POLL).await;
            }
            while let Ok(Some(tails)) = page.read_with(cx, |page, _| page.tails.clone()) {
                let looked = cx.background_executor().spawn(async move {
                    let mut tails = tails.lock().unwrap();
                    tails
                        .each_mut()
                        .map(|tail| tail.poll().then(|| tail.lines.clone()))
                });
                let [app, errors] = looked.await;
                let read = page.update(cx, |page, cx| page.read(app, errors, cx));
                if read.is_err() {
                    return;
                }
                cx.background_executor().timer(POLL).await;
            }
        }));
    }

    fn follow_files(&mut self, files: LogFiles) {
        self.tails = Some(Arc::new(Mutex::new([
            Tail::new(files.app.clone(), SHOWN_LINES),
            Tail::new(files.error.clone(), usize::MAX),
        ])));
        self.files = files;
    }

    fn read(
        &mut self,
        app: Option<Vec<Arc<Line>>>,
        errors: Option<Vec<Arc<Line>>>,
        cx: &mut Context<Self>,
    ) {
        if app.is_none() && errors.is_none() {
            return;
        }
        self.app = app.unwrap_or_else(|| std::mem::take(&mut self.app));
        self.errors = errors.unwrap_or_else(|| std::mem::take(&mut self.errors));
        self.sift(cx);
    }

    /// Puts what passes the filters in the two lists.
    fn sift(&mut self, cx: &mut Context<Self>) {
        let floor = rank(self.level);
        let passes = |line: &&Arc<Line>| line.time > self.cleared && line.matches(&self.query);
        let shown: Vec<_> = self
            .app
            .iter()
            .filter(|line| rank(line.level) >= floor)
            .filter(passes)
            .cloned()
            .collect();
        let errors: Vec<_> = self.errors.iter().rev().filter(passes).cloned().collect();
        relist(&self.list, &self.shown, &shown);
        relist(&self.error_list, &self.shown_errors, &errors);
        self.shown = Rc::new(shown);
        self.shown_errors = Rc::new(errors);
        let cleared = self.cleared;
        self.error_count = self
            .errors
            .iter()
            .filter(|line| line.time > cleared)
            .count();
        self.keep_to_the_end();
        cx.notify();
    }

    fn keep_to_the_end(&self) {
        if self.follow {
            // What stands after the last line is the end of the page, so this is the very bottom.
            self.list.scroll_to(ListOffset {
                item_ix: self.shown.len(),
                offset_in_item: px(0.),
            });
        }
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.cleared = jiff::Timestamp::now().as_millisecond();
        self.sift(cx);
    }

    fn pause(&mut self, cx: &mut Context<Self>) {
        self.paused = !self.paused;
        self.watch(cx);
        cx.notify();
    }

    /// Reads the files again from the top.
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.cleared = 0;
        self.paused = false;
        self.follow = true;
        self.look = None;
        self.tails = None;
        self.watch(cx);
        self.sift(cx);
    }

    fn toggle_follow(&mut self, cx: &mut Context<Self>) {
        self.follow = !self.follow;
        self.keep_to_the_end();
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let files = self.files.clone();
        let make = move || {
            let version = env!("SIMPMUSIC_VERSION");
            Ok(export(&files.app, &files.error, version, &files.os).into_bytes())
        };
        let saved = share::save(export_name(&jiff::ZonedDateTime::now()), make, cx);
        self.export = Some(cx.spawn(async move |_, cx| {
            if !saved.await {
                cx.update(|cx| session::toast(t!(log_export_failed), cx));
            }
        }));
    }

    fn act(cx: &Context<Self>, act: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Act {
        let page = cx.weak_entity();
        Rc::new(move |_, cx| {
            let _ = page.update(cx, |page, cx| act(page, cx));
        })
    }

    /// Android Studio's Logcat toolbar, in its order: clear, pause, restart, to the end.
    fn bar(&self, cx: &Context<Self>) -> TopBar {
        let ink = Theme::current(cx).scheme.on_surface;
        let button = |id, symbol, label, act: fn(&mut Self, &mut Context<Self>)| {
            let act = Self::act(cx, act);
            IconButton::new(id, symbol, label)
                .color(ink)
                .on_click(move |_, window, cx| act(window, cx))
        };
        let (symbol, label) = if self.paused {
            (Icon::PlayArrow, "Resume")
        } else {
            (Icon::Pause, "Pause")
        };
        TopBar::new("log-bar", t!(app_log))
            .back(|_, _, cx| nav::back(cx))
            .action(button("log-clear", Icon::Delete, t!(clear), Self::clear))
            .action(button("log-pause", symbol, label, Self::pause))
            .action(button(
                "log-restart",
                Icon::RestartAlt,
                "Restart",
                Self::restart,
            ))
            .action(FollowButton {
                on: self.follow,
                toggle: Self::act(cx, Self::toggle_follow),
            })
            .action(button(
                "log-export",
                Icon::Download,
                t!(download),
                Self::save,
            ))
    }

    fn levels(&self, cx: &Context<Self>) -> Vec<Chip> {
        [
            ('I', t!(log_level_info)),
            ('W', t!(log_level_warn)),
            ('E', t!(error)),
        ]
        .into_iter()
        .map(|(level, label)| {
            let page = cx.weak_entity();
            Chip::new(("log-level", level as usize), label)
                .selected(self.level == level)
                .on_click(move |_, _, cx| {
                    let _ = page.update(cx, |page, cx| {
                        page.level = level;
                        page.sift(cx);
                    });
                })
        })
        .collect()
    }

    fn filters(&self, wide: bool, cx: &Context<Self>) -> Div {
        let row = || {
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .when(LayoutDirection::global(cx).is_rtl(), |row| {
                    row.flex_row_reverse()
                })
        };
        let page = cx.weak_entity();
        let search = SearchField::new("log-search", self.query.clone(), t!(log_search_hint))
            .width(if wide { 360. } else { f32::INFINITY })
            .on_change(move |query, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    page.query = query;
                    page.sift(cx);
                });
            });
        let meta = LogMeta {
            paused: self.paused,
            lines: self.shown.len(),
        };
        if wide {
            return row()
                .px(px(20.))
                .pt(px(14.))
                .pb(px(8.))
                .child(div().w(px(360.)).flex_shrink_0().child(search))
                .when(!self.errors_only, |row| {
                    row.children(self.levels(cx))
                        .child(div().flex_1())
                        .child(meta)
                });
        }
        let filters = div()
            .w_full()
            .child(div().w_full().px(px(16.)).pt(px(12.)).child(search));
        if self.errors_only {
            return filters;
        }
        filters
            .child(row().px(px(16.)).pt(px(12.)).children(self.levels(cx)))
            .child(row().px(px(16.)).pt(px(8.)).pb(px(4.)).child(meta))
    }

    fn lines(&self, wide: bool) -> AnyElement {
        let lines = self.shown.clone();
        let rows = list(self.list.clone(), move |index, _, _| {
            let Some(line) = lines.get(index) else {
                return div().pb(px(16.)).child(end_of_page()).into_any_element();
            };
            LogRow {
                id: line.id,
                clock: clock(line.time),
                level: line.level,
                tag: line.tag.clone(),
                message: line.message.clone(),
                wide,
                divided: index > 0,
                copy: copy(line),
            }
            .into_any_element()
        });
        scrolled(rows, "log-scrollbar", &self.list)
    }

    fn cards(&self, wide: bool, cx: &Context<Self>) -> AnyElement {
        let lines = self.shown_errors.clone();
        let expanded = self.expanded.clone();
        let page = cx.weak_entity();
        let cards = list(self.error_list.clone(), move |index, _, _| {
            let frame = div()
                .w_full()
                .px(px(if wide { 20. } else { 16. }))
                .pt(px(12.));
            let Some(line) = lines.get(index) else {
                return frame.pb(px(16.)).child(end_of_page()).into_any_element();
            };
            let (page, id) = (page.clone(), line.id);
            frame
                .child(ErrorCard {
                    id,
                    clock: clock(line.time),
                    tag: line.tag.clone(),
                    message: line.message.clone(),
                    detail: line.detail.clone(),
                    expanded: expanded.contains(&id),
                    toggle: Rc::new(move |_, cx| {
                        let _ = page.update(cx, |page, cx| {
                            if !page.expanded.remove(&id) {
                                page.expanded.insert(id);
                            }
                            page.error_list.remeasure_items(index..index + 1);
                            cx.notify();
                        });
                    }),
                    copy: copy(line),
                })
                .into_any_element()
        });
        scrolled(cards, "log-errors-scrollbar", &self.error_list)
    }
}

/// Whether the end of the page stands on screen. The lines over it may never have been measured.
fn ends_in_view(list: &ListState) -> bool {
    let end = list.bounds_for_item(list.item_count() - 1);
    end.is_some_and(|end| end.bottom() <= list.viewport_bounds().bottom() + px(0.5))
}

fn scrolled(rows: List, id: &'static str, state: &ListState) -> AnyElement {
    div()
        .size_full()
        .relative()
        .child(rows.size_full())
        .child(scrollbar(id, 0., state))
        .into_any_element()
}

fn copy(line: &Arc<Line>) -> Act {
    let line = line.clone();
    Rc::new(move |_, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(line.render()));
        session::toast(t!(copied_to_clipboard), cx);
    })
}

fn relist(list: &ListState, before: &[Arc<Line>], after: &[Arc<Line>]) {
    super::relist(list, 0, before, after, |a, b| a.id == b.id);
}

impl Render for AppLog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let width = self
            .measure
            .bounds()
            .map_or(window.viewport_size().width - px(304.), |bounds| {
                bounds.size.width
            });
        let wide = width >= px(WIDE);
        let page = cx.weak_entity();
        let tabs = LogTabs {
            errors_only: self.errors_only,
            errors: self.error_count,
            select: Rc::new(move |errors_only, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    page.errors_only = errors_only;
                    page.keep_to_the_end();
                    cx.notify();
                });
            }),
        };
        let empty = if self.errors_only {
            self.shown_errors.is_empty()
        } else {
            self.shown.is_empty()
        };
        let body = if empty {
            EmptyLog.into_any_element()
        } else if self.errors_only {
            self.cards(wide, cx)
        } else {
            self.lines(wide)
        };
        div()
            .id("app-log-page")
            .test_support()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(self.measure.measure())
            .child(self.bar(cx))
            .child(
                div()
                    .w_full()
                    .flex()
                    .when(rtl, |row| row.flex_row_reverse())
                    .when(wide, |row| row.px(px(20.)))
                    .child(
                        div()
                            .when(wide, |tabs| tabs.w(px(300.)))
                            .when(!wide, |tabs| tabs.w_full())
                            .child(tabs),
                    ),
            )
            .child(self.filters(wide, cx))
            .child(div().flex_1().min_h_0().w_full().child(body))
    }
}

#[cfg(test)]
mod tests {
    use super::{Line, relist};
    use gpui_kit::{ListAlignment, ListOffset, ListState, px};
    use std::sync::Arc;

    fn line(id: u64) -> Arc<Line> {
        Arc::new(Line {
            id,
            time: 0,
            level: 'I',
            tag: String::new(),
            message: String::new(),
            detail: String::new(),
        })
    }

    #[test]
    fn the_line_at_the_top_stays_there_when_others_come_and_go() {
        let lines: Vec<_> = (0..12).map(line).collect();
        let list = ListState::new(11, ListAlignment::Top, px(0.));
        list.scroll_to(ListOffset {
            item_ix: 4,
            offset_in_item: px(3.),
        });
        let mut shown = lines[..10].to_vec();
        let mut show = |after: Vec<Arc<Line>>| {
            relist(&list, &shown, &after);
            shown = after;
            let top = list.logical_scroll_top();
            (list.item_count(), top.item_ix, top.offset_in_item)
        };
        // Two more at the end, then the three oldest leave, then every other line does.
        assert_eq!(show(lines.clone()), (13, 4, px(3.)));
        assert_eq!(show(lines[3..].to_vec()), (10, 1, px(3.)));
        let even = lines[3..].iter().filter(|line| line.id % 2 == 0);
        assert_eq!(show(even.cloned().collect()), (5, 0, px(3.)));
    }
}

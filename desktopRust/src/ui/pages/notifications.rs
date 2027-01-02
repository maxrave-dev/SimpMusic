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

//! What followed artists have released and the blog has said (NotificationScreen.kt, NotificationViewModel.kt).

use super::{BAR, end_of_page, picture, scrollbar, scrolled, settings::open_link, waiting};
use crate::{
    api::{self, notifications::Notice},
    artwork::Artwork,
    components::{
        Act,
        crossfade::{crossfade, layered},
        glow::theme_glow,
        icon_button::IconButton,
        notice::{BlogNotice, NoNotices, ReleaseCard, ReleaseNotice},
        strip::{Strip, StripScroll},
        top_bar::TopBar,
    },
    t,
    theme::Theme,
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{base::TestSupportExt as _, *};
use jiff::{Unit, ZonedDateTime, civil::DateTime};
use std::{collections::HashMap, rc::Rc};

/// Counts the changes the server told of.
#[derive(Default)]
struct Changes(usize);
impl Global for Changes {}

/// A notification has come or gone.
pub(crate) fn changed(cx: &mut App) {
    cx.default_global::<Changes>().0 += 1;
}

pub struct Notifications {
    rows: Option<Rc<Vec<Notice>>>,
    strips: Rc<HashMap<i64, StripScroll>>,
    list: ListState,
    load: Option<Task<()>>,
}

impl Notifications {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        cx.default_global::<Changes>();
        cx.observe_global::<Changes>(Self::load).detach();
        let mut page = Self {
            rows: None,
            strips: Rc::default(),
            list: ListState::new(0, ListAlignment::Top, px(96.)),
            load: None,
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let rows = api::notifications::all(&client);
        self.load = Some(cx.spawn(async move |page, cx| {
            let rows = rows.await;
            let _ = page.update(cx, |page, cx| {
                match rows {
                    Ok(rows) => page.show(rows),
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
    }

    fn show(&mut self, rows: Vec<Notice>) {
        let strips = rows.iter().map(|row| {
            let strip = self.strips.get(&row.id).cloned().unwrap_or_default();
            (row.id, strip)
        });
        self.strips = Rc::new(strips.collect());
        let top = self.list.logical_scroll_top();
        self.list.reset(rows.len() + 2);
        self.list.scroll_to(top);
        self.rows = Some(Rc::new(rows));
    }

    fn body(&self, kind: Body, cx: &mut Context<Self>) -> AnyElement {
        let rows = match (kind, &self.rows) {
            (Body::Loading, _) | (_, None) => return waiting("notifications-loading", cx),
            (Body::Empty, _) => {
                return div()
                    .id("no-notifications")
                    .test_support()
                    .size_full()
                    .child(NoNotices)
                    .into_any_element();
            }
            (Body::List, Some(rows)) => rows.clone(),
        };
        let strips = self.strips.clone();
        let now = ZonedDateTime::now();
        let rows = list(self.list.clone(), move |index, _, cx| {
            let Some(index) = index.checked_sub(1) else {
                return div().h(px(BAR)).into_any_element();
            };
            let row = div()
                .w_full()
                .px(px(15.))
                .pt(px(if index == 0 { 15. } else { 16. }));
            match rows.get(index) {
                Some(notice) => row.child(entry(notice, &strips, &now, cx)),
                None => row.pb(px(15.)).child(end_of_page()),
            }
            .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(rows.size_full())
            .child(scrollbar("notifications-scrollbar", BAR, &self.list))
            .into_any_element()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Body {
    Loading,
    Empty,
    List,
}

impl Render for Notifications {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let kind = match &self.rows {
            None => Body::Loading,
            Some(rows) if rows.is_empty() => Body::Empty,
            Some(_) => Body::List,
        };
        let offset = if kind == Body::List {
            scrolled(&self.list)
        } else {
            px(0.)
        };
        let layers = crossfade("notifications-body", kind, 300, window, cx);
        let scheme = Theme::current(cx).scheme;
        let back = IconButton::back("back")
            .color(scheme.on_surface)
            .on_click(|_, _, cx| nav::back(cx));
        div()
            .id("notifications-page")
            .test_support()
            .size_full()
            .relative()
            .child(theme_glow(offset, cx))
            .child(layered(layers, |kind| self.body(kind, cx)))
            .child(
                div().absolute().top_0().left_0().right_0().child(
                    TopBar::new("notifications-bar", t!(notification))
                        .tint(scheme.background, 0.3)
                        .scrolled(offset > px(0.))
                        .navigation(back),
                ),
            )
    }
}

fn entry(
    notice: &Notice,
    strips: &HashMap<i64, StripScroll>,
    now: &ZonedDateTime,
    cx: &App,
) -> AnyElement {
    let ago = ago(notice.time, now).into();
    if notice.blog {
        // The link came with a feed: only a page of the web is opened.
        let link = notice.link.clone().filter(|link| link.starts_with("http"));
        let about = notice.description.clone();
        return BlogNotice {
            id: notice.id,
            title: notice.name.clone().into(),
            about: about
                .filter(|about| !about.trim().is_empty())
                .map(Into::into),
            ago,
            open: link.map(|link| -> Act { Rc::new(move |_, cx| open_link(&link, cx)) }),
        }
        .into_any_element();
    }
    let cards = notice.releases.iter().enumerate().map(|(index, release)| {
        let id = release.id.clone();
        ReleaseCard {
            id: ("notice-release", index).into(),
            title: release.title.clone().into(),
            album: release.album,
            cover: picture(release.artwork.as_deref(), cx),
            open: Rc::new(move |_, cx| nav::open(Route::Album(id.clone()), cx)),
        }
    });
    let strip = strips.get(&notice.id).cloned().unwrap_or_default();
    let id = ("notice-releases", notice.id as u64);
    let releases = Strip::new(id, div().items_start().children(cards), strip);
    let channel = notice.channel_id.clone();
    ReleaseNotice {
        id: notice.id,
        artist: notice.name.clone().into(),
        picture: picture(notice.thumbnail.as_deref(), cx),
        ago,
        open: Rc::new(move |_, cx| nav::open(Route::Artist(channel.clone()), cx)),
        releases: releases.into_any_element(),
    }
    .into_any_element()
}

/// formatTimeAgo (AllExt.kt): whole months, or else days, or else hours from two on.
fn ago(then: DateTime, now: &ZonedDateTime) -> String {
    let recently = || t!(recently).to_owned();
    let Ok(then) = then.to_zoned_datetime(now.time_zone().clone()) else {
        return recently();
    };
    let Ok(period) = then.until((Unit::Month, now)) else {
        return recently();
    };
    if period.get_months() >= 1 {
        t!(month_s_ago, period.get_months())
    } else if period.get_days() >= 1 {
        t!(day_s_ago, period.get_days())
    } else {
        match then.duration_until(now).as_hours() {
            hours if hours >= 2 => t!(hour_s_ago, hours),
            _ => recently(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ago;
    use crate::t;
    use jiff::{civil::date, tz::TimeZone};

    #[test]
    fn a_notification_says_how_long_ago_it_came() {
        let now = date(2026, 12, 23).at(16, 0, 0, 0);
        let now = now.to_zoned_datetime(TimeZone::UTC).unwrap();
        for (then, expected) in [
            (date(2025, 11, 20).at(8, 0, 0, 0), t!(month_s_ago, 13)),
            (date(2026, 11, 23).at(16, 0, 0, 0), t!(month_s_ago, 1)),
            (date(2026, 11, 23).at(16, 0, 1, 0), t!(day_s_ago, 29)),
            (date(2026, 12, 22).at(16, 0, 0, 0), t!(day_s_ago, 1)),
            (date(2026, 12, 22).at(17, 0, 0, 0), t!(hour_s_ago, 23)),
            (date(2026, 12, 23).at(14, 0, 0, 0), t!(hour_s_ago, 2)),
            (date(2026, 12, 23).at(14, 0, 1, 0), t!(recently).into()),
            // Written by a clock that ran ahead.
            (date(2026, 12, 23).at(18, 0, 0, 0), t!(recently).into()),
        ] {
            assert_eq!(ago(then, &now), expected, "{then}");
        }
    }
}

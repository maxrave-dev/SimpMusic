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

//! What the notifications page lists (NotificationScreen.kt).

use super::{Act, button::Clickable, pad_inline, stats::row, text::Text};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    t,
    theme::{Theme, metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::time::Duration;

const MARK: f32 = 50.;
const COVER: f32 = 150.;

fn pressed(id: ElementId, label: SharedString, face: Div, act: Option<Act>, cx: &App) -> Clickable {
    let disabled = act.is_none();
    Clickable {
        id,
        label,
        face,
        ink: Theme::current(cx).content,
        radius: 0.,
        dense: true,
        disabled,
        glass: false,
        checked: None,
        click: act.map(|act| -> super::Click { Box::new(move |_, window, cx| act(window, cx)) }),
    }
}

/// A notification with how long ago it came in the corner of it.
fn frame(ago: SharedString, content: impl IntoElement, cx: &App) -> Div {
    let rtl = LayoutDirection::global(cx).is_rtl();
    div().w_full().p(px(5.)).child(
        div().relative().w_full().child(content).child(
            div()
                .absolute()
                .top_0()
                .when(rtl, |el| el.left(px(15.)))
                .when(!rtl, |el| el.right(px(15.)))
                .child(Text::new(ago).role(Role::TitleSmall)),
        ),
    )
}

/// New releases of an artist who is followed.
#[derive(IntoElement)]
pub struct ReleaseNotice {
    pub id: i64,
    pub artist: SharedString,
    pub picture: Picture,
    pub ago: SharedString,
    pub open: Act,
    /// The releases, side by side.
    pub releases: AnyElement,
}
impl RenderOnce for ReleaseNotice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id as u64;
        let words = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .min_w_0()
            .child(Text::new(t!(new_release)).role(Role::TitleSmall))
            .child(Text::new(self.artist.clone()).role(Role::HeadlineMedium));
        let artist = row(cx)
            .relative()
            .gap(px(10.))
            .child(
                div()
                    .size(px(MARK))
                    .flex_shrink_0()
                    .self_center()
                    .child(self.picture.paint(("notice-picture", id), MARK / 2.)),
            )
            .child(words);
        let artist = pressed(
            ("notice-artist", id).into(),
            self.artist,
            artist,
            Some(self.open),
            cx,
        )
        .render(window, cx)
        .max_w_full();
        let content = div()
            .w_full()
            .pb(px(10.))
            .child(row(cx).w_full().child(artist))
            .child(div().w_full().pt(px(15.)).child(self.releases));
        frame(self.ago, content, cx)
    }
}

/// One of the releases of a notification.
#[derive(IntoElement)]
pub struct ReleaseCard {
    pub id: ElementId,
    pub title: SharedString,
    pub album: bool,
    pub cover: Picture,
    pub open: Act,
}
impl RenderOnce for ReleaseCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = |text: Text, slot: &'static str| {
            div().w(px(COVER)).pt(px(10.)).child(text.marquee(
                (self.id.clone(), slot),
                u32::MAX,
                Duration::from_millis(1200),
            ))
        };
        let title = Text::new(self.title.clone())
            .role(Role::TitleSmall)
            .color(Theme::current(cx).scheme.on_surface);
        let kind =
            Text::new(if self.album { t!(album) } else { t!(singles) }).role(Role::BodySmall);
        let face = div()
            .relative()
            .p(px(5.))
            .child(
                div()
                    .size(px(COVER))
                    .child(self.cover.paint((self.id.clone(), "cover"), ARTWORK_RADIUS)),
            )
            .child(line(title, "title"))
            .child(line(kind, "kind"));
        pressed(self.id, self.title, face, Some(self.open), cx)
            .render(window, cx)
            .flex_shrink_0()
    }
}

/// A new post on the app's blog. Without a link there is nothing to press.
#[derive(IntoElement)]
pub struct BlogNotice {
    pub id: i64,
    pub title: SharedString,
    pub about: Option<SharedString>,
    pub ago: SharedString,
    pub open: Option<Act>,
}
impl RenderOnce for BlogNotice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let mark = div()
            .size(px(MARK))
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(c.on_surface.opacity(0.08))
            .child(icon(Icon::RssFeed, 26., c.on_surface));
        let words = pad_inline(div(), 0., 56., rtl)
            .flex_1()
            .min_w_0()
            .child(Text::new("New blog post").role(Role::TitleSmall))
            .child(
                div()
                    .pt(px(3.))
                    .child(Text::new(self.title.clone()).role(Role::TitleMedium)),
            )
            .children(self.about.map(|about| {
                div()
                    .pt(px(4.))
                    .child(Text::new(about).role(Role::BodySmall).lines(2))
            }));
        let face = row(cx)
            .relative()
            .w_full()
            .items_start()
            .gap(px(12.))
            .child(mark)
            .child(words);
        let post = pressed(
            ("notice-blog", self.id as u64).into(),
            self.title,
            face,
            self.open,
            cx,
        )
        .render(window, cx)
        .w_full();
        frame(self.ago, post, cx)
    }
}

/// In the middle of the page when there is none.
#[derive(IntoElement)]
pub struct NoNotices;
impl RenderOnce for NoNotices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Text::new(t!(no_notification))
                    .role(Role::TitleMedium)
                    .align(TextAlign::Center),
            )
    }
}

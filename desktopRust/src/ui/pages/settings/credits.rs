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

//! About the app, behind the version row (CreditScreen.kt).

use super::{
    open_link,
    services::{BLOG, SPONSOR},
};
use crate::{
    components::{
        credits::{AppPortrait, CreditLink, LegalText, UnderlinedName},
        page_bar::{self, PageBar},
        scrollbar::Scrollbar,
        text::Text,
    },
    i18n, t,
    theme::{Theme, metrics::MINI_PLAYER_CLEARANCE, typography::Role},
    ui::nav,
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};

const SITE: &str = "https://simpmusic.org";
const AUTHOR: &str = "https://maxrave.dev";
const SOURCE: &str = "https://github.com/maxrave-dev/SimpMusic";
const ISSUES: &str = "https://github.com/maxrave-dev/SimpMusic/issues";

#[derive(Default)]
pub struct Credits {
    scroll: ScrollHandle,
}

impl Render for Credits {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let link = |id: &'static str, name: &'static str, url: &'static str| {
            CreditLink::new(id, name, move |_, cx| open_link(url, cx))
        };
        let rtl = LayoutDirection::global(cx).is_rtl();
        // What stands at the end of a line would push it off its edge from right to left.
        let about = t!(credit_app)
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        let beside = || div().w_full().px(px(25.));
        let gap = |height: f32| div().h(px(height));
        // Apart from what scrolls it, which would squeeze it into the window.
        let column = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .child(gap(30.))
            .child(AppPortrait)
            .child(gap(30.))
            .child(Text::new(t!(app_name)).role(Role::TitleLarge).size(22.))
            .child(
                Text::new(t!(version_format, env!("SIMPMUSIC_VERSION")))
                    .role(Role::BodySmall)
                    .size(13.),
            )
            .child(UnderlinedName {
                id: "credits-author".into(),
                name: t!(maxrave_dev).into(),
                click: Box::new(|_, _, cx| open_link(AUTHOR, cx)),
            })
            .child(gap(20.))
            .child(beside().child(Text::new(about).role(Role::BodyMedium)))
            .child(gap(10.))
            .child(
                beside()
                    .flex()
                    .flex_col()
                    .items_start()
                    .when(rtl, |el| el.items_end())
                    .child(link("credits-site", t!(website), SITE))
                    .child(
                        link("credits-blog", t!(developer_blog), BLOG)
                            .detail(t!(developer_blog_tagline)),
                    )
                    .child(link("credits-source", t!(github), SOURCE))
                    .child(link("credits-issues", t!(issue_tracker), ISSUES))
                    .child(link("credits-sponsor", t!(buy_me_a_coffee), SPONSOR)),
            )
            .child(gap(10.))
            .child(
                beside()
                    .py(px(10.))
                    .child(LegalText::new(|url, _, cx| open_link(url, cx))),
            )
            .child(
                beside()
                    .py(px(5.))
                    .child(Text::new(t!(copyright, i18n::year())).role(Role::BodySmall)),
            )
            .child(gap(200.));
        let page = div()
            .id("credits-scroll")
            .test_support()
            .absolute()
            .top(px(page_bar::HEIGHT))
            .left_0()
            .right_0()
            .bottom_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(column);
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(Theme::current(cx).panel_bg())
            .child(page)
            .child(
                div()
                    .absolute()
                    .top(px(page_bar::HEIGHT))
                    .bottom(px(MINI_PLAYER_CLEARANCE))
                    .right_0()
                    .w(px(4.))
                    .child(Scrollbar::vertical(
                        "credits-scrollbar",
                        self.scroll.clone(),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .child(PageBar::new("credits", t!(app_name), |_, cx| nav::back(cx)).frosted()),
            )
            .id("credits-viewport")
            .test_support()
    }
}

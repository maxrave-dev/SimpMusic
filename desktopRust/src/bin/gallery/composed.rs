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

use super::{Gallery, Page};
use gpui_kit::*;
use simpmusic_desktop::{
    artwork::Picture,
    components::{
        description::{DescriptionView, ExpandableText},
        heart::HeartCheckBox,
        hero_carousel::{HeroCarousel, HeroItem, HeroScroll},
        media_card::{CardKind, MediaCard, MoodTile},
        media_row::{MediaRow, RowKind, Selection},
        progress::DownloadingIndicator,
        quick_pick::QuickPick,
        section_header::{SectionHeader, SectionHeaderButton},
        setting::{SettingGroup, SettingItem},
        states::{EndOfPage, LoadingIndicator, OfflineErrorState},
        text::Text,
    },
    t,
    theme::{Theme, typography::Role},
};

#[cfg(feature = "capture")]
pub(super) fn reference_items(name: &str) -> Vec<(&'static str, AnyElement)> {
    macro_rules! row { ($($id:literal => $child:expr),+ $(,)?) => { vec![$(($id, $child.into_any_element())),+] }; }
    const SHORT: &str = "Road trip";
    const LONG: &str = "A title long enough to need a second line of its own";
    const ARTIST: &str = "Nguyen Van A";
    match name {
        "card-song" => row!(
            "short" => MediaCard::new("short", CardKind::Song, SHORT).metadata(ARTIST, "Summer").explicit(true).on_open(|_, _, _| {}),
            "long" => MediaCard::new("long", CardKind::Song, LONG).subtitle(ARTIST).on_open(|_, _, _| {}),
        ),
        "card-playlist" => row!(
            "short" => MediaCard::new("short", CardKind::Collection, SHORT).subtitle(ARTIST).on_open(|_, _, _| {}),
            "long" => MediaCard::new("long", CardKind::Collection, LONG).subtitle(ARTIST).on_open(|_, _, _| {}),
        ),
        "card-video" => row!(
            "video" => MediaCard::new("video", CardKind::Video, SHORT).on_open(|_, _, _| {}),
            "live" => MediaCard::new("live", CardKind::Video, SHORT).live(true).on_open(|_, _, _| {}),
        ),
        "card-artist" => row!(
            "artist" => MediaCard::new("artist", CardKind::Artist, ARTIST).on_open(|_, _, _| {}),
        ),
        "mood" => {
            row!("tile" => MoodTile::new("tile", "Feel good", rgb(0x8ecae6).into(), |_, _, _| {}))
        }
        "section-header" => row!(
            "plain" => div().w(px(380.)).child(SectionHeader::new("plain", "Quick picks")),
            "more" => div().w(px(380.)).child(SectionHeader::new("more", "Quick picks").on_open(|_, _, _| {})
                .button(SectionHeaderButton::new("more-button", simpmusic_desktop::t!(more), |_, _, _| {}))),
        ),
        "row-playlist" => row!(
            "playlist" => div().w(px(560.)).child(MediaRow::new("playlist", RowKind::Playlist, SHORT).subtitle("Playlist  • You")),
        ),
        "row-artist" => row!(
            "artist" => div().w(px(560.)).child(MediaRow::new("artist", RowKind::Artist, ARTIST).on_open(|_, _, _| {})),
        ),
        "settings" => row!(
            "group" => div().w(px(560.)).child(SettingGroup::new(simpmusic_desktop::t!(playback))
                .row(SettingItem::new("plain", "Title", "Subtitle"))
                .row(SettingItem::new("on", "Title", "Subtitle").switch(true, |_, _, _| {}))
                .row(SettingItem::new("off", "Title", "Subtitle").enabled(false).switch(false, |_, _, _| {}))),
        ),
        _ => Vec::new(),
    }
}

const TITLES: [&str; 6] = [
    "Nắng ấm xa dần qua những ngày dài không tên",
    "君の知らない物語 — 明日も忘れない夏の夜の星",
    "My favorite things in the middle of the night",
    "שיר ארוך בשעת לילה מאוחרת",
    "Road trip",
    "Summer",
];
const ARTIST: &str = "Nguyen Van A · 東京フィルハーモニー交響楽団";

#[derive(Default)]
pub(super) struct Composed {
    checked: bool,
    selected: bool,
    heart: bool,
    scroll: [HeroScroll; 3],
}

pub(super) fn page(gallery: &Gallery, theme: &Theme, cx: &Context<Gallery>) -> Div {
    let cover = Picture::Image(gallery.artwork.clone());
    let cover_at = |index: usize| {
        Picture::Image(if index.is_multiple_of(3) {
            gallery.artwork.clone()
        } else {
            gallery.blurred.clone()
        })
    };
    let label = |text| Text::new(text).role(Role::TitleMedium);
    let mut root = div().flex().flex_col().gap(px(12.)).w_full();
    match gallery.page {
        Page::Cards => {
            root = root
                .child(
                    SectionHeader::new("cards-header", t!(playlists))
                        .subtitle(t!(your_library))
                        .avatar(cover.clone())
                        .button(SectionHeaderButton::new(
                            "card-see-more",
                            t!(more),
                            |_, _, _| {},
                        )),
                )
                .child(
                    div().flex().flex_wrap().children([
                        MediaCard::new("gallery-card-song", CardKind::Song, TITLES[0])
                            .artwork(cover.clone())
                            .metadata(ARTIST, TITLES[5])
                            .explicit(true)
                            .on_open(|_, _, _| {})
                            .on_play(|_, _, _| {}),
                        MediaCard::new("gallery-card-album", CardKind::Collection, TITLES[1])
                            .artwork(cover_at(1))
                            .subtitle("2026")
                            .on_open(|_, _, _| {})
                            .on_play(|_, _, _| {}),
                        MediaCard::new("gallery-card-local", CardKind::TitledCollection, TITLES[2])
                            .subtitle(t!(you))
                            .on_open(|_, _, _| {}),
                        MediaCard::new("gallery-card-live", CardKind::Video, TITLES[5])
                            .artwork(cover_at(3))
                            .subtitle(ARTIST)
                            .live(true)
                            .on_open(|_, _, _| {})
                            .on_play(|_, _, _| {}),
                        MediaCard::new("gallery-card-artist", CardKind::Artist, TITLES[3])
                            .artwork(cover_at(4))
                            .subtitle(t!(artists))
                            .on_open(|_, _, _| {}),
                    ]),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .flex_wrap()
                        .child(
                            QuickPick::new("gallery-pick-1", 290., TITLES[0], ARTIST, |_, _, _| {})
                                .artwork(cover)
                                .explicit(true),
                        )
                        .child(
                            QuickPick::new("gallery-pick-2", 290., TITLES[1], ARTIST, |_, _, _| {})
                                .live(true),
                        )
                        .child(MoodTile::new(
                            "gallery-mood",
                            "Feel good",
                            theme.scheme.primary,
                            |_, _, _| {},
                        )),
                );
        }
        Page::Hero => {
            for (i, (width, scroll)) in [520., 900., 1500.]
                .into_iter()
                .zip(gallery.composed.scroll.iter().cloned())
                .enumerate()
            {
                let items = (0..12)
                    .map(|j| {
                        HeroItem::new(TITLES[j % TITLES.len()], ARTIST, cover_at(j), |_, _, _| {})
                    })
                    .collect();
                root = root.child(
                    div()
                        .w(px(width))
                        .child(label(format!("{width} dp")))
                        .child(HeroCarousel::new(("gallery-hero", i), width, items, scroll)),
                );
            }
        }
        Page::Rows => {
            root = root.child(
                div()
                    .w_full()
                    .max_w(px(660.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        MediaRow::new("gallery-row-playing", RowKind::Song, TITLES[0])
                            .subtitle(ARTIST)
                            .playing(true)
                            .explicit(true)
                            .on_open(|_, _, _| {})
                            .on_menu(|_, _, _| {}),
                    )
                    .child(
                        MediaRow::new("gallery-row-selected", RowKind::Song, TITLES[1])
                            .artwork(cover)
                            .subtitle(ARTIST)
                            .downloaded(true)
                            .selection(
                                if gallery.composed.selected {
                                    Selection::Selecting
                                } else {
                                    Selection::Selected
                                },
                                cx.listener(|gallery, _: &ClickEvent, _, cx| {
                                    gallery.composed.selected = !gallery.composed.selected;
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(
                        MediaRow::new("gallery-row-drag", RowKind::Song, TITLES[2])
                            .subtitle(ARTIST)
                            .position(2)
                            .draggable(true)
                            .live(true)
                            .on_swipe(false, |_, _| {}),
                    )
                    .child(
                        MediaRow::new("gallery-row-playlist", RowKind::Playlist, TITLES[4])
                            .subtitle(t!(playlist_and_author, t!(you)))
                            .pinned(true)
                            .on_open(|_, _, _| {}),
                    )
                    .child(
                        MediaRow::new("gallery-row-artist", RowKind::Artist, TITLES[3])
                            .artwork(cover_at(4))
                            .on_open(|_, _, _| {}),
                    ),
            );
        }
        Page::Settings => {
            let toggle = cx.listener(|gallery, value: &bool, _, cx| {
                gallery.composed.checked = *value;
                cx.notify();
            });
            let checked = gallery.composed.checked;
            root = root.child(
                div()
                    .max_w(px(620.))
                    .child(
                        SettingGroup::new(t!(playback))
                            .row(SettingItem::new(
                                "gallery-setting-1",
                                t!(playback_speed),
                                "1×",
                            ))
                            .row(
                                SettingItem::new("gallery-setting-2", t!(crossfading), TITLES[0])
                                    .switch(checked, move |value, w, cx| toggle(&value, w, cx)),
                            )
                            .row(
                                SettingItem::new("gallery-setting-3", t!(lyrics), TITLES[1])
                                    .enabled(false)
                                    .switch(false, |_, _, _| {}),
                            )
                            .row(
                                SettingItem::new("gallery-setting-4", t!(favorite), "")
                                    .radio(true)
                                    .on_click(|_, _, _| {}),
                            )
                            .footer(Text::new(t!(offline_only_home_message)).role(Role::BodySmall)),
                    )
                    .child(Text::new("loi bai hat").role(Role::TitleMedium))
                    .child(
                        SettingGroup::new(t!(lyrics_sources))
                            .query("loi bai hat")
                            .row(SettingItem::new(
                                "gallery-setting-match",
                                "Lời bài hát",
                                TITLES[0],
                            ))
                            .row(SettingItem::new(
                                "gallery-setting-hidden",
                                t!(playback_speed),
                                "1×",
                            )),
                    ),
            );
        }
        Page::States => {
            root = root.child(div().flex().gap(px(12.)).items_center().child(LoadingIndicator::new("gallery-loading"))
                .child(DownloadingIndicator::new("gallery-download", 56.).color(theme.scheme.on_surface))
                .child(HeartCheckBox::new("gallery-heart", gallery.composed.heart).size(40.)
                    .on_click(cx.listener(|gallery, _: &ClickEvent, _, cx| { gallery.composed.heart = !gallery.composed.heart; cx.notify(); }))))
                .child(div().flex().children([false, true].into_iter().map(|only| div().w(px(420.)).h(px(290.))
                    .child(OfflineErrorState::new(("gallery-offline", usize::from(only)), only, |_, _, _| {}, |_, _, _| {})))))
                .child(DescriptionView::new("gallery-desc", "00:21 — Verse.  See (https://example.org/Queen_(band)) for recording notes and the track list.
A second paragraph with the English title and a Vietnamese title.
A third paragraph.
The fourth paragraph shows after expansion.", 460.)
                    .on_time(|_, _, _| {}).on_url(|_, _, _| {}))
                .child(ExpandableText::new("gallery-expandable", TITLES.join(" · "), 360.))
                .child(EndOfPage::with_credit(2026, "2.9.0"));
        }
        _ => unreachable!(),
    }
    root
}

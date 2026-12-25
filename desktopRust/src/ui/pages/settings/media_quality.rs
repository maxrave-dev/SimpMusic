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

//! Media quality, a page of its own under Settings (MediaQualityScreen.kt). A computer has no mobile data, so there is
//! one list for streaming and one for downloads.

use super::{
    frame::{Frame, Page, end_of_page},
    rows::Rows,
};
use crate::{
    components::{
        effect_controls::caption,
        setting::{SettingGroup, SettingItem},
    },
    models::settings::{Text, keys},
    t,
};
use gpui_kit::*;

const ITEMS: usize = 6;

/// The rate written in a quality's label: "Medium - 129kps" is 129.
fn kbps(label: &str) -> Option<u32> {
    label.match_indices("kps").find_map(|(end, _)| {
        let digits = label[..end]
            .bytes()
            .rev()
            .take_while(u8::is_ascii_digit)
            .count();
        label[end - digits..end].parse().ok()
    })
}

/// "256 kbps", or the label itself when it names no rate.
pub fn kbps_label(label: &str) -> String {
    kbps(label).map_or_else(|| label.to_owned(), |rate| t!(media_quality_kbps, rate))
}

/// What an hour of it takes in megabytes.
fn hourly(kbps: u32) -> u32 {
    (kbps * 3600 / 8 + 500) / 1000
}

pub struct MediaQuality {
    frame: Frame,
}

impl Page for MediaQuality {
    fn frame(&mut self) -> &mut Frame {
        &mut self.frame
    }
}

impl MediaQuality {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            frame: Frame::new("media-quality", || t!(media_quality), ITEMS, cx),
        }
    }
}

fn audio(rows: &Rows, title: &'static str, key: Text) -> SettingGroup {
    let settings = &rows.settings;
    let labels = &settings.options.audio_qualities;
    let mut group = rows.group(title);
    for (index, label) in labels.iter().enumerate() {
        let name = label.split(" - ").next().unwrap_or(label).to_owned();
        let subtitle = match kbps(label) {
            None => String::new(),
            // The last two are the 256 kbps ones, which an account has to be entitled to.
            Some(rate) if index + 2 >= labels.len() => {
                t!(media_quality_rate_premium, rate, hourly(rate))
            }
            Some(rate) => t!(media_quality_rate, rate, hourly(rate)),
        };
        group = group.row(choice(rows, key, label, name, subtitle).small_subtitle());
    }
    group
}

fn video(rows: &Rows, title: &'static str, key: Text) -> SettingGroup {
    let labels = rows.settings.options.video_qualities.clone();
    labels.iter().fold(rows.group(title), |group, label| {
        group.row(choice(rows, key, label, label.clone(), String::new()))
    })
}

fn choice(rows: &Rows, key: Text, label: &str, name: String, subtitle: String) -> SettingItem {
    let (store, value) = (rows.store.clone(), label.to_owned());
    SettingItem::new(
        SharedString::from(format!("{}-{label}", key.0)),
        name,
        subtitle,
    )
    .radio(rows.settings.text(key) == label)
    .on_click(move |_, _, cx| {
        let value = value.clone();
        store.update(cx, |store, cx| store.text(key, value, cx))
    })
}

impl Render for MediaQuality {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self
            .frame
            .rows(WeakEntity::new_invalid(), SharedString::default(), window);
        let pinned = self.frame.scroll.logical_scroll_top().item_ix > 0;
        let page = cx.entity();
        self.frame.show(
            pinned,
            None,
            move |index, _, cx| match index {
                0 => div()
                    .w_full()
                    .child(page.read(cx).frame.bar())
                    .child(
                        div()
                            .px(px(8.))
                            .py(px(4.))
                            .child(caption(t!(media_quality_note), cx)),
                    )
                    .into_any_element(),
                1 => audio(&rows, t!(media_quality_audio_streaming), keys::QUALITY)
                    .into_any_element(),
                2 => audio(
                    &rows,
                    t!(media_quality_audio_download),
                    keys::DOWNLOAD_QUALITY,
                )
                .into_any_element(),
                3 => video(
                    &rows,
                    t!(media_quality_video_streaming),
                    keys::VIDEO_QUALITY,
                )
                .into_any_element(),
                4 => video(
                    &rows,
                    t!(media_quality_video_download),
                    keys::VIDEO_DOWNLOAD_QUALITY,
                )
                .into_any_element(),
                _ => end_of_page().into_any_element(),
            },
            [],
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{hourly, kbps, kbps_label};
    use crate::t;

    #[test]
    fn a_quality_label_carries_its_rate() {
        assert_eq!(kbps("Medium - 129kps"), Some(129));
        assert_eq!(kbps("High Opus - 256kps (YT Premium)"), Some(256));
        assert_eq!(kbps("Low"), None);
        assert_eq!(kbps_label("Low - 66kps"), t!(media_quality_kbps, 66));
        assert_eq!(kbps_label("Auto"), "Auto");
    }

    #[test]
    fn an_hour_is_counted_in_rounded_megabytes() {
        assert_eq!([66, 129, 256].map(hourly), [30, 58, 115]);
    }
}

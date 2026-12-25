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

//! The third-party libraries as AboutLibraries 15.3.0 lists them in its Traditional variant, whose defaults
//! SettingScreen.kt:3647 keeps (TraditionalRow.kt, LibraryActions.kt, M3VariantTokens.kt, VariantTokens.kt).

use super::{Act, Click, Follow, button::Clickable, guard, reveal::Reveal, text::Text};
use crate::theme::{Theme, metrics::MEDIA_CARD_RADIUS, motion::fade_color, typography::Role};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection},
    prelude::*,
    *,
};
use serde::Deserialize;
use std::{collections::HashMap, rc::Rc, sync::OnceLock};

#[derive(Deserialize)]
struct Listing {
    libraries: Vec<Entry>,
    licenses: HashMap<String, License>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    name: String,
    artifact_version: Option<String>,
    website: Option<String>,
    #[serde(default)]
    developers: Vec<Named>,
    organization: Option<Named>,
    scm: Option<Source>,
    #[serde(default)]
    licenses: Vec<String>,
}
#[derive(Deserialize)]
struct Named {
    name: Option<String>,
}
#[derive(Deserialize)]
struct Source {
    url: Option<String>,
}
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct License {
    name: String,
    url: Option<String>,
    spdx_id: Option<String>,
}

pub struct Library {
    name: SharedString,
    version: SharedString,
    author: SharedString,
    licenses: Vec<License>,
    source: Option<String>,
    website: Option<String>,
}

/// By name, each name once.
pub fn libraries() -> &'static [Library] {
    static LIBRARIES: OnceLock<Vec<Library>> = OnceLock::new();
    LIBRARIES.get_or_init(|| {
        parse(include_str!(
            "../../../composeApp/src/commonMain/composeResources/files/aboutlibraries.json"
        ))
    })
}

fn parse(json: &str) -> Vec<Library> {
    let listing: Listing = serde_json::from_str(json).expect("bundled aboutlibraries.json");
    let mut entries = listing.libraries;
    entries.sort_by_key(|entry| entry.name.to_lowercase());
    let mut seen = std::collections::HashSet::new();
    entries.retain(|entry| seen.insert(entry.name.clone()));
    let said = |text: Option<String>| text.filter(|text| !text.trim().is_empty());
    entries
        .into_iter()
        .map(|entry| {
            let author = if entry.developers.is_empty() {
                entry
                    .organization
                    .and_then(|it| it.name)
                    .unwrap_or_default()
            } else {
                let names: Vec<_> = entry
                    .developers
                    .into_iter()
                    .filter_map(|it| it.name)
                    .collect();
                names.join(", ")
            };
            Library {
                name: entry.name.into(),
                version: entry.artifact_version.unwrap_or_default().into(),
                author: author.into(),
                licenses: entry
                    .licenses
                    .iter()
                    .filter_map(|id| listing.licenses.get(id).cloned())
                    .collect(),
                source: said(entry.scm.and_then(|scm| scm.url)),
                website: said(entry.website),
            }
        })
        .collect()
}

/// How far a licence's hue stands from the accent's; None is a grey.
const HUES: [(&str, Option<f32>); 16] = [
    ("apache-2.0", Some(-60.)),
    ("mit", Some(-130.)),
    ("epl-2.0", Some(60.)),
    ("epl-1.0", Some(60.)),
    ("bsd-3-clause", Some(170.)),
    ("bsd-2-clause", Some(170.)),
    ("gpl-3.0", Some(30.)),
    ("gpl-3.0-only", Some(30.)),
    ("gpl-3.0-or-later", Some(30.)),
    ("gpl-2.0", Some(30.)),
    ("lgpl-2.1", Some(50.)),
    ("lgpl-3.0", Some(50.)),
    ("mpl-2.0", Some(75.)),
    ("isc", Some(-130.)),
    ("unlicense", None),
    ("cc0-1.0", None),
];
const DARK: [u32; 12] = [
    0xc4b5fd, 0x93c5fd, 0x7dd3fc, 0x5eead4, 0x86efac, 0xd9f99d, 0xfcd34d, 0xfca5a5, 0xfda4af,
    0xf9a8d4, 0xf0abfc, 0x94a3b8,
];
const LIGHT: [u32; 12] = [
    0x6d28d9, 0x1d4ed8, 0x0369a1, 0x0f766e, 0x15803d, 0x4d7c0f, 0xb45309, 0xc2410c, 0xb91c1c,
    0xbe185d, 0xa21caf, 0x334155,
];

/// String.hashCode, which picks a colour for a licence nobody gave one.
fn hash(text: &str) -> i32 {
    text.encode_utf16().fold(0_i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(unit.into())
    })
}

fn license_ink(license: &License, theme: &Theme) -> Hsla {
    let name = license.spdx_id.as_deref().unwrap_or(&license.name);
    let known = HUES
        .iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(name))
        .map(|(_, offset)| *offset);
    match known {
        Some(Some(offset)) => {
            let hue = (theme.scheme.primary.h * 360. + offset).rem_euclid(360.);
            let (saturation, value) = if theme.dark {
                (0.40, 0.97)
            } else {
                (0.75, 0.45)
            };
            hsv(hue, saturation, value)
        }
        Some(None) => rgb(if theme.dark { 0xb7b7b7 } else { 0x5a5a5a }).into(),
        None => {
            let palette = if theme.dark { DARK } else { LIGHT };
            rgb(palette[hash(name).unsigned_abs() as usize % palette.len()]).into()
        }
    }
}

fn hsv(hue: f32, saturation: f32, value: f32) -> Hsla {
    let lightness = value * (1. - saturation / 2.);
    let spread = lightness.min(1. - lightness);
    hsla(
        hue / 360.,
        if spread == 0. {
            0.
        } else {
            (value - lightness) / spread
        },
        lightness,
        1.,
    )
}

#[derive(IntoElement)]
pub struct LibraryRow {
    library: &'static Library,
    expanded: bool,
    toggle: Act,
    open: Follow,
}

impl LibraryRow {
    pub fn new(
        library: &'static Library,
        expanded: bool,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        open: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            library,
            expanded,
            toggle: Rc::new(toggle),
            open: Rc::new(open),
        }
    }
}

impl RenderOnce for LibraryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let library = self.library;
        let id = |part: &str| SharedString::from(format!("library-{part}-{}", library.name));
        let fill = fade_color(
            id("fill"),
            if self.expanded {
                c.surface_container_low
            } else {
                c.surface
            },
            200,
            window,
            cx,
        );
        let badge = |license: &License| {
            let ink = license_ink(license, &theme);
            div()
                .max_w_full()
                .rounded_full()
                .bg(ink.opacity(0.15))
                .px(px(10.))
                .py(px(3.))
                .child(
                    Text::new(license.name.trim().to_owned())
                        .role(Role::LabelSmall)
                        .size(11.)
                        .color(ink)
                        .lines(1),
                )
        };
        let toggle = self.toggle;
        let face = div()
            .relative()
            .w_full()
            .bg(fill)
            .px(px(20.))
            .py(px(14.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .when(rtl, |el| el.flex_row_reverse())
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(library.name.clone())
                                .role(Role::TitleSmall)
                                .size(14.)
                                .color(c.on_surface)
                                .line_height(14. * 1.2)
                                .lines(1),
                        ),
                    )
                    .children((!library.version.is_empty()).then(|| {
                        Text::new(library.version.clone())
                            .role(Role::LabelSmall)
                            .size(11.)
                            .color(c.on_surface_variant)
                            .monospace()
                            .lines(1)
                    })),
            )
            .children((!library.author.trim().is_empty()).then(|| {
                Text::new(library.author.clone())
                    .role(Role::BodySmall)
                    .color(c.on_surface_variant)
                    .line_height(11. * 1.25)
                    .lines(1)
            }))
            .children((!library.licenses.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .when(rtl, |el| el.flex_row_reverse())
                    .children(library.licenses.iter().map(badge))
            }));
        let row = Clickable {
            id: id("row").into(),
            label: library.name.clone(),
            face,
            ink: c.on_surface,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| toggle(window, cx))),
        }
        .render(window, cx)
        .w_full();
        let action = |name: &'static str, url: Option<String>, filled: bool| {
            let url = url?;
            let open = self.open.clone();
            let click: Click = Box::new(move |_, window, cx| open(&url, window, cx));
            let ink = if filled { c.on_primary } else { c.on_surface };
            Some(
                Behavior::new(id(name))
                    .accessibility_label(name)
                    .cursor_pointer()
                    .on_click(guard(click))
                    .child(
                        div()
                            .rounded(px(MEDIA_CARD_RADIUS))
                            .border_1()
                            .border_color(if filled {
                                transparent_black()
                            } else {
                                c.outline
                            })
                            .when(filled, |el| el.bg(c.primary))
                            .px(px(12. - 1.))
                            .py(px(6. - 1.))
                            .child(
                                Text::new(name)
                                    .role(Role::LabelLarge)
                                    .size(12.)
                                    .color(ink)
                                    .lines(1),
                            ),
                    ),
            )
        };
        let license = library.licenses.first().and_then(|it| it.url.clone());
        let actions = div()
            .w_full()
            .px(px(20.))
            .py(px(8.))
            .flex()
            .gap(px(8.))
            .when(rtl, |el| el.flex_row_reverse())
            .children(action("Source", library.source.clone(), false))
            .children(action("Website", library.website.clone(), false))
            .children(action("View license", license, true));
        div()
            .w_full()
            .bg(fill)
            .child(row)
            .child(Reveal::new(id("actions"), self.expanded, actions))
    }
}

#[cfg(test)]
mod tests {
    use super::{hash, hsv, libraries, parse};
    use gpui_kit::Rgba;

    #[test]
    fn the_list_is_sorted_and_names_each_library_once() {
        let names: Vec<_> = libraries()
            .iter()
            .map(|it| it.name.to_lowercase())
            .collect();
        assert!(names.len() > 100);
        assert!(names.is_sorted());
        let given = r#"{"licenses":{"MIT":{"name":"MIT License","url":"u","spdxId":"MIT"}},"libraries":[
            {"name":"b","licenses":["MIT","gone"],"developers":[{"name":"X"},{},{"name":"Y"}],"organization":{"name":"Z"}},
            {"name":"A","licenses":[],"developers":[],"organization":{"name":"Z"},"scm":{"url":" "}},
            {"name":"b","licenses":[],"developers":[]}]}"#;
        let list = parse(given);
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].name.as_ref(), list[0].author.as_ref()), ("A", "Z"));
        assert_eq!(list[0].source, None);
        assert_eq!(list[1].author.as_ref(), "X, Y");
        assert_eq!(list[1].licenses.len(), 1);
    }

    #[test]
    fn colours_come_out_as_the_library_computes_them() {
        assert_eq!(hash("MIT"), 76344);
        assert_eq!(
            hash("hello world"),
            1794106052,
            "it wraps round, as Java's does"
        );
        let c = Rgba::from(hsv(120., 0.40, 0.97));
        assert!((c.g - 0.97).abs() < 0.01 && (c.r - 0.582).abs() < 0.01);
    }
}

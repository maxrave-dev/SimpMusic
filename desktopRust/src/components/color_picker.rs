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

//! The colours to pick a theme from: the primary colour of each music app, and any other by its hex
//! (SettingScreen.kt:3324–3420).

use super::{button::Clickable, dialog::dialog_width, text::Text, text_field::FormField};
use crate::theme::{Theme, color::parse_hex, metrics::CARD_RADIUS, typography::Role};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

/// Names are brand names and are not translated.
const PRESETS: [(&str, &str); 8] = [
    ("1ED760", "Spotify"),
    ("FF5500", "SoundCloud"),
    ("FA243C", "Apple Music"),
    ("FF0000", "YouTube Music"),
    ("A238FF", "Deezer"),
    ("3668FF", "Pandora"),
    ("FFA200", "Audiomack"),
    ("1DA0C3", "Bandcamp"),
];
/// At five across a cell is too narrow for "SoundCloud" under its swatch.
const ACROSS: usize = 4;

/// What the field makes of what is typed or pasted.
pub fn clean_hex(typed: &str) -> String {
    typed
        .strip_prefix('#')
        .unwrap_or(typed)
        .chars()
        .take(8)
        .collect::<String>()
        .to_uppercase()
}

/// The stored form of a hex that names a colour; its own alpha, if any, is not kept.
pub fn stored_hex(hex: &str) -> Option<String> {
    let hex = hex.trim();
    if !matches!(hex.len(), 6 | 8) || !hex.is_ascii() {
        return None;
    }
    parse_hex(hex)?;
    Some(format!("FF{}", hex[hex.len() - 6..].to_uppercase()))
}

type Picked = Rc<dyn Fn(String, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ColorPicker {
    hex: SharedString,
    change: Picked,
}

impl ColorPicker {
    pub fn new(
        hex: impl Into<SharedString>,
        change: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            hex: hex.into(),
            change: Rc::new(change),
        }
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let rows: Vec<_> = PRESETS
            .chunks(ACROSS)
            .map(|row| {
                let cells: Vec<_> = row
                    .iter()
                    .map(|(hex, name)| {
                        let picked = self.hex.eq_ignore_ascii_case(hex);
                        let change = self.change.clone();
                        let face = div()
                            .relative()
                            .w_full()
                            .py(px(4.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .relative()
                                    .size(px(40.))
                                    .rounded_full()
                                    .bg(parse_hex(hex).expect("preset colour"))
                                    .when(picked, |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .inset_0()
                                                .rounded_full()
                                                .border(px(3.))
                                                .border_color(c.on_surface),
                                        )
                                    }),
                            )
                            .child(
                                div().mt(px(6.)).w_full().child(
                                    Text::new(*name)
                                        .role(Role::BodySmall)
                                        .color(if picked {
                                            c.on_surface
                                        } else {
                                            c.on_surface_variant
                                        })
                                        .align(TextAlign::Center)
                                        .lines(2),
                                ),
                            );
                        div().flex_1().min_w_0().child(
                            Clickable {
                                id: SharedString::from(format!("color-{hex}")).into(),
                                label: (*name).into(),
                                face,
                                ink: c.on_surface,
                                radius: CARD_RADIUS,
                                dense: true,
                                disabled: false,
                                glass: false,
                                checked: None,
                                click: Some(Box::new(move |_, window, cx| {
                                    change((*hex).into(), window, cx)
                                })),
                            }
                            .render(window, cx)
                            .w_full(),
                        )
                    })
                    .collect();
                div()
                    .w_full()
                    .py(px(4.))
                    .flex()
                    .when(rtl, |el| el.flex_row_reverse())
                    .children(cells)
            })
            .collect();
        let change = self.change;
        let wrong = stored_hex(&self.hex).is_none();
        div().w(px(dialog_width(window))).children(rows).child(
            div().pt(px(12.)).child(
                FormField::new("color-hex", self.hex)
                    .label("HEX")
                    .prefix("#")
                    .error(wrong)
                    .on_change(move |typed, window, cx| change(clean_hex(&typed), window, cx)),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{PRESETS, clean_hex, stored_hex};

    #[test]
    fn only_a_hex_that_names_a_colour_can_be_kept() {
        assert_eq!(clean_hex("#ff55001234"), "FF550012");
        assert_eq!(stored_hex("ff5500").as_deref(), Some("FFFF5500"));
        assert_eq!(
            stored_hex("80FF5500").as_deref(),
            Some("FFFF5500"),
            "the alpha of a pasted colour is dropped"
        );
        for wrong in ["", "FF55", "GG5500", "FF5500F", "ÿÿÿÿ"] {
            assert_eq!(stored_hex(wrong), None, "{wrong}");
        }
        assert!(PRESETS.iter().all(|(hex, _)| stored_hex(hex).is_some()));
    }
}

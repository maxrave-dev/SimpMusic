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

use crate::theme::{
    Appearance, Mode,
    color::{SEED, parse_hex},
};
use gpui_kit::Rgba;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub theme_mode: String,
    pub theme_color_source: String,
    pub custom_theme_color: String,
    pub text_size: String,
    pub system_font: bool,
    pub title_marquee: bool,
    pub liquid_glass: bool,
    pub liquid_glass_tint: f32,
    pub language: String,
    pub downloaded_only: bool,
    #[serde(default)]
    pub lyrics_offset_ms: i32,
    #[serde(default)]
    pub animated_lyrics_background: bool,
    #[serde(default)]
    pub lyrics_background_pulse: bool,
    #[serde(default)]
    pub mini_window_bounds: String,
    #[serde(default)]
    pub local_tracking: bool,
    #[serde(default)]
    pub signed_in: bool,
    /// A proxy or Secure DNS is set, which only the server follows.
    #[serde(default)]
    pub relay_covers: bool,
    /// The agent is there as a pet.
    #[serde(default)]
    pub pet: bool,
    #[serde(default)]
    pub pet_place: String,
}

impl Preferences {
    pub fn appearance(&self) -> Appearance {
        let seed = (self.theme_color_source == "CUSTOM")
            .then(|| parse_hex(&self.custom_theme_color))
            .flatten()
            .map(|c| {
                let c = Rgba::from(c);
                [c.r, c.g, c.b]
                    .into_iter()
                    .fold(0, |n, channel| (n << 8) | (channel * 255.).round() as u32)
            })
            .unwrap_or(SEED);
        Appearance {
            mode: match self.theme_mode.as_str() {
                "SYSTEM" => Mode::System,
                "LIGHT" => Mode::Light,
                "AMOLED" => Mode::Amoled,
                _ => Mode::Dark,
            },
            seed,
            text_scale: match self.text_size.as_str() {
                "SMALL" => 0.9,
                "LARGE" => 1.1,
                _ => 1.,
            },
            system_font: self.system_font,
            title_marquee: self.title_marquee,
            liquid_glass: self.liquid_glass,
            tint: self.liquid_glass_tint.clamp(0., 1.),
        }
    }
}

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

use gpui_kit::{Hsla, rgb, rgba};
use material_colors::{color::Rgb, dynamic_color::Variant, theme::ThemeBuilder};

pub const SEED: u32 = 0x8ecae6;
pub const DESKTOP_WINDOW_DARK: u32 = 0x000000;
pub const DESKTOP_WINDOW_LIGHT: u32 = 0xffffff;
pub const DESKTOP_PANEL_DARK: u32 = 0x121212;
pub const FAVORITE_COLOR: u32 = 0xff4081;
pub const FAVORITE_RED: u32 = 0xd10000;
pub const DOWNLOADED: u32 = 0x00a0cb;
pub const LYRIC_ACTIVE_COLOR: u32 = 0xffff00;
pub const OVERLAY: u32 = 0x24242432;
pub const BLACK_MORE_OVERLAY: u32 = 0x2424248f;
pub const LINK: u32 = 0x00b0ff;
pub const BADGE_LIGHT: u32 = 0xcccccc; // Badge.kt:55,68 (Compose Color.LightGray)
pub const LIVE_BADGE_RED: u32 = 0xcc0000; // AdapterItems.kt:1252
// SimpMusicChart.kt:50–52.
pub const CHART_FILL: u32 = 0x1a0f0f;
pub const CHART_FILL_LIGHT: u32 = 0xfbe6d4;
pub const CHART_BORDER: u32 = 0x3d2828;
pub const CHART_BORDER_LIGHT: u32 = 0xebcbb0;
pub const CHART_INK: u32 = 0xb8b8b8;
pub const CHART_INK_LIGHT: u32 = 0x5c3d2a;
pub const NEUTRAL_GRAY: u32 = 0x888888; // Scrollbar.jvm.kt:65 (Compose Color.Gray)

pub(crate) fn composite(foreground: Hsla, background: Hsla) -> Hsla {
    let f = gpui_kit::Rgba::from(foreground);
    let b = gpui_kit::Rgba::from(background);
    let alpha = f.a + b.a * (1. - f.a);
    let mix = |f_channel, b_channel| (f_channel * f.a + b_channel * b.a * (1. - f.a)) / alpha;
    gpui_kit::Rgba {
        r: mix(f.r, b.r),
        g: mix(f.g, b.g),
        b: mix(f.b, b.b),
        a: alpha,
    }
    .into()
}

pub(crate) fn lower_tone(ink: Hsla, tones: f64) -> Hsla {
    let c = gpui_kit::Rgba::from(ink);
    let mut hct = material_colors::hct::Hct::new(Rgb::new(
        (c.r * 255.).round() as u8,
        (c.g * 255.).round() as u8,
        (c.b * 255.).round() as u8,
    ));
    hct.set_tone((hct.get_tone() - tones).max(0.));
    let c = Rgb::from(hct);
    gpui_kit::rgb(u32::from(c.red) << 16 | u32::from(c.green) << 8 | u32::from(c.blue)).into()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Style {
    TonalSpot,
    Vibrant,
}

macro_rules! scheme {
    ($($field:ident),+ $(,)?) => {
        #[derive(Debug, PartialEq)]
        pub struct Scheme { $(pub $field: Hsla,)+ }

        impl From<&material_colors::scheme::Scheme> for Scheme {
            fn from(source: &material_colors::scheme::Scheme) -> Self {
                Self { $($field: rgb(source.$field.as_u32()).into(),)+ }
            }
        }

        impl Scheme {
            pub fn roles(&self) -> impl Iterator<Item = (&'static str, Hsla)> {
                [ $((stringify!($field), self.$field),)+ ].into_iter()
            }
        }
    };
}

scheme!(
    primary,
    on_primary,
    primary_container,
    on_primary_container,
    inverse_primary,
    secondary,
    on_secondary,
    secondary_container,
    on_secondary_container,
    tertiary,
    on_tertiary,
    tertiary_container,
    on_tertiary_container,
    background,
    on_background,
    surface,
    on_surface,
    surface_variant,
    on_surface_variant,
    surface_tint,
    inverse_surface,
    inverse_on_surface,
    error,
    on_error,
    error_container,
    on_error_container,
    outline,
    outline_variant,
    scrim,
    surface_bright,
    surface_dim,
    surface_container,
    surface_container_high,
    surface_container_highest,
    surface_container_low,
    surface_container_lowest,
    primary_fixed,
    primary_fixed_dim,
    on_primary_fixed,
    on_primary_fixed_variant,
    secondary_fixed,
    secondary_fixed_dim,
    on_secondary_fixed,
    on_secondary_fixed_variant,
    tertiary_fixed,
    tertiary_fixed_dim,
    on_tertiary_fixed,
    on_tertiary_fixed_variant,
);

impl Scheme {
    pub fn from_seed(seed: u32, dark: bool, style: Style) -> Self {
        let variant = match style {
            Style::TonalSpot => Variant::TonalSpot,
            Style::Vibrant => Variant::Vibrant,
        };
        let theme = ThemeBuilder::with_source(Rgb::from_u32(seed))
            .variant(variant)
            .build();
        Self::from(if dark {
            &theme.schemes.dark
        } else {
            &theme.schemes.light
        })
    }

    pub fn with_neutral_light_surfaces(mut self) -> Self {
        self.background = rgb(0xfafafa).into();
        self.on_background = rgb(0x1b1b1b).into();
        self.surface = rgb(0xfafafa).into();
        self.on_surface = rgb(0x1b1b1b).into();
        self.surface_variant = rgb(0xe2e2e2).into();
        self.on_surface_variant = rgb(0x474747).into();
        self.surface_tint = self.primary;
        self.surface_bright = rgb(0xffffff).into();
        self.surface_dim = rgb(0xdadada).into();
        self.surface_container_lowest = rgb(0xffffff).into();
        self.surface_container_low = rgb(0xf7f7f7).into();
        self.surface_container = rgb(0xf1f1f1).into();
        self.surface_container_high = rgb(0xececec).into();
        self.surface_container_highest = rgb(0xe6e6e6).into();
        self.outline = rgb(0x777777).into();
        self.outline_variant = rgb(0xc7c7c7).into();
        self.inverse_surface = rgb(0x303030).into();
        self.inverse_on_surface = rgb(0xf1f1f1).into();
        self
    }

    pub fn amoled(mut self) -> Self {
        self.background = rgb(0).into();
        self.surface = self.background;
        self.on_background = rgb(0xffffff).into();
        self.on_surface = self.on_background;
        self
    }
}

/// Compose's `lerp(Color, Color, Float)`: through Oklab, not sRGB.
pub fn lerp(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let (a, b) = (oklab(from.into()), oklab(to.into()));
    let [l, m, s] = {
        let [l, a, b] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        [
            l + 0.396_337_78 * a + 0.215_803_76 * b,
            l - 0.105_561_346 * a - 0.063_854_17 * b,
            l - 0.089_484_18 * a - 1.291_485_5 * b,
        ]
        .map(|root: f32| root * root * root)
    };
    let encode = |linear: f32| {
        let linear = linear.clamp(0., 1.);
        if linear <= 0.003_130_8 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1. / 2.4) - 0.055
        }
    };
    gpui_kit::Rgba {
        r: encode(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        g: encode(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
        b: encode(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        a: from.a + (to.a - from.a) * t,
    }
    .into()
}

fn oklab(color: gpui_kit::Rgba) -> [f32; 3] {
    let [r, g, b] = [color.r, color.g, color.b].map(|channel| {
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    let [l, m, s] = [
        0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b,
        0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b,
        0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b,
    ]
    .map(f32::cbrt);
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// A colour as YouTube writes it, alpha first.
pub fn packed(color: i64) -> Hsla {
    rgba((color as u32).rotate_left(8)).into()
}

pub fn parse_hex(hex: &str) -> Option<Hsla> {
    let hex = hex.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if !hex.bytes().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some(rgb(n).into()),
        8 => Some(rgba(n.rotate_left(8)).into()),
        _ => None,
    }
}

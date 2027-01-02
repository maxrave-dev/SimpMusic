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

use gpui_kit::{Hsla, Rgba};
use image::{Rgba as Pixel, RgbaImage};
use simpmusic_desktop::{
    i18n::{self, keys},
    palette,
    theme::color::{Scheme, Style, lerp, parse_hex},
};

fn hex(color: Hsla) -> u32 {
    let rgba = Rgba::from(color);
    [rgba.r, rgba.g, rgba.b]
        .into_iter()
        .fold(0, |value, channel| {
            (value << 8) | (channel * 255.).round() as u32
        })
}

#[test]
fn compose_default_roles_match_reference() {
    let s = Scheme::from_seed(0x8ecae6, true, Style::TonalSpot);
    assert_eq!(
        [
            s.primary,
            s.on_primary,
            s.primary_container,
            s.secondary_container,
            s.surface,
            s.surface_container,
            s.surface_container_high,
            s.surface_container_highest,
            s.on_surface,
            s.on_surface_variant,
            s.outline,
            s.outline_variant,
            s.error
        ]
        .map(hex),
        [
            0x8bd0ef, 0x003546, 0x004d64, 0x354a53, 0x0f1417, 0x1b2023, 0x262b2d, 0x303538,
            0xdfe3e7, 0xc0c8cd, 0x8a9297, 0x40484c, 0xffb4ab
        ]
    );
    let light = Scheme::from_seed(0x8ecae6, false, Style::TonalSpot).with_neutral_light_surfaces();
    assert_eq!(hex(light.background), 0xfafafa);
    assert_eq!(hex(light.surface_container), 0xf1f1f1);
    assert_eq!(light.surface_tint, light.primary);
    let primary = s.primary;
    let black = s.amoled();
    assert_eq!(
        [
            black.background,
            black.surface,
            black.on_background,
            black.on_surface
        ]
        .map(hex),
        [0, 0, 0xffffff, 0xffffff]
    );
    assert_eq!(primary, black.primary);
    assert_eq!(hex(parse_hex(" #ccff0000 ").unwrap()), 0xff0000);
    assert_eq!(parse_hex(" #ccff0000 ").unwrap().a, 204. / 255.);
    assert!(parse_hex("12345g").is_none());
}

#[test]
fn colours_blend_through_oklab_like_compose() {
    // From Ottosson's reference matrices; through sRGB the middle would be 6C203B.
    let (from, to) = (parse_hex("C8285A").unwrap(), parse_hex("10181C").unwrap());
    let steps = [0., 0.25, 0.5, 0.75, 1.].map(|t| hex(lerp(from, to, t)));
    assert_eq!(steps, [0xc8285a, 0x972b4a, 0x68293a, 0x3c222b, 0x10181c]);
    assert_eq!(lerp(from.opacity(0.6), from, 0.5).a, 0.8);
}

#[test]
fn library_labels_follow_language_and_cldr_categories() {
    assert_eq!(i18n::lookup("vi", keys::home), "Trang chủ");
    assert_ne!(
        i18n::lookup("zh-CN", keys::home),
        i18n::lookup("zh-TW", keys::home)
    );
    assert_eq!(i18n::lookup("vi", keys::podcasts), "Podcasts");
    assert_eq!(
        i18n::format("%2$d / %1$s (%2$d)", &["A".into(), "3".into()]),
        "3 / A (3)"
    );
    assert_eq!(
        i18n::plural("ru", keys::liked_songs_count, 2, &["2".into()]),
        "2 песни"
    );
    assert_eq!(
        i18n::plural("ru", keys::liked_songs_count, 11, &["11".into()]),
        "11 песен"
    );
    assert_eq!(
        i18n::plural("ar", keys::liked_songs_count, 2, &["2".into()]),
        "2 أغنيتان"
    );
    assert_eq!(
        i18n::plural("ar", keys::liked_songs_count, 5, &["5".into()]),
        "5 أغانٍ"
    );
}

#[test]
fn dominant_ignores_filtered_black_and_prefers_population() {
    let image = RgbaImage::from_fn(300, 100, |x, _| {
        Pixel(match x {
            0..200 => [0, 0, 0, 255],
            200..270 => [0, 128, 255, 255],
            _ => [0, 248, 0, 255],
        })
    });
    let swatches = palette::swatches(&image);
    assert_eq!(swatches.dominant.map(|swatch| swatch.rgb), Some(0x0080f8));
    assert_eq!(
        palette::artwork_seed(&RgbaImage::from_pixel(160, 160, Pixel([55, 128, 240, 255]))),
        0x3780f0
    );
}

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

//! The built-in curves by name, and how the name of a curve is read back off it (EqualizerPresets.kt). Nothing
//! stores which preset is on: moving a band drops its name, putting it back brings the name back.

use super::equalizer::BANDS;

type Bands = [f32; BANDS.len()];

pub const PRESETS: [(&str, Bands); 22] = [
    ("Flat", [0.; 10]),
    ("Acoustic", [4., 4., 3., 1., 1.5, 1.5, 3., 3.5, 3., 1.5]),
    ("Bass booster", [6., 5.5, 4.5, 2.5, 0.5, 0., 0., 0., 0., 0.]),
    (
        "Bass reducer",
        [-6., -5.5, -4.5, -2.5, -0.5, 0., 0., 0., 0., 0.],
    ),
    (
        "Classical",
        [4.5, 3.5, 3., 2.5, -1.5, -1.5, 0., 2., 3., 3.5],
    ),
    ("Dance", [5., 6., 3.5, 0., 2., 3., 4., 4., 3., 0.]),
    ("Deep", [6., 5., 3., 1.5, 3., 2., 0.5, -2.5, -4., -5.]),
    ("Electronic", [5., 4.5, 1.5, 0., -1.5, 2., 1., 1.5, 4.5, 5.]),
    ("HipHop", [6., 5., 1.5, 3., -1., -1., 1.5, -1., 2., 3.]),
    ("Jazz", [4., 3., 1.5, 2., -1.5, -1.5, 0., 1.5, 3., 4.]),
    ("Latin", [5., 3., 0., 0., -1.5, -1.5, -1.5, 0., 3., 5.]),
    ("Loudness", [6., 5., 0., 0., -2., 0., -1., -5., 5., 1.]),
    ("Lounge", [-3., -1.5, -0.5, 1.5, 4., 2.5, 0., -1.5, 2., 1.]),
    ("Piano", [3., 2., 0., 2.5, 3., 1., 2., 4., 3., 3.]),
    ("Pop", [-1.5, -1., 0., 2., 4., 4., 2., 0., -1., -1.5]),
    ("RnB", [5.5, 6., 4.5, 1., -2.5, -1., 2.5, 3., 3.5, 4.]),
    ("Rock", [5., 4., 3., 1.5, -0.5, -1., 0.5, 3., 4., 4.5]),
    (
        "Small speakers",
        [6., 5., 3.5, 2., 0., -0.5, 0., 1.5, 2.5, 2.],
    ),
    (
        "Spoken word",
        [-4., -3.5, -2., 0., 3., 4.5, 5., 4., 2., -1.],
    ),
    (
        "Treble booster",
        [0., 0., 0., 0., 0., 0., 2.5, 4.5, 5.5, 6.],
    ),
    (
        "Treble reducer",
        [0., 0., 0., 0., 0., 0., -2.5, -4.5, -5.5, -6.],
    ),
    (
        "Vocal booster",
        [-2.5, -3., -2.5, 1.5, 4., 4., 3.5, 2., 0., -1.5],
    ),
];

/// The preamp that makes room for the loudest band, so that no preset clips by itself.
pub fn headroom(bands: &[f32]) -> f32 {
    -bands.iter().copied().fold(0., f32::max)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Whether two curves are one. A flat one is stored as nothing at all, so a band that is not there is flat.
pub fn same_curve(curve: &[f32], other: &[f32]) -> bool {
    let gain = |curve: &[f32], band| curve.get(band).copied().unwrap_or_default();
    (0..BANDS.len()).all(|band| near(gain(curve, band), gain(other, band)))
}

/// Built-in presets go by their curve alone.
pub fn preset_for(bands: &[f32]) -> Option<usize> {
    PRESETS
        .iter()
        .position(|(_, curve)| same_curve(curve, bands))
}

/// A preset of the listener's own was saved with its preamp, and is not itself without it.
pub fn is_saved(saved: (&[f32], f32), bands: &[f32], preamp: f32) -> bool {
    same_curve(saved.0, bands) && near(saved.1, preamp)
}

/// The headphone a stored profile names, for as long as the curve is still the one it brought: `name\ngain,gain,…`.
pub fn headphone_for<'a>(stored: &'a str, bands: &[f32]) -> Option<&'a str> {
    let (label, gains) = stored.split_once('\n')?;
    let gains: Vec<f32> = gains
        .split(',')
        .filter_map(|gain| gain.trim().parse().ok())
        .collect();
    (!label.trim().is_empty() && !gains.is_empty() && same_curve(bands, &gains)).then_some(label)
}

#[cfg(test)]
mod tests {
    use super::{PRESETS, headphone_for, headroom, is_saved, preset_for};

    #[test]
    fn a_built_in_curve_is_recognised_by_its_bands() {
        for (index, (name, bands)) in PRESETS.iter().enumerate() {
            assert_eq!(preset_for(bands), Some(index), "{name} is not itself");
        }
        let mut moved = PRESETS[5].1;
        moved[3] += 1.;
        assert_eq!(preset_for(&moved), None);
        moved[3] -= 1.005;
        assert_eq!(preset_for(&moved), Some(5), "a rounding away is still it");
        assert_eq!(preset_for(&[]), Some(0), "nothing stored is flat");
    }

    #[test]
    fn a_preset_makes_room_for_its_loudest_band() {
        assert_eq!(headroom(&PRESETS[1].1), -4.);
        assert_eq!(headroom(&PRESETS[3].1), 0., "one that only cuts needs none");
        assert_eq!(headroom(&PRESETS[0].1), 0.);
    }

    #[test]
    fn ones_own_preset_needs_its_preamp_as_well() {
        let bands = PRESETS[2].1;
        assert!(is_saved((&bands, -3.), &bands, -3.));
        assert!(!is_saved((&bands, -3.), &bands, -6.));
        assert!(!is_saved((&PRESETS[1].1, -3.), &bands, -3.));
        assert!(
            !is_saved((&[], -3.), &bands, -3.),
            "a flat one of one's own"
        );
    }

    #[test]
    fn a_headphone_keeps_its_name_only_with_its_curve() {
        let stored = "HD 600 · oratory1990\n1.5,-2,0";
        assert_eq!(
            headphone_for(stored, &[1.5, -2., 0., 0.]),
            Some("HD 600 · oratory1990")
        );
        assert_eq!(headphone_for(stored, &[1.5, -2., 0., 1.]), None);
        assert_eq!(headphone_for(stored, &[]), None, "after a reset");
        for nothing in ["", "HD 600", "\n1,2", "HD 600\n"] {
            assert_eq!(headphone_for(nothing, &[0.; 10]), None, "{nothing:?}");
        }
    }
}

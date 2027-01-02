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

const TARGET: f32 = 180.; // BrowseScreen.kt:114–117: the cover height a row aims for, and a card's own padding.
const PADDING: f32 = 20.;

/// A card of a row, by its place in the page, and how wide it is.
pub(super) type Placed = (usize, f32);

/// Packs covers of these shapes (width over height) into rows that fill `width`, `gap` apart. All covers of a row
/// are as high as each other. A row ends where one more card would take it further under the height it aims for
/// than leaving that card out keeps it above; the last keeps that height instead of stretching.
pub(super) fn justify(shapes: &[f32], width: f32, gap: f32) -> Vec<Vec<Placed>> {
    // How high the covers of these cards are once they fill the row.
    let height = |row: &[usize]| {
        let fixed = PADDING * row.len() as f32 + gap * (row.len() - 1) as f32;
        ((width - fixed) / row.iter().map(|&card| shapes[card]).sum::<f32>()).max(1.)
    };
    let place = |row: &[usize], height: f32| {
        row.iter()
            .map(|&card| (card, PADDING + shapes[card] * height))
            .collect()
    };
    let mut rows = Vec::new();
    let mut row: Vec<usize> = Vec::new();
    for card in 0..shapes.len() {
        row.push(card);
        let with = height(&row);
        if with > TARGET {
            continue;
        }
        let before = &row[..row.len() - 1];
        if !before.is_empty() && height(before) - TARGET < TARGET - with {
            rows.push(place(before, height(before)));
            row = vec![card];
        } else {
            rows.push(place(&row, with));
            row.clear();
        }
    }
    if !row.is_empty() {
        rows.push(place(&row, height(&row).min(TARGET)));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::justify;

    const SQUARE: f32 = 1.;
    const VIDEO: f32 = 16. / 9.;

    fn counts(shapes: &[f32], width: f32) -> Vec<usize> {
        justify(shapes, width, 10.).iter().map(Vec::len).collect()
    }

    #[test]
    fn a_wider_page_puts_more_covers_in_a_row() {
        let squares = [SQUARE; 14];
        assert_eq!(counts(&squares, 380.), [2; 7]);
        assert_eq!(counts(&squares, 676.), [3, 3, 3, 3, 2]);
        assert_eq!(counts(&squares, 1180.), [6, 6, 2]);
        assert_eq!(counts(&squares, 1880.), [9, 5]);
        // Too narrow for one: a card a row, and never narrower than its padding.
        assert!(
            justify(&squares, 10., 10.)
                .iter()
                .all(|row| row.len() == 1 && row[0].1 == 21.)
        );
    }

    #[test]
    fn full_rows_reach_both_edges_with_covers_as_high_as_each_other() {
        let shapes = [
            SQUARE, VIDEO, SQUARE, VIDEO, VIDEO, SQUARE, SQUARE, SQUARE, VIDEO, SQUARE, VIDEO,
        ];
        for width in [676., 860., 1180., 1884.] {
            let rows = justify(&shapes, width, 10.);
            let placed: Vec<usize> = rows.iter().flatten().map(|(card, _)| *card).collect();
            assert_eq!(placed, (0..shapes.len()).collect::<Vec<_>>());
            for (index, row) in rows.iter().enumerate() {
                let heights: Vec<f32> = row
                    .iter()
                    .map(|(card, width)| (width - 20.) / shapes[*card])
                    .collect();
                assert!(heights.iter().all(|h| (h - heights[0]).abs() < 0.01));
                let used =
                    row.iter().map(|(_, width)| width).sum::<f32>() + 10. * (row.len() - 1) as f32;
                if index + 1 < rows.len() {
                    assert!((used - width).abs() < 0.01, "{used} of {width}");
                } else {
                    assert!(used <= width + 0.01 && heights[0] <= 180.);
                }
            }
        }
    }
}

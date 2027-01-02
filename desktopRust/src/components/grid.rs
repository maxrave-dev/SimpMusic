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

use super::kept::Stood;
use gpui_kit::{ListAlignment, ListState, Pixels, px};
use std::rc::Rc;

/// As many columns at least `min` wide as fit, one at the least (GridCells.Adaptive).
pub fn adaptive(width: f32, min: f32, gap: f32) -> usize {
    ((width + gap) / (min + gap)).floor().max(1.) as usize
}

/// The library's grids: the number of columns that brings a cell closest to 170 (LibraryGridCells).
pub fn library_columns(width: f32) -> usize {
    (width / 170.).round().max(3.) as usize
}

/// A list of rows of cells, one cell in each of a plain list. When the rows break elsewhere, the cell that stood
/// at the top still does, as a LazyGridState keeps it.
#[derive(Clone)]
pub struct Grid {
    pub list: ListState,
    /// The cell each row begins with.
    starts: Rc<[usize]>,
    width: Pixels,
    stood: Rc<Stood>,
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            // Rows a little below the edge are measured too, so the end of the page is never missed.
            list: ListState::new(0, ListAlignment::Top, px(64.)),
            starts: Rc::default(),
            width: px(0.),
            stood: Rc::default(),
        }
    }
}

impl Grid {
    /// Whether it has scrolled since this was asked last, which is once a frame.
    pub fn moved(&self) -> bool {
        self.stood.moved(&self.list)
    }

    /// `cells` says how many cells each row holds. Until a row has been seen it counts as `height` tall, for the
    /// scrollbar and for a wheel turned further than the rows next to these.
    pub fn lay(&mut self, cells: impl IntoIterator<Item = usize>, height: f32) {
        let height = px(height);
        let mut next = 0;
        let starts: Rc<[usize]> = cells
            .into_iter()
            .map(|count| {
                next += count;
                next - count
            })
            .collect();
        if starts != self.starts {
            let mut top = self.list.logical_scroll_top();
            top.item_ix = row_of(&self.starts, &starts, top.item_ix);
            self.list.reset_with_uniform_height(starts.len(), height);
            self.list.scroll_to(top);
            self.starts = starts;
        }
        // A list forgets every height when it is laid out at another width.
        let width = self.list.viewport_bounds().size.width;
        if std::mem::replace(&mut self.width, width) != width {
            let _ = self.list.clone().with_uniform_item_height(height);
        }
    }
}

/// The new row that holds the first cell of `row`.
fn row_of(before: &[usize], after: &[usize], row: usize) -> usize {
    before.get(row).map_or(0, |cell| {
        after
            .partition_point(|start| start <= cell)
            .saturating_sub(1)
    })
}

#[cfg(test)]
mod tests {
    use super::{adaptive, library_columns, row_of};

    #[test]
    fn columns_follow_the_width_of_the_page() {
        // MoreAlbumsScreen.kt: 170 at the least, 10 apart.
        assert_eq!(
            [100., 349., 350., 1180.].map(|width| adaptive(width, 170., 10.)),
            [1, 1, 2, 6]
        );
        // GridLibraryPlaylist.kt: closest to 170, never under three.
        assert_eq!([300., 594., 596., 1190.].map(library_columns), [3, 3, 4, 7]);
    }

    #[test]
    fn another_number_of_columns_keeps_the_cell_at_the_top() {
        // A header, then twelve cells in fours, then in threes.
        let (fours, threes) = ([0, 1, 5, 9], [0, 1, 4, 7, 10]);
        assert_eq!(row_of(&fours, &threes, 0), 0);
        assert_eq!(row_of(&fours, &threes, 2), 2);
        assert_eq!(row_of(&fours, &threes, 3), 3);
        assert_eq!(row_of(&[], &threes, 0), 0);
    }
}

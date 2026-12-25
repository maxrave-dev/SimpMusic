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

use std::borrow::Cow;

const GAP: f32 = 8.;
const PADDING: f32 = 10.;
const ANCHOR: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arrangement {
    pub(super) large: f32,
    pub(super) large_count: usize,
    pub(super) small: f32,
    pub(super) small_count: usize,
    centered: bool,
}

impl Arrangement {
    pub(super) fn new(width: f32, count: usize) -> Self {
        let target = (0.74 * width).min(360.);
        let centered = count >= 3;
        let mut small_count = if centered {
            2
        } else if count == 2 {
            1
        } else {
            0
        };
        if width < (40. * small_count as f32 + 50.) {
            small_count = 0;
        }
        if target <= 0. || count <= 1 {
            return Self {
                large: width,
                large_count: 1,
                small: 0.,
                small_count: 0,
                centered: false,
            };
        }
        let min = ((width - 40. * small_count as f32) / target)
            .floor()
            .max(1.) as usize;
        let max = (width / target).ceil() as usize;
        // Material Arrangement.kt, specialized to the hero's zero medium items.
        let mut best = None;
        for (rank, large_count) in (min..=max).rev().enumerate() {
            let available = width - GAP * (large_count + small_count - 1) as f32;
            let small = if small_count == 0 {
                0.
            } else {
                ((available - target * large_count as f32) / small_count as f32).clamp(40., 56.)
            };
            let large = (available - small * small_count as f32) / large_count as f32;
            if large <= small {
                continue;
            }
            let cost = (large - target).abs() * (rank + 1) as f32;
            if best.is_none_or(|(best_cost, _)| cost < best_cost) {
                best = Some((
                    cost,
                    Self {
                        large,
                        large_count,
                        small,
                        small_count,
                        centered: centered && count >= large_count + small_count,
                    },
                ));
            }
        }
        best.map_or(
            Self {
                large: width,
                large_count: 1,
                small: 0.,
                small_count: 0,
                centered: false,
            },
            |(_, a)| a,
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Keyline {
    size: f32,
    at: f32,
    unadjusted: f32,
}
pub(super) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
impl Keyline {
    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            size: mix(self.size, to.size, t),
            at: mix(self.at, to.at, t),
            unadjusted: mix(self.unadjusted, to.unadjusted, t),
        }
    }
}

#[derive(Debug)]
pub(super) struct Strategy {
    pub(super) arrangement: Arrangement,
    pub(super) width: f32,
    pub(super) count: usize,
    normal: Vec<Keyline>,
    pub(super) start: Vec<Keyline>,
    end: Vec<Keyline>,
    start_distance: f32,
    end_distance: f32,
}
impl Strategy {
    pub(super) fn new(width: f32, count: usize) -> Self {
        let a = Arrangement::new(width, count);
        let small_before = if a.centered { a.small_count / 2 } else { 0 };
        let small_after = a.small_count - small_before;
        let regular_left = small_before as f32 * (a.small + GAP);
        let total = a.small_count + a.large_count;
        let run = |small_before: usize, reduction: f32, left: f32| {
            let mut at = left - (ANCHOR - reduction).max(0.) - GAP;
            (0..total + 2)
                .map(|i| {
                    let size = if i == 0 || i == total + 1 {
                        ANCHOR
                    } else if i <= small_before || i > small_before + a.large_count {
                        a.small
                    } else {
                        a.large
                    };
                    let size = (size - reduction).max(0.5);
                    let center = at + size / 2.;
                    at += size + GAP;
                    Keyline {
                        size,
                        at: center,
                        unadjusted: 0.,
                    }
                })
                .collect::<Vec<_>>()
        };
        let unadjusted = |i: usize, pivot: usize, center: f32| {
            center + (i as f32 - pivot as f32) * (a.large + GAP)
        };
        let mut normal = run(
            small_before,
            0.,
            regular_left - small_before as f32 * (a.small + GAP),
        );
        let mut start = run(0, PADDING / total as f32, PADDING.min(width * 0.25));
        let mut end = run(a.small_count, PADDING / total as f32, 0.);
        let first_end_center = width - a.large / 2. - (a.large_count - 1) as f32 * (a.large + GAP);
        for i in 0..total + 2 {
            normal[i].unadjusted = unadjusted(i, small_before + 1, regular_left + a.large / 2.);
            start[i].unadjusted = unadjusted(i, 1, a.large / 2.);
            end[i].unadjusted = unadjusted(i, a.small_count + 1, first_end_center);
        }
        Self {
            arrangement: a,
            width,
            count,
            normal,
            start,
            end,
            start_distance: (small_before as f32 * (a.large - a.small)).max(PADDING),
            end_distance: (small_after as f32 * (a.large - a.small)).max(PADDING),
        }
    }
    pub(super) fn pitch(&self) -> f32 {
        self.arrangement.large + GAP
    }
    pub(super) fn limit(&self) -> f32 {
        if self.count <= 1 {
            0.
        } else {
            (self.count as f32 * self.pitch() - GAP - self.width).max(0.)
        }
    }
    pub(super) fn snap(&self, index: usize) -> f32 {
        let a = self.arrangement;
        let start_steps = if a.centered { a.small_count / 2 } else { 0 };
        let end_steps = a.small_count - start_steps;
        let index = index.min(self.count.saturating_sub(1));
        let offset = if index >= (self.count.saturating_sub(1)).saturating_sub(end_steps)
            && self.count > a.large_count
        {
            if index == self.count - 1 {
                self.width - a.large
            } else {
                self.normal[start_steps + a.large_count].unadjusted - a.large / 2.
            }
        } else if index == 0 {
            0.
        } else {
            self.normal[start_steps + 1].unadjusted - a.large / 2.
        };
        (index as f32 * self.pitch() - offset).clamp(0., self.limit())
    }
    /// The next item `by` one its way that rests anywhere else: the ones at the ends rest in the same place.
    pub(super) fn next(&self, index: usize, by: isize) -> usize {
        let (last, at) = (self.count.saturating_sub(1), self.snap(index));
        let mut next = index.saturating_add_signed(by).min(last);
        while next != 0 && next != last && (self.snap(next) - at).abs() < 0.5 {
            next = next.saturating_add_signed(by);
        }
        next
    }
    pub(super) fn first_for_offset(&self, offset: f32) -> usize {
        let i = (offset / self.pitch()).floor() as usize;
        (i.saturating_sub(1)
            ..=(i + self.arrangement.large_count + self.arrangement.small_count + 2)
                .min(self.count.saturating_sub(1)))
            .min_by(|&a, &b| {
                (offset - self.snap(a))
                    .abs()
                    .total_cmp(&(offset - self.snap(b)).abs())
            })
            .unwrap_or(0)
    }
    pub(super) fn drawn_keylines(&self, offset: f32) -> Cow<'_, [Keyline]> {
        if offset == 0. {
            return Cow::Borrowed(&self.start);
        }
        let limit = self.limit();
        let end_at = (limit - self.end_distance).max(0.);
        let (from, to, t) = if offset > end_at && limit > 0. {
            (
                if end_at == 0. {
                    &self.start
                } else {
                    &self.normal
                },
                &self.end,
                (offset - end_at) / (limit - end_at),
            )
        } else if offset < self.start_distance {
            (&self.start, &self.normal, offset / self.start_distance)
        } else {
            return Cow::Borrowed(&self.normal);
        };
        Cow::Owned(from.iter().zip(to).map(|(&a, &b)| a.mix(b, t)).collect())
    }
    pub(super) fn geometry(
        &self,
        keylines: &[Keyline],
        index: usize,
        offset: f32,
    ) -> (f32, f32, bool) {
        if self.count == 1 {
            return (
                PADDING.min(self.width * 0.25),
                (self.width - 2. * PADDING).max(self.width * 0.5),
                true,
            );
        }
        let unadjusted = index as f32 * self.pitch() + self.arrangement.large / 2. - offset;
        let after = keylines
            .partition_point(|k| k.unadjusted < unadjusted)
            .min(keylines.len() - 1);
        let before = after.saturating_sub(1);
        let (a, b) = (keylines[before], keylines[after]);
        let line = if unadjusted < a.unadjusted || unadjusted > b.unadjusted {
            let nearest = if unadjusted < a.unadjusted { a } else { b };
            Keyline {
                at: nearest.at + (unadjusted - nearest.unadjusted) / nearest.size.max(1.),
                ..nearest
            }
        } else if before == after {
            a
        } else {
            a.mix(
                b,
                (unadjusted - a.unadjusted) / (b.unadjusted - a.unadjusted),
            )
        };
        let percent = (line.size - ANCHOR) / (self.arrangement.large - ANCHOR).max(1.);
        (line.at - line.size / 2., line.size, percent > 0.9)
    }
}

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
//! Versions as releases are named (VersionManager.kt).

use std::cmp::Ordering;

/// This build's own, without the mark of a development build.
pub fn current() -> &'static str {
    env!("SIMPMUSIC_VERSION").trim_end_matches("-dev")
}

/// Whether the release called `tag` is to be offered to a build of version `current`: not when it is this very
/// version, nor when the build is ahead of it. A hotfix ("2.3.0-hf") has the numbers of what it fixes, so only its
/// name tells it apart. GitHub's tags start with a "v" and F-Droid's do not.
pub fn is_newer(tag: &str, current: &str) -> bool {
    let tag = tag.trim();
    let release = tag.strip_prefix('v').unwrap_or(tag);
    release != current && compare(current, release) != Ordering::Greater
}

/// Number by number, whatever follows a dash left out.
pub fn compare(a: &str, b: &str) -> Ordering {
    let numbers = |version: &str| -> Vec<u32> {
        version
            .split('-')
            .next()
            .unwrap_or_default()
            .split('.')
            .map(|part| part.trim().parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (numbers(a), numbers(b));
    let at = |parts: &[u32], index: usize| parts.get(index).copied().unwrap_or(0);
    (0..a.len().max(b.len()))
        .map(|index| at(&a, index).cmp(&at(&b, index)))
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::{compare, is_newer};
    use std::cmp::Ordering;

    #[test]
    fn versions_are_compared_by_their_numbers() {
        for (a, b, order) in [
            ("2.10.0", "2.9.0", Ordering::Greater),
            ("2.9", "2.9.0", Ordering::Equal),
            ("2.9.0-hf", "2.9.0", Ordering::Equal),
            ("2.8.9", "2.9", Ordering::Less),
            ("0", "2.9.0", Ordering::Less),
        ] {
            assert_eq!(compare(a, b), order, "{a} {b}");
        }
    }

    #[test]
    fn only_a_release_this_build_is_not_ahead_of_is_offered() {
        for (tag, current, offered) in [
            ("v2.10.0", "2.9.0", true),
            ("2.10.0", "2.9.0", true),
            (" v2.10.0 ", "2.9.0", true),
            // The channels name the same release with and without the "v".
            ("v2.9.0", "2.9.0", false),
            ("2.9.0", "2.9.0", false),
            // A development build runs ahead of the latest release.
            ("v2.9.0", "2.10.0", false),
            // Its numbers are the same, its name is not.
            ("v2.9.0-hf", "2.9.0", true),
            ("v2.9.0", "2.9.0-beta", true),
        ] {
            assert_eq!(is_newer(tag, current), offered, "{tag} for {current}");
        }
    }
}

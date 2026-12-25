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

use crate::t;

/// The tabs of the page, as LibraryChipType orders them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Chip {
    Yours,
    Wrapped,
    Charts,
    YouTube,
    Local,
    Favorite,
    Downloaded,
    Podcasts,
}

impl Chip {
    pub(super) const ALL: [Self; 8] = [
        Self::Yours,
        Self::Wrapped,
        Self::Charts,
        Self::YouTube,
        Self::Local,
        Self::Favorite,
        Self::Downloaded,
        Self::Podcasts,
    ];

    /// The name it is kept under, and goes by in a link.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Yours => "your_library",
            Self::Wrapped => "wrapped",
            Self::Charts => "chart",
            Self::YouTube => "youtube_music_playlist",
            Self::Local => "local_playlist",
            Self::Favorite => "favorite_playlist",
            Self::Downloaded => "downloaded_playlist",
            Self::Podcasts => "favorite_podcast",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        // Mix for you has a tab of its own now; a kept name of its old chip leads to the first one.
        if name == "youtube_mix_for_you" {
            return Some(Self::Yours);
        }
        Self::ALL.into_iter().find(|chip| chip.name() == name)
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Yours => t!(your_library),
            Self::Wrapped => t!(wrapped),
            Self::Charts => t!(simpmusic_charts),
            Self::YouTube => t!(your_youtube_playlists),
            Self::Local => t!(your_playlists),
            Self::Favorite => t!(favorite_playlists),
            Self::Downloaded => t!(downloaded_playlists),
            Self::Podcasts => t!(favorite_podcasts),
        }
    }

    /// Whether the row of chips has it for this user.
    pub(super) fn offered(self, signed_in: bool, local_tracking: bool) -> bool {
        match self {
            Self::YouTube => signed_in,
            Self::Wrapped => local_tracking,
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Chip;

    fn offered(signed_in: bool, local_tracking: bool) -> Vec<Chip> {
        Chip::ALL
            .into_iter()
            .filter(|chip| chip.offered(signed_in, local_tracking))
            .collect()
    }

    #[test]
    fn youtube_needs_an_account_and_wrapped_needs_tracking() {
        assert_eq!(offered(true, true), Chip::ALL);
        let neither = offered(false, false);
        assert_eq!(neither.len(), 6);
        assert!(!neither.contains(&Chip::YouTube) && !neither.contains(&Chip::Wrapped));
        assert!(offered(true, false).contains(&Chip::YouTube));
        assert!(!offered(true, false).contains(&Chip::Wrapped));
        assert!(offered(false, true).contains(&Chip::Wrapped));
        assert!(!offered(false, true).contains(&Chip::YouTube));
    }

    #[test]
    fn a_kept_name_brings_its_chip_back() {
        for chip in Chip::ALL {
            assert_eq!(Chip::named(chip.name()), Some(chip));
        }
        assert_eq!(Chip::named("youtube_mix_for_you"), Some(Chip::Yours));
        assert_eq!(Chip::named("something_else"), None);
    }
}

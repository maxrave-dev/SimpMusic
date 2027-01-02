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

use gpui_kit::*;
use std::borrow::Cow;

mod generated;
pub use generated::{ICONS, Icon};

impl Icon {
    pub fn name(self) -> &'static str {
        ICONS[self as usize].1
    }

    pub fn color(self, tint: Hsla) -> Hsla {
        match self {
            Self::BaselineDownloaded => rgb(crate::theme::color::DOWNLOADED).into(),
            Self::BaselineFavorite24 => rgb(crate::theme::color::FAVORITE_RED).into(),
            _ => tint,
        }
    }
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "playlist-monochrome" {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/playlist-monochrome.svg"
            ))));
        }
        // The app's logo in one colour (mono.xml).
        if path == "mono" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/mono.svg"))));
        }
        #[cfg(feature = "hot")]
        if let Some(picture) = crate::components::dev_tools::picture(path) {
            return Ok(Some(Cow::Borrowed(picture)));
        }
        Ok(ICONS
            .iter()
            .find_map(|&(_, name, bytes)| (name == path).then_some(Cow::Borrowed(bytes))))
    }

    fn list(&self, prefix: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter_map(|&(_, name, _)| name.starts_with(prefix).then_some(name.into()))
            .collect())
    }
}

pub fn icon(name: Icon, size: f32, color: impl Into<Hsla>) -> Svg {
    svg()
        .path(name.name())
        .size(px(size))
        .flex_shrink_0()
        .text_color(name.color(color.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[::core::prelude::v1::test]
    fn icon_assets_and_inventory_are_bijective() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
        let files: BTreeSet<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|path| {
                let path = path.unwrap().path();
                assert_eq!(path.extension().unwrap(), "svg");
                path.file_stem().unwrap().to_str().unwrap().to_owned()
            })
            .collect();
        let names: BTreeSet<_> = ICONS
            .iter()
            .map(|&(icon, name, bytes)| {
                assert_eq!(icon.name(), name);
                assert_eq!(Assets.load(name).unwrap().unwrap().as_ref(), bytes);
                assert!(bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml"));
                name.to_owned()
            })
            .collect();
        assert_eq!(files, names);
        assert_eq!(names.len(), ICONS.len());
    }
}

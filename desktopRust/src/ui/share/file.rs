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

//! Puts a picture where ShareImage.jvm.kt does.

use crate::{components::share::SharedPicture, t, ui::session};
use gpui_kit::*;
use std::{
    env, fs,
    hash::{BuildHasher as _, Hasher as _, RandomState},
    path::PathBuf,
};

/// Where the tests have pictures written instead of the reader's own folder.
struct Folder(PathBuf);
impl Global for Folder {}

#[cfg(feature = "capture")]
pub fn save_into(folder: PathBuf, cx: &mut App) {
    cx.set_global(Folder(folder));
}

fn downloads(cx: &App) -> Option<PathBuf> {
    cx.try_global::<Folder>()
        .map(|folder| folder.0.clone())
        .or_else(|| Some(env::home_dir()?.join("Downloads")))
}

/// A name of its own for each picture: `<stem>_123456.png`.
pub(crate) fn name(stem: &str) -> String {
    let random = RandomState::new().build_hasher().finish();
    format!("{stem}_{}.png", 100_000 + random % 899_999)
}

fn write(folder: Option<PathBuf>, file: &str, bytes: &[u8]) -> anyhow::Result<PathBuf> {
    let folder = folder.ok_or_else(|| anyhow::anyhow!("There is no home folder"))?;
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(file), bytes)?;
    Ok(folder)
}

/// Writes what `make` returns to the Downloads folder and opens that. False when it could not.
pub(crate) fn save(
    file: String,
    make: impl FnOnce() -> anyhow::Result<Vec<u8>> + Send + 'static,
    cx: &mut App,
) -> Task<bool> {
    let folder = downloads(cx);
    let written = cx
        .background_executor()
        .spawn(async move { write(folder, &file, &make()?) });
    cx.spawn(async move |cx| {
        let folder = written.await;
        if let Ok(folder) = &folder {
            cx.update(|cx| cx.open_with_system(folder));
        }
        folder.is_ok()
    })
}

/// Writes the picture to the Downloads folder and says so; `and_show` opens the folder instead, which is as near
/// to a share sheet as a computer has. The task ends with it.
pub(crate) fn send(
    picture: &SharedPicture,
    file: &str,
    and_show: bool,
    window: &Window,
    cx: &mut App,
) -> Task<()> {
    let png = picture.png(window.scale_factor(), cx);
    let folder = downloads(cx);
    let file = file.to_owned();
    let written = cx
        .background_executor()
        .spawn(async move { write(folder, &file, &png.await?) });
    cx.spawn(async move |cx| {
        let written = written.await;
        cx.update(|cx| match (written, and_show) {
            (Ok(folder), true) => cx.open_with_system(&folder),
            (Ok(_), false) => session::toast(t!(share_lyrics_saved_desktop), cx),
            (Err(_), true) => session::toast(t!(share_lyrics_share_failed), cx),
            (Err(_), false) => session::toast(t!(share_lyrics_save_failed), cx),
        });
    })
}

#[cfg(test)]
mod tests {
    use super::name;

    #[test]
    fn every_picture_gets_a_name_of_six_figures() {
        let names: Vec<_> = (0..20).map(|_| name("SimpMusic_share")).collect();
        for name in &names {
            let number = name
                .strip_prefix("SimpMusic_share_")
                .and_then(|name| name.strip_suffix(".png"))
                .and_then(|number| number.parse::<u32>().ok());
            assert!(number.is_some_and(|number| (100_000..999_999).contains(&number)));
        }
        assert!(names.iter().any(|name| *name != names[0]));
    }
}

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

//! What the window shows before the server answers: the library and the look the app had last. The server reads the real
//! ones, which take these off the screen again, but it is a Java program and needs a moment to start.

use crate::artwork::cache_folder;
use serde::de::DeserializeOwned;
use std::{fs, path::PathBuf, sync::OnceLock};

pub const LIBRARY: &str = "library";
pub const PREFERENCES: &str = "preferences";

/// Only the app itself sets it: a check is to find nothing of the one before.
static FOLDER: OnceLock<PathBuf> = OnceLock::new();

pub fn install() {
    if let Some(folder) = cache_folder() {
        let _ = FOLDER.set(folder.join("simpmusic-last-start"));
    }
}

pub fn read<T: DeserializeOwned>(name: &str) -> Option<T> {
    let file = fs::read(FOLDER.get()?.join(name)).ok()?;
    serde_json::from_slice(&file).ok()
}

pub fn keep(name: &str, json: &str) {
    let Some(folder) = FOLDER.get() else {
        return;
    };
    let file = folder.join(name);
    if fs::read(&file).is_ok_and(|kept| kept == json.as_bytes()) {
        return;
    }
    let new = folder.join(format!("{name}.new"));
    // Without it the next start is only as slow as the first.
    let _ = fs::create_dir_all(folder)
        .and_then(|()| fs::write(&new, json))
        .and_then(|()| fs::rename(&new, &file));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::library::Library;

    #[test]
    fn the_last_library_comes_back_and_a_damaged_one_does_not() {
        let folder =
            std::env::temp_dir().join(format!("simpmusic-last-start-{}", std::process::id()));
        FOLDER.set(folder.clone()).unwrap();
        assert!(read::<Library>(LIBRARY).is_none());
        keep(
            LIBRARY,
            r#"{"favorite":8,"downloaded":0,"mostPlayed":7,"items":[],"collapsed":true,"showAnalytics":true,"showMixForYou":false}"#,
        );
        let library = read::<Library>(LIBRARY).unwrap();
        assert!(library.favorite == 8 && library.collapsed);
        keep(LIBRARY, r#"{"favorite":9"#);
        assert!(read::<Library>(LIBRARY).is_none());
        fs::remove_dir_all(folder).unwrap();
    }
}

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

//! What a window that takes the place of another finds as that one left it (run.sh --hot).

use super::screen::Screen;
use anyhow::{Context as _, Result, ensure};
use gpui_kit::*;
use serde_json::json;
use std::{env, fs, process::Command, time::Duration};

/// Where the window before leaves what it had (src/hot.rs).
const FOLDER: &str = "SIMPMUSIC_HOT";
const AT: &str = "SIMPMUSIC_CHECK_AT";

/// The library stands where it stood, although it is read anew as soon as the server answers. One process has one
/// window before it, so each place gets a process of its own.
pub fn scroll() -> Result<()> {
    if let Ok(at) = env::var(AT) {
        return stands(at.parse()?);
    }
    for at in [0_f32, -200.] {
        let folder = env::temp_dir().join(format!("simpmusic-hot-{}{at}", std::process::id()));
        fs::create_dir_all(&folder)?;
        let kept = json!({"tab":"Home","pages":["Home"],"scrolled":{"library-scrollbar":at}});
        fs::write(folder.join("kept.json"), kept.to_string())?;
        let done = Command::new(env::current_exe()?)
            .args(["--ignored", "hot-scroll"])
            .env(FOLDER, &folder)
            .env(AT, at.to_string())
            .status();
        fs::remove_dir_all(&folder)?;
        ensure!(done?.success(), "the library kept at {at} went elsewhere");
    }
    Ok(())
}

fn stands(at: f32) -> Result<()> {
    let (mut screen, fixture, _) = Screen::serving("hot", (1200, 500), |_, _| None)?;
    screen.wait("the library", |_| Ok(fixture.count("/library") > 0))?;
    for _ in 0..60 {
        screen.draw()?;
        std::thread::sleep(Duration::from_millis(5));
    }
    let header = screen.bounds("library-header")?.context("no header")?;
    let row = screen
        .bounds("item0")?
        .context("the first of the library is out of sight")?;
    // The header is 108 high, and four rows of 56 are pinned over it.
    let stood = f32::from(row.top() - header.top()) - 108. - 4. * 56.;
    ensure!(
        (stood - at).abs() < 1.,
        "it was at {at} and stands at {stood}"
    );
    Ok(())
}

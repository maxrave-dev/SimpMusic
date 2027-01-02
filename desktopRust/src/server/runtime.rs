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

use std::path::{Path, PathBuf};

/// What its Java launcher is called, since the system lists a program by the name of its file.
pub(super) const LAUNCHER: &str = "SimpMusic Server";

/// The companion has the same layout on all three systems, only the root moves inside a macOS app.
pub(super) struct BundledRuntime {
    pub java: PathBuf,
    pub lib: PathBuf,
    pub mpv: PathBuf,
}

impl BundledRuntime {
    pub(super) fn locate(exe: &Path) -> Option<Self> {
        // Windows answers with a \\?\ path, which java does not take.
        let exe = if cfg!(unix) {
            exe.canonicalize().ok()?
        } else {
            exe.to_owned()
        };
        Self::paths(&exe, cfg!(target_os = "macos"), cfg!(windows))
            .filter(|paths| paths.lib.parent().is_some_and(Path::is_dir))
    }

    fn paths(exe: &Path, macos: bool, windows: bool) -> Option<Self> {
        let directory = exe.parent()?;
        let resources = if macos && directory.ends_with("Contents/MacOS") {
            directory.parent()?.join("Resources")
        } else {
            directory.to_owned()
        };
        let root = resources.join("companion");
        let extension = if windows { ".exe" } else { "" };
        Some(Self {
            java: root.join(format!("runtime/bin/{LAUNCHER}{extension}")),
            lib: root.join("lib"),
            mpv: root.join("mpv"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_bundle_resolves_relative_to_contents() {
        let path = Path::new("App Folder/SimpMusic.app/Contents/MacOS/simpmusic");
        let paths = BundledRuntime::paths(path, true, false).unwrap();
        let root = Path::new("App Folder/SimpMusic.app/Contents/Resources/companion");
        assert_eq!(paths.java, root.join("runtime/bin/SimpMusic Server"));
        assert_eq!(paths.lib, root.join("lib"));
        assert_eq!(paths.mpv, root.join("mpv"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_binary_still_finds_what_it_ships_with() {
        use std::fs;
        let folder = std::env::temp_dir().join(format!("simpmusic-bundle-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let macos = cfg!(target_os = "macos");
        let (binaries, companion) = if macos {
            ("a/Contents/MacOS", "a/Contents/Resources/companion")
        } else {
            ("a", "a/companion")
        };
        fs::create_dir_all(folder.join(binaries)).unwrap();
        let exe = folder.join(binaries).join("simpmusic");
        fs::write(&exe, "").unwrap();
        let link = folder.join("simpmusic");
        std::os::unix::fs::symlink(&exe, &link).unwrap();
        // Out of a build folder there is nothing beside it, and the environment says where the server is.
        assert!(BundledRuntime::locate(&exe).is_none());
        fs::create_dir_all(folder.join(companion)).unwrap();
        let found = BundledRuntime::locate(&link).map(|paths| paths.lib);
        let expected = folder.canonicalize().unwrap().join(companion).join("lib");
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, Some(expected));
    }

    #[test]
    fn windows_and_linux_keep_companion_beside_the_executable() {
        let root = Path::new("App Folder");
        let windows = BundledRuntime::paths(&root.join("simpmusic.exe"), false, true).unwrap();
        let linux = BundledRuntime::paths(&root.join("simpmusic"), false, false).unwrap();
        let launcher = root.join("companion/runtime/bin/SimpMusic Server");
        assert_eq!(windows.java, launcher.with_extension("exe"));
        assert_eq!(linux.java, launcher);
        assert_eq!(windows.lib, linux.lib);
        assert_eq!(windows.mpv, linux.mpv);
    }
}

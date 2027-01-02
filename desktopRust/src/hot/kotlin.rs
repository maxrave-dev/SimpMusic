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

//! The server's side of run.sh --hot, in the process that stays: sees that the Kotlin has changed, has it built when
//! the big button is pressed, beside the server that runs, and puts it in the place of that one.

use super::{Building, Failure, server};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant, SystemTime},
};

/// The command that builds it, from run.sh. Not there when the server is none of ours to build.
const BUILD: &str = "SIMPMUSIC_HOT_SERVER_BUILD";
/// The repository, from desktopRust/.
const ROOT: &str = "..";
/// Holds the server that runs, under `NOW`, and `NEXT`, which run.sh's command fills.
const INSTALLED: &str = "../desktopServer/build/install";
const NOW: &str = "desktopServer";
const NEXT: &str = "next";
const BEFORE: &str = "before";

/// What tells one state of a file from the next.
type Files = HashMap<PathBuf, (u64, Option<SystemTime>)>;

/// How the server stands to its code, as each window is told.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) enum Code {
    /// It runs what is there.
    #[default]
    Current,
    /// So many files are not in it. `away`: put away until another one changes.
    Changed {
        files: usize,
        away: bool,
    },
    Building,
    Failed {
        why: Failure,
        away: bool,
    },
}

pub(super) struct Kotlin {
    command: Option<OsString>,
    /// As they were for the server that runs, and when last looked at.
    built: Files,
    seen: Option<Files>,
    looked: Instant,
    pub code: Code,
    building: Option<(Building, Files)>,
}

/// The new server can upgrade the database, which is the user's own (run.sh). False: it could not be kept as it is.
fn keeps_database() -> bool {
    std::env::var_os("SIMPMUSIC_HOT_KEEP_DB")
        .is_none_or(|keep| Command::new(keep).status().is_ok_and(|it| it.success()))
}

impl Kotlin {
    pub fn new() -> Self {
        let jar = Path::new(INSTALLED).join(NOW).join("lib/desktopServer.jar");
        let made = jar.metadata().and_then(|jar| jar.modified()).ok();
        // Saved since run.sh built it, while the app itself was being built.
        let mut built = files(Path::new(ROOT));
        built.retain(|_, (_, changed)| made.is_none() || *changed <= made);
        Self {
            command: env::var_os(BUILD),
            built,
            seen: None,
            looked: Instant::now(),
            code: Code::Current,
            building: None,
        }
    }

    /// Counts what has changed, once a second.
    pub fn look(&mut self) {
        if self.command.is_none()
            || self.building.is_some()
            || self.seen.is_some() && self.looked.elapsed() < Duration::from_secs(1)
        {
            return;
        }
        self.looked = Instant::now();
        let now = files(Path::new(ROOT));
        if self.seen.as_ref() == Some(&now) {
            return;
        }
        self.code = match differing(&self.built, &now) {
            0 => Code::Current,
            files => Code::Changed { files, away: false },
        };
        self.seen = Some(now);
    }

    /// The big button was pressed.
    pub fn build(&mut self) {
        let Some(command) = self.command.as_ref().filter(|_| self.building.is_none()) else {
            return;
        };
        let now = files(Path::new(ROOT));
        match Building::start(command) {
            Ok(building) => {
                self.building = Some((building, now));
                self.code = Code::Building;
            }
            Err(error) => self.fail("Server did not build", error.to_string()),
        }
    }

    /// Its cross was.
    pub fn put_away(&mut self) {
        if let Code::Changed { away, .. } | Code::Failed { away, .. } = &mut self.code {
            *away = true;
        }
    }

    fn fail(&mut self, reason: &str, details: String) {
        super::say(&format!("{reason}. The one that runs stays."));
        self.code = Code::Failed {
            why: Failure::new(reason, details),
            away: false,
        };
    }

    /// Whether a new server is there to be started.
    pub fn is_built(&mut self) -> bool {
        let Some((building, _)) = &mut self.building else {
            return false;
        };
        match building.build.try_wait() {
            Ok(None) => return false,
            Ok(Some(status)) if status.success() => return true,
            _ => (),
        }
        let said = building.said.whole();
        // What it was built of stays, so the next look finds nothing new and this stands until a file changes.
        self.seen = self.building.take().map(|(_, files)| files);
        self.fail("Server did not build", errors(&said));
        false
    }

    /// Starts the new server where the one before it ran, which is over by now, and that one again should it not start.
    pub fn start(&mut self) -> Option<(Child, String)> {
        let (_, files) = self.building.take()?;
        self.seen = Some(files.clone());
        let folder = Path::new(INSTALLED);
        if !keeps_database() {
            let why = "The database could not be kept before it is upgraded (keep_db.sh).";
            self.fail("Server did not start", why.into());
            return server::hosted();
        }
        let why = match put_in(folder) {
            Ok(()) => match server::hosted() {
                Some(next) => {
                    let _ = fs::remove_dir_all(folder.join(BEFORE));
                    self.built = files;
                    self.code = Code::Current;
                    return Some(next);
                }
                None => "The terminal has what it said.".into(),
            },
            Err(error) => error.to_string(),
        };
        self.fail("Server did not start", why);
        take_back(folder);
        server::hosted()
    }

    /// Hot reload is over.
    pub fn end(&mut self) {
        if let Some((mut building, _)) = self.building.take() {
            // run.sh's command becomes Gradle itself, whose daemon gives up without it.
            let _ = building.build.kill();
            let _ = building.build.wait();
        }
        let _ = fs::remove_dir_all(Path::new(INSTALLED).join(NEXT));
    }
}

/// The Kotlin that goes into the server, and whatever else lies in `desktopServer/src/main`.
fn files(root: &Path) -> Files {
    /// Of a module, what only the phones or the tests are made of.
    fn elsewhere(sources: &str) -> bool {
        sources == "test"
            || sources.ends_with("Test")
            || sources.starts_with("android")
            || sources.starts_with("ios")
    }
    fn add(folder: &Path, all: bool, files: &mut Files) {
        let in_sources = folder.ends_with("src");
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let path = entry.path();
            if name.starts_with('.') || name.ends_with('~') {
                continue;
            }
            let Ok(about) = path.metadata() else { continue };
            if about.is_dir() {
                let skipped = matches!(&*name, "build" | "media3" | "media3-ui" | "media-jvm-ui");
                if !(skipped || in_sources && elsewhere(&name)) {
                    add(&path, all, files);
                }
            } else if all || name.ends_with(".kt") || name.ends_with(".kts") {
                files.insert(path, (about.len(), about.modified().ok()));
            }
        }
    }
    let mut files = Files::new();
    add(&root.join("core"), false, &mut files);
    add(&root.join("desktopServer/src/main"), true, &mut files);
    let script = root.join("desktopServer/build.gradle.kts");
    if let Ok(about) = script.metadata() {
        files.insert(script, (about.len(), about.modified().ok()));
    }
    files
}

/// How many files came, went or are not what they were.
fn differing(before: &Files, now: &Files) -> usize {
    let gone = before.keys().filter(|path| !now.contains_key(*path));
    let other = now
        .iter()
        .filter(|(path, about)| before.get(*path) != Some(about));
    gone.count() + other.count()
}

/// Of what Gradle says, the compiler's errors, or else why it failed.
fn errors(said: &str) -> String {
    let errors: Vec<&str> = said
        .lines()
        .filter_map(|line| line.strip_prefix("e: "))
        .map(|error| error.strip_prefix("file://").unwrap_or(error))
        .collect();
    if errors.is_empty() {
        let from = said.find("* What went wrong:").unwrap_or_default();
        said[from..].trim_end().to_owned()
    } else {
        errors.join("\n")
    }
}

/// The server always runs out of one folder, where run.sh looks for it too.
fn put_in(folder: &Path) -> std::io::Result<()> {
    let _ = fs::remove_dir_all(folder.join(BEFORE));
    fs::rename(folder.join(NOW), folder.join(BEFORE))?;
    fs::rename(folder.join(NEXT), folder.join(NOW))
}

fn take_back(folder: &Path) {
    if folder.join(BEFORE).exists() {
        let _ = fs::remove_dir_all(folder.join(NOW));
        let _ = fs::rename(folder.join(BEFORE), folder.join(NOW));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> PathBuf {
        let place = env::temp_dir().join(format!("simpmusic-kotlin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&place);
        place
    }
    fn write(root: &Path, file: &str, text: &str) {
        let file = root.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    #[test]
    fn only_what_goes_into_the_server_counts() {
        let root = place("files");
        for file in [
            "core/data/src/commonMain/kotlin/A.kt",
            "core/data/build.gradle.kts",
            "core/media/media-jvm/src/main/java/androidx/B.kt",
            "desktopServer/src/main/resources/c.json",
            "desktopServer/build.gradle.kts",
        ] {
            write(&root, file, "in");
        }
        for file in [
            "core/data/src/androidMain/kotlin/A.kt",
            "core/data/src/iosMain/kotlin/A.kt",
            "core/data/src/commonTest/kotlin/A.kt",
            "core/data/build/generated/A.kt",
            "core/data/schemas/35.json",
            "core/media/media3/src/main/java/A.kt",
            "core/data/src/commonMain/kotlin/.A.kt.swp",
            "desktopServer/src/test/resources/wire.json",
            "composeApp/src/commonMain/kotlin/A.kt",
        ] {
            write(&root, file, "out");
        }
        let before = files(&root);
        assert_eq!(before.len(), 5, "{:?}", before.keys());
        write(&root, "core/data/src/commonMain/kotlin/A.kt", "other");
        write(&root, "core/data/src/jvmMain/kotlin/D.kt", "new");
        fs::remove_file(root.join("desktopServer/src/main/resources/c.json")).unwrap();
        assert_eq!(differing(&before, &files(&root)), 3);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_server_that_does_not_start_gives_its_place_back() {
        let folder = place("put-in");
        write(&folder, "desktopServer/lib/desktopServer.jar", "old");
        write(&folder, "next/lib/desktopServer.jar", "new");
        let runs =
            || fs::read_to_string(folder.join("desktopServer/lib/desktopServer.jar")).unwrap();
        put_in(&folder).unwrap();
        assert_eq!(runs(), "new");
        take_back(&folder);
        assert_eq!(runs(), "old");
        // Nothing was built after all: the one there is stays.
        assert!(put_in(&folder).is_err());
        take_back(&folder);
        assert_eq!(runs(), "old");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn of_all_gradle_says_the_errors_are_shown() {
        let said = "> Task :domain:compileKotlinJvm FAILED\nw: file:///a/A.kt:1:1 unused\n\
            e: file:///a/B.kt:12:5 Unresolved reference 'x'.\n\nFAILURE: Build failed with an exception.\n\n\
            * What went wrong:\nExecution failed for task ':domain:compileKotlinJvm'.\n";
        assert_eq!(errors(said), "/a/B.kt:12:5 Unresolved reference 'x'.");
        let said = said.replace("e: ", "i: ");
        assert!(errors(&said).starts_with("* What went wrong:\nExecution failed"));
        assert_eq!(errors("no such file\n"), "no such file");
    }
}

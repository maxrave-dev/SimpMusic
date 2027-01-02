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

mod runtime;

use crate::api::{Client, Inbox, Message, Report, ServerExit};
use runtime::BundledRuntime;
use std::{
    env,
    ffi::{OsStr, OsString},
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Restarts {
    crashed: bool,
}

impl Restarts {
    fn after_running_server_exits(&mut self, code: Option<i32>) -> bool {
        if code == Some(RESTART) {
            self.crashed = false;
            return true;
        }
        !std::mem::replace(&mut self.crashed, true)
    }
}

#[derive(Default)]
pub struct Server {
    child: Mutex<Option<Child>>,
    stopping: AtomicBool,
    /// It did not start with its [`class_archive`], and goes on without.
    unarchived: AtomicBool,
    /// The archive the server that runs is to leave behind, and since when it runs.
    leaves: Mutex<Option<(PathBuf, Instant)>>,
}

#[derive(PartialEq, Eq)]
enum Ready {
    Listening { port: u16, token: String },
    AlreadyRunning,
}

fn parse_ready(line: &str) -> Option<Ready> {
    let line = line.trim().strip_prefix("SIMPMUSIC_SERVER ")?;
    if line == "error=already-running" {
        return Some(Ready::AlreadyRunning);
    }
    let (port, token) = line.strip_prefix("port=")?.split_once(" token=")?;
    let port = port.parse::<u16>().ok().filter(|&p| p != 0)?;
    (!token.is_empty() && token.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Ready::Listening {
        port,
        token: token.into(),
    })
}

/// Whether this binary carries its server with it, as the bundles of desktopRust/packaging do.
#[cfg(windows)]
pub(crate) fn is_packaged(exe: &std::path::Path) -> bool {
    BundledRuntime::locate(exe).is_some()
}

/// What the server says of its end, when it is an exception nobody caught (CrashReports.kt).
fn parse_crash(line: &str) -> Option<Report> {
    serde_json::from_str(line.trim().strip_prefix("SIMPMUSIC_SERVER crash=")?).ok()
}

/// How the server ends after a restore, to be started again on the restored data (SettingsJobs.kt).
pub(crate) const RESTART: i32 = 10;

/// java.exe reads its command line and its own place in the code page of the system, which need not have every
/// letter of the account's name. The short name of a path has none but ASCII ones. A path without one stays.
#[cfg(windows)]
fn short_path(path: PathBuf) -> PathBuf {
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
    use windows::{Win32::Storage::FileSystem::GetShortPathNameW, core::PCWSTR};
    let long: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut short = vec![0; 32_768];
    // SAFETY: `long` ends in a zero and outlives the call.
    let length = unsafe { GetShortPathNameW(PCWSTR(long.as_ptr()), Some(&mut short)) } as usize;
    if length == 0 || length > short.len() {
        return path;
    }
    std::ffi::OsString::from_wide(&short[..length]).into()
}

/// Gives a link to the SimpMusic that is open already: a server that finds it running leaves it there (Main.kt).
pub(crate) fn hand_over(link: String) {
    thread::spawn(move || {
        // Without the archive: one it made would hold next to nothing.
        let _ = command(false)
            .0
            .env("SIMPMUSIC_LINK", link)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status();
    });
}

/// Where the server's classes are kept the way Java has them in memory. Read from there they take up a fraction of
/// what they do otherwise, and are there at once. Java writes the file itself as the server ends, whenever there is
/// none. One it cannot use, since the jars in `lib` or `java` itself have changed, it leaves alone, so every set of them
/// has its own.
fn class_archive(java: &Path, lib: &Path) -> Option<PathBuf> {
    const NAME: &str = "simpmusic-server";
    let mut parts: Vec<_> = std::fs::read_dir(lib)
        .ok()?
        .flatten()
        .map(|jar| jar.path())
        // Java's own archive, which this one goes on top of (packaging/classes.sh), and Java itself.
        .chain(
            ["../lib/server/classes.jsa", "../lib/modules"].map(|part| java.with_file_name(part)),
        )
        .filter_map(|path| {
            let about = path.metadata().ok()?;
            // Not the whole path: an AppImage is somewhere else every time.
            Some((
                path.file_name()?.to_owned(),
                about.len(),
                about.modified().ok()?,
            ))
        })
        .collect();
    parts.sort_unstable();
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    let stem = format!("{NAME}-{:016x}", hasher.finish());
    let folder = crate::artwork::cache_folder()?;
    std::fs::create_dir_all(&folder).ok()?;
    #[cfg(windows)]
    let folder = short_path(folder);
    // Those of the versions before.
    for file in std::fs::read_dir(&folder).ok()?.flatten() {
        let name = file.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(NAME) && !name.starts_with(&stem) {
            let _ = std::fs::remove_file(file.path());
        }
    }
    let archive = folder.join(stem + ".jsa");
    // Java fills in the start of it last. One that was cut short it would neither use nor replace.
    let mut start = [0; 4];
    if std::fs::File::open(&archive).is_ok_and(|mut file| {
        std::io::Read::read_exact(&mut file, &mut start).is_err() || start == [0; 4]
    }) {
        let _ = std::fs::remove_file(&archive);
    }
    Some(archive)
}

/// Java's own archive, which a package comes without: only the Java of a system writes one for it, and a Mac makes the
/// packages of all (build.sh). So it is written here, beside the [`class_archive`] that goes on top of it, by the first
/// start of a version, in a fraction of a second.
fn base_archive(java: &Path, archive: &Path) -> Option<PathBuf> {
    let own = if cfg!(windows) {
        "server/classes.jsa"
    } else {
        "../lib/server/classes.jsa"
    };
    if java.with_file_name(own).exists() {
        return None;
    }
    let base = archive.with_extension(BASE);
    (base.exists() || dump(java, &[], &base)).then_some(base)
}

const BASE: &str = "base";

/// Has Java write an archive of its own classes, or of those that `more` names, and puts it at `archive` once it is
/// whole. Not with the server's collector, which leaves the objects of the classes out: they would be made at every
/// start.
fn dump(java: &Path, more: &[&OsStr], archive: &Path) -> bool {
    let made = archive.with_extension("made");
    let mut java = Command::new(java);
    java.arg("-Xshare:dump")
        .arg(option("-XX:SharedArchiveFile=", &made));
    // Why there: packaging/classes.sh.
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        java.arg("-XX:SharedBaseAddress=512G");
    }
    let written = java
        .args(more)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
        && std::fs::rename(&made, archive).is_ok();
    if !written {
        let _ = std::fs::remove_file(made);
    }
    written
}

fn option(name: &str, value: impl AsRef<OsStr>) -> OsString {
    let mut option = OsString::from(name);
    option.push(value);
    option
}

/// Both archives, once one of them may be damaged.
fn forget(archive: &Path) {
    for file in [archive, &archive.with_extension(BASE)] {
        let _ = std::fs::remove_file(file);
    }
}

/// The command that runs the server, and the archive it was told to use, if it may.
fn command(archived: bool) -> (Command, Option<PathBuf>) {
    if cfg!(any(debug_assertions, feature = "hot"))
        && let Some(shell) = env::var_os("SIMPMUSIC_SERVER_CMD")
    {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(shell);
        return (cmd, None);
    }
    let exe = env::current_exe().ok();
    #[cfg(windows)]
    let exe = exe.map(short_path);
    let bundled = exe.as_deref().and_then(BundledRuntime::locate);
    let packaged = bundled.is_some();
    let (java, lib, mpv) = match bundled {
        Some(bundled) => (bundled.java, bundled.lib, Some(bundled.mpv)),
        None => {
            let java = env::var_os("JAVA_HOME")
                .map(|home| {
                    let programs = PathBuf::from(home).join("bin");
                    // run.sh makes one that is called what the package's is.
                    let named = programs.join(runtime::LAUNCHER);
                    if named.exists() {
                        named
                    } else {
                        programs.join("java")
                    }
                })
                .unwrap_or_else(|| "java".into());
            let lib = env::var_os("SIMPMUSIC_SERVER_LIB")
                .map(PathBuf::from)
                // Out of desktopRust/. No path of the machine that built the app goes into it.
                .unwrap_or_else(|| "../desktopServer/build/install/desktopServer/lib".into());
            (java, lib, env::var_os("SIMPMUSIC_MPV").map(PathBuf::from))
        }
    };
    let mut cmd = Command::new(&java);
    #[cfg(windows)]
    {
        // java.exe would open a console of its own.
        use windows::Win32::System::Threading::CREATE_NO_WINDOW;
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, CREATE_NO_WINDOW.0);
    }
    cmd.args([
        // The collector for small heaps. The default one held 157 MB with about 60 of it alive.
        "-XX:+UseSerialGC",
        "-Xmx512m",
        "-Xms32m",
        // All of the young part counts from the first collection on, and little beyond what is alive is kept of the old
        // one. It is collected more often for it: 20 ms every ten seconds or so, while mpv plays on threads of its own.
        "-Xmn5m",
        "-XX:MinHeapFreeRatio=10",
        "-XX:MaxHeapFreeRatio=20",
        "-XX:-ShrinkHeapInSteps",
        // The second compiler takes tens of megabytes for a speed that nothing here needs.
        "-XX:TieredStopAtLevel=1",
        // Nor what the first one makes of code that runs a few times, or copies into every caller: 3 MB, for no less work.
        "-XX:CompileThresholdScaling=3",
        "-XX:C1MaxInlineLevel=2",
        "-XX:C1MaxInlineSize=15",
        "--add-opens=java.base/java.nio=ALL-UNNAMED",
        "-Djava.awt.headless=true",
        // kotlinx-io keeps 4 MB of empty buffers for the next time otherwise.
        "-Dkotlinx.io.pool.size.bytes=0",
        // A burst of work leaves dozens of threads behind, 0.1 MB each, for a minute otherwise.
        "-Dkotlinx.coroutines.scheduler.keep.alive.sec=5",
        // This end reads UTF-8 whatever the code page of the system.
        "-Dstdout.encoding=UTF-8",
    ]);
    let archive = archived.then(|| class_archive(&java, &lib)).flatten();
    if let Some(archive) = &archive {
        let mut file = OsString::from("-XX:SharedArchiveFile=");
        if let Some(base) = base_archive(&java, archive) {
            file.push(base);
            file.push(if cfg!(windows) { ";" } else { ":" });
        }
        file.push(archive);
        cmd.arg(file).args([
            "-XX:+AutoCreateSharedArchive",
            // Moved to a random address, every page of it would be written to and count as memory again.
            "-XX:+UnlockDiagnosticVMOptions",
            "-XX:ArchiveRelocationMode=0",
        ]);
    }
    if let Some(path) = mpv {
        cmd.arg(option("-Dmpv.bundled.path=", path));
    }
    // The program AI apps speak to lies beside this one. run.sh names its own, which the server inherits.
    if packaged && let Some(exe) = &exe {
        let name = format!("simpmusic-mcp{}", env::consts::EXE_SUFFIX);
        cmd.env("SIMPMUSIC_MCP", exe.with_file_name(name));
        // The one that reaches Apple's own model, which only Macs with Apple Silicon have.
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            cmd.env(
                "SIMPMUSIC_APPLE_MODEL",
                exe.with_file_name("simpmusic-apple-model"),
            );
        }
    }
    // Out of a build folder it is ours, whatever profile it was built with: the statistics count it apart.
    if !packaged {
        cmd.arg("-Dsimpmusic.dev=true");
        // measure.sh asks for it.
        if let Some(archive) = &archive {
            cmd.arg(option(
                "-Xlog:cds=info,cds+dynamic=info:file=",
                archive.with_extension("log"),
            ));
        }
    }
    cmd.arg("-cp")
        .arg(lib.join("*"))
        .arg("com.maxrave.simpmusic.server.MainKt");
    (cmd, archive)
}

/// Runs the server once on a library of its own, for the [`class_archive`] it leaves behind. Without that the first
/// start of every build takes seconds longer.
pub fn prepare() {
    let (mut command, Some(archive)) = command(true) else {
        return;
    };
    // Beside the archive: on Linux the folder for temporary files is everybody's, where another account could have put
    // a folder of this name first. What a run that was cut short left goes.
    let home = archive.with_file_name("simpmusic-prepare");
    let _ = std::fs::remove_dir_all(&home);
    if archive.exists() {
        return;
    }
    println!(
        "Getting the first start ready. This takes a quarter of a minute, once for every build."
    );
    let used = home.join("classes");
    // Quoted for the JVM, which splits this at spaces. The lock of an app that runs is in the folder for temporary files.
    let options = ["-Duser.home=", "-Djava.io.tmpdir="]
        .map(|name| format!("\"{name}{}\"", home.display()))
        .into_iter()
        .chain([format!("\"-XX:DumpLoadedClassList={}\"", used.display())])
        .collect::<Vec<_>>()
        .join(" ");
    let started = std::fs::create_dir(&home).and_then(|()| {
        command
            .env("JAVA_TOOL_OPTIONS", options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
    });
    if let Ok(mut child) = started {
        let said = BufReader::new(child.stdout.take().expect("piped server stdout")).lines();
        let (ready, listening) = mpsc::channel();
        // Read to the end, or the server would wait for room to write.
        thread::spawn(move || {
            for line in said.map_while(Result::ok) {
                if let Some(Ready::Listening { port, token }) = parse_ready(&line) {
                    let _ = ready.send((port, token));
                }
            }
        });
        let played = listening
            .recv_timeout(Duration::from_secs(60))
            .is_ok_and(|(port, token)| crate::api::exercise(port, &token));
        Server::end(&mut child);
        // One that knows nothing of playing would be kept for as long as this build is.
        if !played {
            let _ = std::fs::remove_file(archive);
        } else {
            unite(&command, &used, &archive);
        }
    }
    let _ = std::fs::remove_dir_all(home);
}

/// Puts one archive of the classes in `used` where Java has left `archive`, which goes on top of Java's own. That one is
/// half full of classes the server never loads, among those it does, and every page of them is written to: 3 MB. The
/// other stays where this does not work, and where Java's own is beside it: of two, only the first may be like this.
fn unite(server: &Command, used: &Path, archive: &Path) {
    if archive.with_extension(BASE).exists() {
        return;
    }
    let arguments: Vec<_> = server.get_args().collect();
    let [.., cp, lib, _main] = arguments[..] else {
        return;
    };
    let used = option("-XX:SharedClassListFile=", used);
    dump(Path::new(server.get_program()), &[&used, cp, lib], archive);
}

/// A server that outlives the windows, for hot.rs, with the line it says it is ready in.
#[cfg(feature = "hot")]
pub(crate) fn hosted() -> Option<(Child, String)> {
    let (mut command, _) = command(true);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let mut said = BufReader::new(child.stdout.take()?).lines();
    let ready = said
        .by_ref()
        .map_while(Result::ok)
        .find(|line| parse_ready(line).is_some())?;
    // Read to the end, or the server would wait for room to write.
    thread::spawn(move || said.for_each(drop));
    Some((child, ready))
}

impl Server {
    pub fn start(self: &Arc<Self>, inbox: Inbox<Message>) {
        let server = self.clone();
        thread::spawn(move || {
            let mut restarts = Restarts::default();
            while server.run(&inbox, &mut restarts) {}
            server.stop();
        });
    }

    /// One server from its start to its end. True when it ended to be started again.
    fn run(&self, inbox: &Inbox<Message>, restarts: &mut Restarts) -> bool {
        let (mut command, archive) = command(!self.unarchived.load(Ordering::Acquire));
        *self.leaves.lock().unwrap() = archive
            .clone()
            .filter(|archive| !archive.exists())
            .map(|archive| (archive, Instant::now()));
        let stdout = {
            let mut slot = self.child.lock().unwrap();
            if self.stopping.load(Ordering::Acquire) {
                return false;
            }
            match command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn() {
                Ok(mut child) => {
                    let stdout = child.stdout.take().expect("piped server stdout");
                    *slot = Some(child);
                    stdout
                }
                Err(_) => {
                    inbox.send(Message::Stopped(ServerExit::Spawn));
                    return false;
                }
            }
        };
        let (ready_tx, ready_rx) = mpsc::channel();
        // Over when the server is, or once it has said what it is ending on.
        let drain = thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = Vec::new();
            while matches!(reader.read_until(b'\n', &mut line), Ok(n) if n > 0) {
                let said = String::from_utf8_lossy(&line);
                if let Some(ready) = parse_ready(&said) {
                    let _ = ready_tx.send(ready);
                } else if let Some(crash) = parse_crash(&said) {
                    return Some(crash);
                }
                line.clear();
            }
            None
        });
        match ready_rx.recv_timeout(Duration::from_secs(60)) {
            Ok(Ready::Listening { port, token }) if !self.stopping.load(Ordering::Acquire) => {
                let alive = Arc::new(AtomicBool::new(true));
                let client = Client::connect(port, token, alive.clone(), inbox.clone());
                inbox.send(Message::Ready(client));
                let crash = drain.join().ok().flatten();
                alive.store(false, Ordering::Release);
                if !self.stopping.load(Ordering::Acquire) {
                    let status = self.finish_child();
                    if self.stopping.load(Ordering::Acquire) {
                        return false;
                    }
                    let code = status.and_then(|status| status.code());
                    // Killed by the system: what it read from the archive may have been damaged.
                    if code.is_none()
                        && let Some(archive) = archive
                    {
                        forget(&archive);
                        self.unarchived.store(true, Ordering::Release);
                    }
                    if restarts.after_running_server_exits(code) {
                        return true;
                    }
                    inbox.send(Message::Stopped(ServerExit::Exited));
                    // A signal leaves nothing but its number.
                    inbox.send(Message::Crashed(crash.unwrap_or_else(|| Report {
                        thread: None,
                        trace: status.map_or_else(String::new, |status| {
                            format!("The SimpMusic server ended with {status}.")
                        }),
                    })));
                }
            }
            Ok(Ready::Listening { .. }) => {}
            Ok(Ready::AlreadyRunning) => inbox.send(Message::Stopped(ServerExit::Duplicate)),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                inbox.send(Message::Stopped(ServerExit::Timeout))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let crash = drain.join().ok().flatten();
                // It may be the archive that keeps it from starting.
                if crash.is_none()
                    && let Some(archive) = archive
                    && !self.stopping.load(Ordering::Acquire)
                {
                    self.finish_child();
                    forget(&archive);
                    self.unarchived.store(true, Ordering::Release);
                    return true;
                }
                inbox.send(Message::Stopped(ServerExit::Early));
                if let Some(crash) = crash {
                    inbox.send(Message::Crashed(crash));
                }
            }
        }
        false
    }

    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        self.finish_child();
    }

    fn finish_child(&self) -> Option<ExitStatus> {
        let mut child = self.child.lock().unwrap().take()?;
        // What a server knows so soon is not worth keeping, and what it leaves is kept until the next version.
        let hasty = self.leaves.lock().unwrap().take();
        let hasty = hasty.filter(|(_, since)| since.elapsed() < Duration::from_secs(20));
        let status = Self::end(&mut child);
        if let Some((archive, _)) = hasty {
            let _ = std::fs::remove_file(archive);
        }
        status
    }

    fn end(child: &mut Child) -> Option<ExitStatus> {
        drop(child.stdin.take());
        // The window is gone by now. The server saves the queue and may write its class archive, some seconds' work.
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            match child.try_wait() {
                Ok(Some(status)) => return Some(status),
                Ok(None) => thread::sleep(Duration::from_millis(25)),
                Err(_) => break,
            }
        }
        let _ = child.kill();
        child.wait().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_server_can_crash_once_but_not_loop() {
        let mut restarts = Restarts::default();
        assert!(restarts.after_running_server_exits(None));
        assert!(!restarts.after_running_server_exits(None));
    }

    #[test]
    fn a_restore_restarts_without_spending_the_crash_retry() {
        let mut restarts = Restarts::default();
        assert!(restarts.after_running_server_exits(None));
        assert!(restarts.after_running_server_exits(Some(RESTART)));
        assert!(restarts.after_running_server_exits(None));
        assert!(!restarts.after_running_server_exits(None));
    }
    #[test]
    fn the_server_says_in_one_line_what_it_ends_on() {
        let line = r#"SIMPMUSIC_SERVER crash={"thread":"AWT-EventQueue-0","trace":"java.lang.Error: x\n\tat A.b(A.kt:1)\n"}"#;
        assert_eq!(
            parse_crash(line),
            Some(Report {
                thread: Some("AWT-EventQueue-0".into()),
                trace: "java.lang.Error: x\n\tat A.b(A.kt:1)\n".into(),
            })
        );
        assert_eq!(parse_crash("2026 SIMPMUSIC_SERVER crash={}"), None);
        assert_eq!(parse_crash("SIMPMUSIC_SERVER port=1 token=ab"), None);
    }
    #[test]
    fn only_valid_control_lines_can_start_the_client() {
        assert!(parse_ready("2026 [INFO] SIMPMUSIC_SERVER port=123 token=abcd").is_none());
        assert!(parse_ready("SIMPMUSIC_SERVER port=0 token=abcd").is_none());
        assert!(parse_ready("SIMPMUSIC_SERVER port=65536 token=abcd").is_none());
        assert!(parse_ready("SIMPMUSIC_SERVER port=123 token=nope").is_none());
        assert!(
            parse_ready(
                "SIMPMUSIC_SERVER error=already-running
"
            ) == Some(Ready::AlreadyRunning)
        );
        assert!(
            parse_ready(
                "SIMPMUSIC_SERVER port=48519 token=001aBF
"
            ) == Some(Ready::Listening {
                port: 48519,
                token: "001aBF".into()
            })
        );
    }
}

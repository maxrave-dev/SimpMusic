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

//! `run.sh --hot`: this process stays, and keeps the server and with it the music. Each time the code changes it has it
//! built, and puts a new window in the place of the one before, on the page and at the scroll position that one had.
//! Only the `hot` feature carries it, never the app people run.

mod beside;
mod kotlin;

pub(crate) use beside::{follow, has};

use crate::{
    api::{Inbox, Message},
    components::dev_tools::{Crash, ReloadEdge, ReloadError, ReloadState, Trouble},
    platform, server, ui,
};
use beside::ask;
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Context, DisplayId, ElementId, Entity, Global, Pixels,
    ScrollHandle, SharedString, Window, WindowBounds, WindowOptions, base::ScrollbarHandle, point,
    prelude::*, px, size,
};
use kotlin::{Code, Kotlin};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    env,
    ffi::OsStr,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, BufReader, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    rc::Rc,
    sync::{
        Arc, LazyLock, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use ureq::{
    Body, SendBody,
    http::{Method, Request, Response},
    middleware::MiddlewareNext,
};

/// The folder this process and its windows talk through. Only a window finds it set.
const FOLDER: &str = "SIMPMUSIC_HOT";
/// What the server said when it was ready, for every window to hear again.
const SERVER: &str = "SIMPMUSIC_HOT_SERVER";
/// The command that builds the app, from run.sh.
const BUILD: &str = "SIMPMUSIC_HOT_BUILD";
/// How many changes came through, for the window to say.
const RELOADS: &str = "SIMPMUSIC_HOT_RELOADS";
/// In the folder: what a window leaves for the next.
const KEPT: &str = "kept.json";
/// Beside the folder: where the window stands, told each time it moves. One that crashes leaves nothing else, and the
/// first one of the next run stands there too.
const STANDS: &str = "stands.json";
/// In the folder: what a button beside the window asks of the process that stays.
const ASKED: &str = "asked";
/// Beside the program of a window: that it is on screen.
const SHOWN: &str = "shown";
/// In the folder: all that was said, for the window that shows it.
const LOG: &str = "log";
const MOST_LOG: u64 = 2 << 20;
/// How much of what one program says is kept.
const MOST_LINES: usize = 2000;
/// What goes into the app, from desktopRust/.
const SOURCES: [&str; 6] = [
    "src",
    "assets",
    "build.rs",
    "Cargo.toml",
    "Cargo.lock",
    "../composeApp/src/commonMain/composeResources",
];

pub fn run() {
    if env::var_os(FOLDER).is_some() {
        ui::shell::run();
    } else {
        keep_running();
    }
}

// ---- The process that stays

static LOG_FILE: OnceLock<Mutex<fs::File>> = OnceLock::new();

fn log(line: &str) {
    let Some(file) = LOG_FILE.get() else { return };
    let mut file = file.lock().unwrap();
    if file.metadata().is_ok_and(|about| about.len() > MOST_LOG) {
        let _ = file.set_len(0);
    }
    let _ = writeln!(file, "{}", without_colors(line));
}

fn say(line: &str) {
    println!("{line}");
    log(line);
}

/// Why a change did not come through, in a word and in all of them.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct Failure {
    reason: String,
    details: String,
}
impl Failure {
    fn new(reason: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            details: details.into(),
        }
    }
}

/// What a program says as it goes wrong, passed on to the terminal and kept for the window to show.
struct Said {
    lines: Arc<Mutex<Vec<String>>>,
    ear: Option<JoinHandle<()>>,
}
impl Said {
    fn by(program: &mut Child) -> Self {
        let lines = Arc::<Mutex<Vec<String>>>::default();
        let ear = program.stderr.take().map(|stream| {
            let lines = lines.clone();
            thread::spawn(move || {
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    eprintln!("{line}");
                    log(&line);
                    let mut lines = lines.lock().unwrap();
                    if lines.len() == MOST_LINES {
                        lines.remove(0);
                    }
                    lines.push(line);
                }
            })
        });
        Self { lines, ear }
    }
    /// All of it, once the program is over.
    fn whole(&mut self) -> String {
        if let Some(ear) = self.ear.take() {
            let _ = ear.join();
        }
        without_colors(&self.lines.lock().unwrap().join("\n"))
    }
}

/// Without what tells a terminal which colour comes next.
fn without_colors(text: &str) -> String {
    let mut plain = String::new();
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        if letter == '\u{1b}' {
            letters.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(letter);
        }
    }
    plain
}

/// Of what cargo says, the errors: nobody waits for the warnings.
fn errors(said: &str) -> String {
    let mut wanted = false;
    let errors: Vec<&str> = said
        .lines()
        .filter(|line| {
            if line.starts_with("error") {
                wanted = true;
            } else if line.starts_with("warning") {
                wanted = false;
            }
            wanted
        })
        .collect();
    if errors.is_empty() {
        said.to_owned()
    } else {
        errors.join("\n")
    }
}

/// Of what a window said, the panic it went down with.
fn panic(said: &str) -> Failure {
    let lines: Vec<&str> = said.lines().collect();
    let Some(at) = lines.iter().position(|line| line.contains("panicked at")) else {
        return Failure::new("The window ended without a word about it.", said);
    };
    let why = lines.get(at + 1).copied().unwrap_or_default();
    Failure::new(why, lines[at..].join("\n"))
}

struct Shown(Child, Said);
impl Shown {
    fn tell(&mut self, what: &str) {
        if let Some(stdin) = &mut self.0.stdin {
            let _ = writeln!(stdin, "{what}");
        }
    }
    /// Has it show what went wrong: "failed" for a change, "crashed" for the window before.
    fn show(&mut self, what: &str, failure: &Failure) {
        if let Ok(failure) = serde_json::to_string(failure) {
            self.tell(&format!("{what} {failure}"));
        }
    }
    /// Whether it ended by itself, and then whether that was how an app is quit.
    fn over(&mut self) -> Option<bool> {
        let status = self.0.try_wait().ok()??;
        Some(status.success())
    }
    fn end(mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Windows {
    folder: PathBuf,
    program: PathBuf,
    server: String,
    count: u32,
    /// How many changes came through.
    reloads: u32,
}
impl Windows {
    /// A window of the last build. From a copy of its own: the next build writes over the program.
    fn open(&mut self, reloads: u32) -> std::io::Result<(Shown, PathBuf)> {
        let place = |count: u32| self.folder.join(count.to_string());
        let _ = fs::remove_dir_all(place(self.count.wrapping_sub(1)));
        self.count += 1;
        fs::create_dir_all(place(self.count))?;
        let program = place(self.count).join("SimpMusic");
        fs::copy(&self.program, &program)?;
        let mut window = Command::new(&program);
        if env::var_os("RUST_BACKTRACE").is_none() {
            window.env("RUST_BACKTRACE", "1");
        }
        let mut window = window
            .env(FOLDER, &self.folder)
            .env(SERVER, &self.server)
            .env(RELOADS, reloads.to_string())
            // The app starts its server with this, and here finds the one that runs. Its end leaves that alone.
            .env(
                "SIMPMUSIC_SERVER_CMD",
                format!("echo \"${SERVER}\"; exec cat"),
            )
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let said = Said::by(&mut window);
        Ok((Shown(window, said), program.with_file_name(SHOWN)))
    }

    /// Puts a new window in the place of the one there is, which goes once the new one shows its page. Where that one
    /// does not come up, the one before stays. False when that was quit in the meantime.
    fn replace(&mut self, window: &mut Option<Shown>, how: How) -> Result<bool, Failure> {
        let kept = self.folder.join(KEPT);
        if let Some(old) = window {
            let last = fs::read(&kept).ok();
            let _ = fs::remove_file(&kept);
            old.tell("leave");
            if !wait(Duration::from_secs(10), || {
                kept.exists() || old.over().is_some()
            }) && let Some(last) = last
            {
                let _ = fs::write(&kept, last);
            }
        }
        if how == How::Afresh {
            let beside = fs::read(&kept)
                .ok()
                .and_then(|kept| serde_json::from_slice::<Kept>(&kept).ok())
                .map(|before| Kept {
                    active: before.active,
                    logs: before.logs,
                    notes: before.notes,
                    ..Kept::default()
                });
            let _ = fs::write(kept, serde_json::to_vec(&beside).unwrap_or_default());
        }
        let reloads = self.reloads + u32::from(how == How::Changed);
        let (mut new, shown) = self
            .open(reloads)
            .map_err(|error| Failure::new("The new window does not start", error.to_string()))?;
        if let Some(old) = window {
            wait(Duration::from_secs(20), || {
                shown.exists() || new.over().is_some() || old.over() == Some(true)
            });
            // Quit by the user in the meantime, which the loop sees.
            let quit = old.over() == Some(true);
            if quit || !shown.exists() {
                let _ = new.0.kill();
                let _ = new.0.wait();
                if quit {
                    return Ok(false);
                }
                let trace = panic(&new.1.whole()).details;
                return Err(Failure::new("The new window does not come up", trace));
            }
        }
        if let Some(old) = window.replace(new) {
            old.end();
        }
        self.reloads = reloads;
        Ok(true)
    }
}

/// What a new window is there for.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Changed,
    /// It takes over all the one before had open.
    Same,
    /// It stands where the one before did, and takes nothing else over.
    Afresh,
}

fn wait(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while !done() {
        if Instant::now() > deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(15));
    }
    true
}

/// Has the server end, which saves the queue once this is closed.
fn end(java: &mut Child) {
    drop(java.stdin.take());
    if !wait(Duration::from_secs(20), || {
        !matches!(java.try_wait(), Ok(None))
    }) {
        let _ = java.kill();
        let _ = java.wait();
    }
}

fn build(command: &OsStr) -> Command {
    let mut build = Command::new("sh");
    build.arg("-c").arg(command).stdin(Stdio::null());
    build
}

struct Building {
    build: Child,
    said: Said,
    started: Instant,
}
impl Building {
    fn start(command: &OsStr) -> std::io::Result<Self> {
        let mut build = build(command);
        // It speaks to a pipe now, and would leave its colours out.
        if std::io::stderr().is_terminal() {
            build.env("CARGO_TERM_COLOR", "always");
        }
        let mut build = build.stderr(Stdio::piped()).spawn()?;
        Ok(Self {
            said: Said::by(&mut build),
            build,
            started: Instant::now(),
        })
    }
}

/// Another number whenever a file of the sources changes, comes or goes.
fn sources() -> u64 {
    fn add(path: &Path, sum: &mut u64) {
        let hidden = |name: &str| name.starts_with('.') || name.ends_with('~');
        let Ok(about) = path.metadata() else { return };
        if about.is_dir() {
            for entry in fs::read_dir(path).into_iter().flatten().flatten() {
                if !hidden(&entry.file_name().to_string_lossy()) {
                    add(&entry.path(), sum);
                }
            }
        } else {
            let mut hasher = DefaultHasher::new();
            (path, about.len(), about.modified().ok()).hash(&mut hasher);
            *sum = sum.wrapping_add(hasher.finish());
        }
    }
    let mut sum = 0;
    for path in SOURCES {
        add(Path::new(path), &mut sum);
    }
    sum
}

fn keep_running() {
    let (Some(command), Ok(program)) = (env::var_os(BUILD), env::current_exe()) else {
        eprintln!("This is what desktopRust/run.sh --hot runs.");
        return;
    };
    let inbox = Inbox::default();
    let link = platform::link(
        env::args_os()
            .skip(1)
            .filter_map(|arg| arg.into_string().ok()),
    );
    let Some(_running) = platform::begin(&inbox, link.as_deref()) else {
        return;
    };
    let folder = program.with_file_name("windows");
    let _ = fs::remove_dir_all(&folder);
    let log = fs::create_dir_all(&folder).and_then(|()| {
        let mut options = fs::OpenOptions::new();
        options.create(true).append(true).open(folder.join(LOG))
    });
    match log {
        Ok(log) => drop(LOG_FILE.set(Mutex::new(log))),
        Err(error) => {
            eprintln!("No room for the windows: {error}");
            return;
        }
    }
    // What was saved since run.sh built it. Mostly there is nothing to do, and the server takes longer.
    let mut built = sources();
    let mut kotlin = Kotlin::new();
    let first = build(&command).spawn();
    let server = server::hosted();
    let _ = first.and_then(|mut build| build.wait());
    let Some((mut java, server)) = server else {
        eprintln!("The SimpMusic server does not start.");
        return;
    };
    let mut windows = Windows {
        folder,
        program,
        server,
        count: 0,
        reloads: 0,
    };
    let mut window = None;
    // Why the last change is not in, for as long as it is not.
    let mut failure = windows.replace(&mut window, How::Same).err();
    let mut building: Option<Building> = None;
    let mut crashes: Vec<Instant> = Vec::new();
    // By a button beside the window. What a build has to be over for waits here.
    let mut asked = String::new();
    // What the window is to be swapped for once nothing is being built.
    let mut swap = None;
    // How the server stands to its code, and which window has heard it.
    let mut told = (0, Code::Current);
    say("Hot reload is on: save a file under desktopRust/ and the window follows.");
    loop {
        thread::sleep(Duration::from_millis(match building {
            Some(_) => 20,
            None => 300,
        }));
        while let Some(message) = inbox.take() {
            let Some(window) = &mut window else { continue };
            match message {
                Message::Restore => window.tell("restore"),
                Message::OpenUrls(urls) => urls
                    .iter()
                    .for_each(|url| window.tell(&format!("open {url}"))),
                _ => (),
            }
        }
        if let Some(shown) = &mut window
            && let Ok(Some(status)) = shown.0.try_wait()
        {
            if status.success() {
                break;
            }
            let crash = panic(&shown.1.whole());
            window = None;
            crashes.retain(|at| at.elapsed() < Duration::from_secs(30));
            crashes.push(Instant::now());
            // Its page may be what it goes down with.
            let how = match crashes.len() {
                1 => Some(How::Same),
                2 => Some(How::Afresh),
                _ => None,
            };
            let back = how.map(|how| windows.replace(&mut window, how));
            if let Some(window) = &mut window {
                say(&format!("The window ended with {status}, and is back."));
                window.show("crashed", &crash);
                if let Some(failure) = &failure {
                    window.show("failed", failure);
                }
            } else {
                say(&format!(
                    "The window ended with {status}. The next change brings it back."
                ));
            }
            if let Some(Err(why)) = back {
                say(&format!("{}: {}", why.reason, why.details));
            }
        }
        let what = fs::read_to_string(windows.folder.join(ASKED)).unwrap_or_default();
        if !what.is_empty() {
            let _ = fs::remove_file(windows.folder.join(ASKED));
            match what.as_str() {
                "server" => kotlin.build(),
                "later" => kotlin.put_away(),
                _ => asked = what,
            }
        }
        kotlin.look();
        if told != (windows.count, kotlin.code.clone())
            && let Some(window) = &mut window
            && let Ok(code) = serde_json::to_string(&kotlin.code)
        {
            window.tell(&format!("server {code}"));
            told = (windows.count, kotlin.code.clone());
        }
        if let Ok(Some(status)) = java.try_wait() {
            // A restored backup ends the server to be read by a new one.
            let next = (status.code() == Some(server::RESTART)).then(server::hosted);
            let Some((next, server)) = next.flatten() else {
                eprintln!("The SimpMusic server ended with {status}.");
                break;
            };
            java = next;
            windows.server = server;
            swap = Some(How::Same);
        }
        if let Some(Building { build, said, .. }) = &mut building {
            match build.try_wait() {
                Ok(None) => continue,
                Ok(Some(status)) if status.success() => swap = Some(How::Changed),
                _ => {
                    say("It does not build. The window stays as it was.");
                    let why = Failure::new("It does not build", errors(&said.whole()));
                    if let Some(window) = &mut window {
                        window.show("failed", &why);
                    }
                    failure = Some(why);
                    building = None;
                }
            }
        }
        let asked = std::mem::take(&mut asked);
        if asked == "reset" {
            swap = Some(How::Afresh);
        }
        let is_built = kotlin.is_built();
        if is_built || asked == "restart" {
            if let Some(window) = &mut window {
                window.tell("building");
            }
            end(&mut java);
            let next = if is_built {
                kotlin.start()
            } else {
                server::hosted()
            };
            let Some((next, server)) = next else {
                eprintln!("The SimpMusic server does not start again.");
                break;
            };
            java = next;
            windows.server = server;
            let came_through = is_built && kotlin.code == Code::Current;
            if came_through {
                say("The server is the new one.");
            }
            swap = swap.or(Some(if came_through {
                How::Changed
            } else {
                How::Same
            }));
        }
        if let Some(how) = swap.take() {
            let started = building.take().map(|building| building.started);
            if started.is_none()
                && let Some(window) = &mut window
            {
                window.tell("building");
            }
            let compiled = started.map(|started| started.elapsed());
            match windows.replace(&mut window, how) {
                Ok(true) => {
                    if let (Some(started), Some(compiled)) = (started, compiled) {
                        failure = None;
                        say(&format!(
                            "Reloaded in {:.1} s, {:.1} of them building.",
                            started.elapsed().as_secs_f32(),
                            compiled.as_secs_f32()
                        ));
                    }
                }
                Ok(false) => (),
                Err(why) => {
                    say(&format!("{}. The one before stays.", why.reason));
                    failure = Some(why);
                }
            }
            if let (Some(failure), Some(window)) = (&failure, &mut window) {
                window.show("failed", failure);
            }
        }
        let now = sources();
        if now == built && asked != "reload" {
            continue;
        }
        // Files that come over the network come one after the other.
        thread::sleep(Duration::from_millis(150));
        if sources() != now {
            continue;
        }
        built = now;
        match Building::start(&command) {
            Ok(build) => {
                building = Some(build);
                if let Some(window) = &mut window {
                    window.tell("building");
                }
            }
            Err(error) => say(&format!("The build does not start: {error}")),
        }
    }
    if let Some(window) = window {
        window.end();
    }
    let _ = fs::remove_dir_all(windows.folder);
    end(&mut java);
    kotlin.end();
    // Its compilers would go on without it.
    if let Some(mut building) = building {
        let _ = building.build.wait();
    }
}

// ---- The window

/// Where a window stands. macOS counts from the corner of the screen it is on, so the screen belongs to it.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Spot {
    screen: Option<u64>,
    /// Left, top, width and height.
    place: [f32; 4],
}
impl Spot {
    fn of(window: &Window, cx: &App) -> Self {
        let Bounds { origin, size } = window.window_bounds().get_bounds();
        Self {
            screen: window.display(cx).map(|screen| screen.id().into()),
            place: [origin.x, origin.y, size.width, size.height].map(f32::from),
        }
    }
    fn screen(self) -> Option<DisplayId> {
        self.screen.map(DisplayId::new)
    }
    fn bounds(self) -> Bounds<Pixels> {
        let [x, y, width, height] = self.place;
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }
}

#[derive(Serialize, Deserialize)]
struct Stands {
    spot: Spot,
    maximized: bool,
    fullscreen: bool,
}
impl Stands {
    fn tell(window: &Window, cx: &App) {
        let stands = Self {
            spot: Spot::of(window, cx),
            maximized: matches!(window.window_bounds(), WindowBounds::Maximized(_)),
            // Linux does not say it with the bounds.
            fullscreen: window.is_fullscreen(),
        };
        put(&folder().with_file_name(STANDS), &stands);
    }
}

/// Writes a file whole or not at all.
fn put(file: &Path, content: &impl Serialize) {
    let new = file.with_extension("new");
    let _ = serde_json::to_vec(content)
        .map_err(std::io::Error::other)
        .and_then(|content| fs::write(&new, content))
        .and_then(|()| fs::rename(&new, file));
}

/// What a window leaves for the one that takes its place.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    active: bool,
    /// Closed, with the music going on.
    hidden: bool,
    minimized: bool,
    tab: Option<ui::nav::Route>,
    pages: Vec<ui::nav::Route>,
    panel: bool,
    lyrics: bool,
    mini: Option<Spot>,
    scrolled: HashMap<String, f32>,
    /// Where the windows with the log and with what went wrong stand, when they are open.
    logs: Option<Spot>,
    notes: Option<Spot>,
    /// What the server had to ask the network for.
    answers: HashMap<String, String>,
}

struct Answers {
    before: HashMap<String, String>,
    slow: HashMap<String, String>,
    /// How often they were thrown away.
    changes: u32,
}

/// None in the first window.
static BEFORE: LazyLock<Mutex<Option<Kept>>> = LazyLock::new(|| {
    let kept = fs::read(folder().join(KEPT)).ok();
    Mutex::new(kept.and_then(|kept| serde_json::from_slice(&kept).ok()))
});
static ANSWERS: LazyLock<Mutex<Answers>> = LazyLock::new(|| {
    let mut before = BEFORE.lock().unwrap();
    let before = before
        .as_mut()
        .map(|kept| std::mem::take(&mut kept.answers));
    Mutex::new(Answers {
        before: before.unwrap_or_default(),
        slow: HashMap::new(),
        changes: 0,
    })
});
/// Requests that are on their way.
static ASKING: AtomicUsize = AtomicUsize::new(0);
static CAME_BACK: AtomicBool = AtomicBool::new(false);
/// Whether there was a window before this one.
static IN_PLACE: AtomicBool = AtomicBool::new(false);
/// Whether it has all that the window before had.
static SETTLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static SCROLLED: RefCell<HashMap<String, Rc<dyn ScrollbarHandle>>> = RefCell::default();
    static TO_SCROLL: RefCell<HashMap<String, f32>> = RefCell::default();
    static WINDOW: Cell<Option<AnyWindowHandle>> = const { Cell::new(None) };
}

fn folder() -> PathBuf {
    env::var_os(FOLDER).map(PathBuf::from).unwrap_or_default()
}

/// Whether this window took the place of another: it is no new start of the app, with all that it says then.
pub(crate) fn in_place() -> bool {
    IN_PLACE.load(Ordering::Relaxed)
}

/// Whether what opens now was open before, and not opened by the user.
pub(crate) fn coming_back() -> bool {
    in_place() && !SETTLED.load(Ordering::Relaxed)
}

/// Where the window before stood, and without taking the focus from the editor.
pub(crate) fn place(options: WindowOptions) -> WindowOptions {
    // Each has a folder with its number (Windows::open).
    let in_place = env::current_exe().is_ok_and(|program| {
        let number = program.parent().and_then(Path::file_name);
        number.is_some_and(|number| number != "1")
    });
    IN_PLACE.store(in_place, Ordering::Relaxed);
    let before = fs::read(folder().with_file_name(STANDS)).ok();
    let Some(before) = before.and_then(|told| serde_json::from_slice::<Stands>(&told).ok()) else {
        return options;
    };
    let bounds = before.spot.bounds();
    let bounds = match (before.fullscreen, before.maximized) {
        (true, _) => WindowBounds::Fullscreen(bounds),
        (_, true) => WindowBounds::Maximized(bounds),
        _ => WindowBounds::Windowed(bounds),
    };
    WindowOptions {
        window_bounds: Some(bounds),
        display_id: before.spot.screen(),
        focus: options.focus && !in_place,
        ..options
    }
}

/// All but invisible while its page comes up, over the window it takes the place of. Not wholly: the system would
/// have it stop drawing. The mouse is for the one that is seen.
fn veil(window: &Window, veiled: bool) {
    #[cfg(target_os = "macos")]
    if let Some(window) = platform::window_of(window) {
        window.setAlphaValue(if veiled { 0.01 } else { 1. });
        window.setIgnoresMouseEvents(veiled);
    }
    #[cfg(target_os = "linux")]
    if let Some(window) = platform::window_of(window)
        && let Err(error) = platform::veil(window, veiled)
    {
        eprintln!("The window can't be shown or hidden: {error}");
    }
}

/// Listens to the process that stays.
pub(crate) fn attach(inbox: Inbox<Message>, window: &mut Window, cx: &mut App) {
    let lines = Inbox::<String>::default();
    let heard = lines.clone();
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            heard.send(line);
        }
        // It is gone, and the server with it.
        std::process::exit(0);
    });
    if in_place() {
        veil(window, true);
    }
    Stands::tell(window, cx);
    edge(cx).update(cx, |_, cx| {
        cx.observe_window_bounds(window, |_, window, cx| Stands::tell(window, cx))
            .detach();
        // Which screen it is on is known only after it has moved there.
        cx.observe_window_display(window, |_, window, cx| Stands::tell(window, cx))
            .detach();
    });
    let window = window.window_handle();
    WINDOW.set(Some(window));
    // Whatever keeps its page from coming up, it is not to stay out of sight.
    cx.spawn(async move |cx| {
        let timer = cx.background_executor().timer(Duration::from_secs(10));
        timer.await;
        let _ = window.update(cx, |_, window, _| veil(window, false));
    })
    .detach();
    cx.spawn(async move |cx| {
        loop {
            let line = lines.next().await;
            if line == "leave" {
                cx.update(|cx| leave(window, cx));
            } else if line == "building" {
                cx.update(|cx| tell_edge(Reload::Building, cx));
            } else if let Some(why) = line.strip_prefix("failed ") {
                let why = trouble(
                    "Reload failed",
                    serde_json::from_str(why).unwrap_or_default(),
                );
                cx.update(|cx| tell_edge(Reload::Failed(why), cx));
            } else if let Some(code) = line.strip_prefix("server ") {
                let code = serde_json::from_str(code).unwrap_or_default();
                cx.update(|cx| tell_server(code, cx));
            } else if let Some(why) = line.strip_prefix("crashed ") {
                let why = trouble(
                    "UI exception",
                    serde_json::from_str(why).unwrap_or_default(),
                );
                cx.update(|cx| {
                    edge(cx).update(cx, |edge, cx| {
                        edge.crash = Some((why, true));
                        cx.notify();
                    });
                });
            } else if line == "restore" {
                inbox.send(Message::Restore);
            } else if let Some(url) = line.strip_prefix("open ") {
                inbox.send(Message::OpenUrls(vec![url.into()]));
            }
        }
    })
    .detach();
}

fn trouble(title: &'static str, failure: Failure) -> Trouble {
    let Failure { reason, details } = failure;
    Trouble {
        title,
        message: reason.into(),
        details: details.into(),
    }
}

fn leave(window: AnyWindowHandle, cx: &mut App) {
    let (tab, pages) = ui::nav::kept(cx);
    let [logs, notes] = beside::kept(cx);
    let mut kept = Kept {
        hidden: !platform::is_shown(cx),
        tab: Some(tab),
        pages,
        panel: ui::player::is_open(cx),
        lyrics: ui::player::lyrics_state(cx).read(cx).full_window,
        mini: ui::mini_window::handle(cx).and_then(|mini| {
            let spot = mini.update(cx, |_, window, cx| Spot::of(window, cx));
            spot.ok()
        }),
        scrolled: SCROLLED.with_borrow(|areas| {
            let place = |area: &Rc<dyn ScrollbarHandle>| f32::from(area.offset().y);
            areas
                .iter()
                .map(|(id, area)| (id.clone(), place(area)))
                .collect()
        }),
        logs,
        notes,
        answers: ANSWERS.lock().unwrap().slow.clone(),
        ..Kept::default()
    };
    let _ = window.update(cx, |_, window, _| {
        kept.active = window.is_window_active();
        kept.minimized = platform::is_minimized(window);
    });
    put(&folder().join(KEPT), &kept);
}

/// The server has told of the settings, which the pages need. Opens what the window before had open.
pub(crate) fn come_back(cx: &mut App) {
    if CAME_BACK.swap(true, Ordering::Relaxed) {
        return;
    }
    let before = BEFORE.lock().unwrap().take();
    let active = before.as_ref().is_some_and(|before| before.active);
    let hidden = before.as_ref().is_some_and(|before| before.hidden);
    let minimized = before.as_ref().is_some_and(|before| before.minimized);
    let pages = before
        .as_ref()
        .map(|before| [before.logs, before.notes])
        .unwrap_or_default();
    if let Some(before) = before {
        TO_SCROLL.set(before.scrolled);
        if let Some(tab) = before.tab {
            ui::nav::come_back(tab, before.pages, cx);
        }
        if before.lyrics {
            ui::player::open_lyrics(cx);
        } else if before.panel {
            ui::player::open_panel(cx);
        }
        if let Some(spot) = before.mini {
            ui::mini_window::open_at(spot.bounds(), spot.screen(), cx);
        }
    }
    cx.spawn(async move |cx| {
        let since = Instant::now();
        let mut quiet = 0;
        // Pictures fade in for a moment once they are there.
        while quiet < 10 && since.elapsed() < Duration::from_secs(3) {
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
            let pictures = cx.update(|cx| ui::session::artwork(cx).read(cx).is_loading());
            quiet = if ASKING.load(Ordering::Relaxed) == 0 && !pictures {
                quiet + 1
            } else {
                0
            };
        }
        if let Some(window) = WINDOW.get() {
            let _ = window.update(cx, |_, window, cx| {
                if hidden {
                    platform::close(window, cx);
                }
                // A minimized one is again once the bar stands beside it (beside.rs).
                if !minimized {
                    veil(window, false);
                }
                if active {
                    cx.activate(true);
                    window.activate_window();
                }
            });
        }
        // From here on a page asks anew.
        ANSWERS.lock().unwrap().before.clear();
        SETTLED.store(true, Ordering::Relaxed);
        if in_place() {
            cx.update(|cx| {
                // The next change may be on its way already.
                if matches!(edge(cx).read(cx).state, Reload::None) {
                    tell_edge(Reload::Done, cx);
                }
            });
        }
        if let Some(window) = WINDOW.get() {
            cx.update(|cx| beside::install(window, pages, minimized, cx));
        }
        let _ = env::current_exe().and_then(|program| fs::write(program.with_file_name(SHOWN), ""));
        cx.background_executor().timer(Duration::from_secs(2)).await;
        TO_SCROLL.set(HashMap::new());
    })
    .detach();
}

/// What became of the last change.
#[derive(Default)]
enum Reload {
    #[default]
    None,
    Building,
    Done,
    Failed(Trouble),
}

/// What the window itself shows of all this, over its page.
pub(crate) struct Edge {
    state: Reload,
    since: Instant,
    /// Why it failed was read and put away. The red stays.
    read: bool,
    /// What the window before went down with, and whether that is still to be read.
    crash: Option<(Trouble, bool)>,
    scroll: ScrollHandle,
    server: Code,
}

struct TheEdge(Entity<Edge>);
impl Global for TheEdge {}

pub(crate) fn edge(cx: &mut App) -> Entity<Edge> {
    if let Some(edge) = cx.try_global::<TheEdge>() {
        return edge.0.clone();
    }
    let edge = cx.new(|cx| Edge {
        state: Reload::None,
        since: cx.background_executor().now(),
        read: false,
        crash: None,
        scroll: ScrollHandle::new(),
        server: Code::Current,
    });
    cx.set_global(TheEdge(edge.clone()));
    edge
}

fn tell_server(code: Code, cx: &mut App) {
    edge(cx).update(cx, |edge, cx| {
        edge.server = code;
        cx.notify();
    });
}

fn tell_edge(state: Reload, cx: &mut App) {
    let failed = matches!(state, Reload::Failed(_));
    edge(cx).update(cx, |edge, cx| {
        let since = cx.background_executor().now();
        edge.state = state;
        edge.since = since;
        edge.read = false;
        edge.scroll = ScrollHandle::new();
        cx.notify();
        if !failed {
            return;
        }
        // It says how long ago that was.
        cx.spawn(async move |edge, cx| {
            loop {
                let wait = cx.background_executor().timer(Duration::from_secs(10));
                wait.await;
                let shown = edge.update(cx, |edge, cx| {
                    cx.notify();
                    edge.since == since && !edge.read
                });
                if !matches!(shown, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    });
}

impl Edge {
    fn state(&self, cx: &App) -> ReloadState {
        let now = cx.background_executor().now();
        let run = now.saturating_duration_since(self.since);
        match self.state {
            Reload::None => ReloadState::Idle,
            Reload::Building => ReloadState::Building(run),
            Reload::Done => ReloadState::Done(run),
            Reload::Failed(_) => ReloadState::Failed(run),
        }
    }

    /// All that is wrong, the last of it first.
    fn troubles(&self) -> Vec<Trouble> {
        let failed = match &self.state {
            Reload::Failed(why) => Some(why.clone()),
            _ => None,
        };
        let server = match &self.server {
            // What the big button says already makes room for the first of what was wrong.
            Code::Failed { why, .. } => Some(Trouble {
                message: why
                    .details
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned()
                    .into(),
                ..trouble("Restart failed", why.clone())
            }),
            _ => None,
        };
        let crash = self.crash.as_ref().map(|(why, _)| why.clone());
        failed.into_iter().chain(server).chain(crash).collect()
    }
}

/// The first place in the sources that `said` names, for an editor to open.
fn place_in(said: &str) -> Option<SharedString> {
    let place = said
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("--> "))?;
    let place = env::current_dir().ok()?.join(place);
    Some(place.to_string_lossy().into_owned().into())
}

impl Render for Edge {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state(cx);
        let edge = cx.entity();
        let error = match (&self.state, state) {
            (Reload::Failed(why), ReloadState::Failed(run)) if !self.read => Some(ReloadError {
                trouble: why.clone(),
                file: place_in(&why.details),
                run,
                scroll: self.scroll.clone(),
                dismiss: Rc::new({
                    let edge = edge.clone();
                    move |_, cx| {
                        edge.update(cx, |edge, cx| {
                            edge.read = true;
                            cx.notify();
                        });
                    }
                }),
            }),
            _ => None,
        };
        let crash = match &self.crash {
            Some((why, true)) => Some(Crash {
                trouble: why.clone(),
                scroll: self.scroll.clone(),
                restart: Rc::new(|_, cx| ask("restart", cx)),
                shut_down: Rc::new(|_, cx| platform::quit(cx)),
                close: Rc::new(move |_, cx| {
                    edge.update(cx, |edge, cx| {
                        if let Some((_, unread)) = &mut edge.crash {
                            *unread = false;
                        }
                        cx.notify();
                    });
                }),
            }),
            _ => None,
        };
        gpui_kit::div()
            .children(crash)
            .children(error)
            .child(ReloadEdge(state))
    }
}

/// Told of everything that scrolls as its bar is drawn. Takes it to where it was in the window before, as far as it
/// is laid out by now. A list has no height at all until it is drawn after it was filled, and takes any place for its
/// end then, the very top as well: it is left alone meanwhile.
pub(crate) fn scrolled(id: &ElementId, area: &Rc<dyn ScrollbarHandle>, window: &mut Window) {
    let id = id.to_string();
    let left = TO_SCROLL.with_borrow(|places| places.get(&id).copied());
    if let Some(y) = left.filter(|y| *y < 0.) {
        let room = f32::from(area.content_size().height - area.viewport_bounds().size.height);
        if room > 0. {
            area.set_offset(point(area.offset().x, px(y.max(-room))));
        }
        if room >= -y {
            TO_SCROLL.with_borrow_mut(|places| places.remove(&id));
        }
        window.on_next_frame(|window, _| window.refresh());
    }
    SCROLLED.with_borrow_mut(|areas| areas.insert(id, area.clone()));
}

/// Between the app and the server: what took that a while is answered with what the window before got.
pub(crate) fn answers(
    request: Request<SendBody>,
    next: MiddlewareNext,
) -> Result<Response<Body>, ureq::Error> {
    if request.method() != Method::GET {
        // Every window sends these by itself. Any other may have changed what the answers say.
        let path = request.uri().path();
        let harmless = path.starts_with("/telemetry") || path.starts_with("/window/");
        let answer = next.handle(request);
        if !harmless {
            let mut answers = ANSWERS.lock().unwrap();
            answers.before.clear();
            answers.slow.clear();
            answers.changes += 1;
        }
        return answer;
    }
    let url = request.uri().to_string();
    let json = |answer: String| Body::builder().data(answer);
    let changes = {
        let mut answers = ANSWERS.lock().unwrap();
        if let Some(answer) = answers.before.remove(&url) {
            answers.slow.insert(url, answer.clone());
            return Ok(Response::new(json(answer)));
        }
        answers.changes
    };
    ASKING.fetch_add(1, Ordering::Relaxed);
    let since = Instant::now();
    let answer = next.handle(request).and_then(|mut answer| {
        // The others are pictures and streams without an end.
        if answer.status() != 200 || answer.body().mime_type() != Some("application/json") {
            return Ok(answer);
        }
        let body = answer.body_mut().with_config().limit(u64::MAX);
        let text = body.read_to_string()?;
        let mut answers = ANSWERS.lock().unwrap();
        let slow = since.elapsed() > Duration::from_millis(100);
        if answers.changes == changes && (slow || answers.slow.contains_key(&url)) {
            answers.slow.insert(url, text.clone());
        }
        Ok(answer.map(|_| json(text)))
    });
    ASKING.fetch_sub(1, Ordering::Relaxed);
    answer
}

#[cfg(test)]
mod tests {
    use super::{ANSWERS, answers};
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        sync::atomic::{AtomicUsize, Ordering},
        sync::{Arc, Mutex},
        thread,
        time::Duration,
    };

    #[test]
    fn a_page_is_answered_with_its_own_answer_until_something_is_changed() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        // Says after a while what it was asked for.
        thread::spawn(move || {
            for mut stream in listener.incoming().map_while(Result::ok) {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().unwrap().unwrap();
                lines
                    .map_while(Result::ok)
                    .take_while(|line| !line.is_empty())
                    .for_each(drop);
                count.fetch_add(1, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(120));
                let said = format!("\"{}\"", first.split(' ').nth(1).unwrap());
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=UTF-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{said}",
                    said.len()
                );
            }
        });
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .middleware(answers)
            .build()
            .into();
        let album = |id: &str| -> String {
            let request = agent.get(format!("http://127.0.0.1:{port}/album"));
            let mut answer = request.query("id", id).call().unwrap();
            answer.body_mut().read_json().unwrap()
        };
        // What a new window starts with.
        let reload = || {
            let mut answers = Mutex::lock(&ANSWERS).unwrap();
            answers.before = std::mem::take(&mut answers.slow);
        };
        assert_eq!(album("a"), "/album?id=a");
        assert_eq!(album("b"), "/album?id=b");
        reload();
        assert_eq!(album("b"), "/album?id=b");
        assert_eq!(album("a"), "/album?id=a");
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        // A second window still has them, without having asked itself.
        reload();
        assert_eq!(album("a"), "/album?id=a");
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        let like = format!("http://127.0.0.1:{port}/album/like");
        agent.post(like).send_empty().unwrap();
        reload();
        assert_eq!(album("a"), "/album?id=a");
        assert_eq!(asked.load(Ordering::SeqCst), 4);
    }
}

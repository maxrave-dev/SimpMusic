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

use crate::{
    api::{Inbox, Message},
    platform, server, ui,
};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, ElementId, Window, WindowBounds, WindowOptions,
    base::ScrollbarHandle, point, px, size,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    env,
    ffi::OsStr,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    rc::Rc,
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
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
/// In the folder: what a window leaves for the next.
const KEPT: &str = "kept.json";
/// Beside the program of a window: that it is on screen.
const SHOWN: &str = "shown";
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

struct Shown(Child);
impl Shown {
    fn tell(&mut self, what: &str) {
        if let Some(stdin) = &mut self.0.stdin {
            let _ = writeln!(stdin, "{what}");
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
}
impl Windows {
    /// A window of the last build. From a copy of its own: the next build writes over the program.
    fn open(&mut self) -> std::io::Result<(Shown, PathBuf)> {
        let place = |count: u32| self.folder.join(count.to_string());
        let _ = fs::remove_dir_all(place(self.count.wrapping_sub(1)));
        self.count += 1;
        fs::create_dir_all(place(self.count))?;
        let program = place(self.count).join("SimpMusic");
        fs::copy(&self.program, &program)?;
        let window = Command::new(&program)
            .env(FOLDER, &self.folder)
            .env(SERVER, &self.server)
            // The app starts its server with this, and here finds the one that runs. Its end leaves that alone.
            .env(
                "SIMPMUSIC_SERVER_CMD",
                format!("echo \"${SERVER}\"; exec cat"),
            )
            .stdin(Stdio::piped())
            .spawn()?;
        Ok((Shown(window), program.with_file_name(SHOWN)))
    }

    /// Puts a new window in the place of the one there is, which goes once the new one shows its page. Where that one
    /// does not come up, the one before stays.
    fn replace(&mut self, window: &mut Option<Shown>) -> bool {
        if let Some(old) = window {
            let kept = self.folder.join(KEPT);
            let last = fs::read(&kept).ok();
            let _ = fs::remove_file(&kept);
            old.tell("leave");
            if !wait(Duration::from_secs(10), || {
                kept.exists() || old.over().is_some()
            }) && let Some(last) = last
            {
                let _ = fs::write(kept, last);
            }
        }
        let (mut new, shown) = match self.open() {
            Ok(new) => new,
            Err(error) => {
                eprintln!("The new window does not start: {error}");
                return false;
            }
        };
        if let Some(old) = window {
            wait(Duration::from_secs(20), || {
                shown.exists() || new.over().is_some() || old.over() == Some(true)
            });
            // Quit by the user in the meantime, which the loop sees.
            let quit = old.over() == Some(true);
            if quit || !shown.exists() {
                if !quit {
                    eprintln!("The new window does not come up. The one before stays.");
                }
                new.end();
                return false;
            }
        }
        if let Some(old) = window.replace(new) {
            old.end();
        }
        true
    }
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

fn build(command: &OsStr) -> std::io::Result<Child> {
    Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .spawn()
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
    if let Err(error) = fs::create_dir_all(&folder) {
        eprintln!("No room for the windows: {error}");
        return;
    }
    // What was saved since run.sh built it. Mostly there is nothing to do, and the server takes longer.
    let mut built = sources();
    let first = build(&command);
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
    };
    let mut window = None;
    windows.replace(&mut window);
    let mut building: Option<(Child, Instant)> = None;
    println!("Hot reload is on: save a file under desktopRust/ and the window follows.");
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
            eprintln!("The window ended with {status}. The next change brings it back.");
            window = None;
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
            windows.replace(&mut window);
        }
        if let Some((build, started)) = &mut building {
            let status = build.try_wait();
            if matches!(status, Ok(None)) {
                continue;
            }
            let compiled = started.elapsed();
            if !matches!(status, Ok(Some(status)) if status.success()) {
                eprintln!("It does not build. The window stays as it was.");
            } else if windows.replace(&mut window) {
                println!(
                    "Reloaded in {:.1} s, {:.1} of them building.",
                    started.elapsed().as_secs_f32(),
                    compiled.as_secs_f32()
                );
            }
            building = None;
        }
        let now = sources();
        if now == built {
            continue;
        }
        // Files that come over the network come one after the other.
        thread::sleep(Duration::from_millis(150));
        if sources() != now {
            continue;
        }
        built = now;
        match build(&command) {
            Ok(build) => building = Some((build, Instant::now())),
            Err(error) => eprintln!("The build does not start: {error}"),
        }
    }
    if let Some(window) = window {
        window.end();
    }
    let _ = fs::remove_dir_all(windows.folder);
    // The server saves the queue once this is closed.
    drop(java.stdin.take());
    if !wait(Duration::from_secs(20), || {
        !matches!(java.try_wait(), Ok(None))
    }) {
        let _ = java.kill();
    }
    // Its compilers would go on without it.
    if let Some((mut build, _)) = building {
        let _ = build.wait();
    }
}

// ---- The window

/// What a window leaves for the one that takes its place.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// Left, top, width and height.
    place: Option<[f32; 4]>,
    maximized: bool,
    fullscreen: bool,
    active: bool,
    /// Closed, with the music going on.
    hidden: bool,
    tab: Option<ui::nav::Route>,
    pages: Vec<ui::nav::Route>,
    panel: bool,
    lyrics: bool,
    mini: bool,
    scrolled: HashMap<String, f32>,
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
    let before = BEFORE.lock().unwrap();
    let Some(before) = before.as_ref() else {
        return options;
    };
    IN_PLACE.store(true, Ordering::Relaxed);
    let bounds = before.place.map(|[x, y, width, height]| {
        let bounds = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
        match (before.fullscreen, before.maximized) {
            (true, _) => WindowBounds::Fullscreen(bounds),
            (_, true) => WindowBounds::Maximized(bounds),
            _ => WindowBounds::Windowed(bounds),
        }
    });
    WindowOptions {
        window_bounds: bounds.or(options.window_bounds),
        focus: false,
        ..options
    }
}

/// All but invisible while its page comes up, over the window it takes the place of. Not wholly: the system would
/// have it stop drawing.
fn veil(window: &Window, veiled: bool) {
    #[cfg(target_os = "macos")]
    if let Some(window) = platform::window_of(window) {
        window.setAlphaValue(if veiled { 0.01 } else { 1. });
    }
    #[cfg(target_os = "linux")]
    if let Some(window) = platform::window_of(window) {
        let _ = platform::set_opacity(window, if veiled { 0.01 } else { 1. });
    }
}

/// Listens to the process that stays.
pub(crate) fn attach(inbox: Inbox<Message>, window: &Window, cx: &App) {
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
            } else if line == "restore" {
                inbox.send(Message::Restore);
            } else if let Some(url) = line.strip_prefix("open ") {
                inbox.send(Message::OpenUrls(vec![url.into()]));
            }
        }
    })
    .detach();
}

fn leave(window: AnyWindowHandle, cx: &mut App) {
    let (tab, pages) = ui::nav::kept(cx);
    let mut kept = Kept {
        hidden: !platform::is_shown(cx),
        tab: Some(tab),
        pages,
        panel: ui::player::is_open(cx),
        lyrics: ui::player::lyrics_state(cx).read(cx).full_window,
        mini: ui::mini_window::is_open(cx),
        scrolled: SCROLLED.with_borrow(|areas| {
            let place = |area: &Rc<dyn ScrollbarHandle>| f32::from(area.offset().y);
            areas
                .iter()
                .map(|(id, area)| (id.clone(), place(area)))
                .collect()
        }),
        answers: ANSWERS.lock().unwrap().slow.clone(),
        ..Kept::default()
    };
    let _ = window.update(cx, |_, window, _| {
        let bounds = window.window_bounds();
        // Linux does not say it with the bounds.
        kept.fullscreen = window.is_fullscreen();
        kept.maximized = matches!(bounds, WindowBounds::Maximized(_));
        kept.active = window.is_window_active();
        let Bounds { origin, size } = bounds.get_bounds();
        kept.place = Some([origin.x, origin.y, size.width, size.height].map(f32::from));
    });
    let new = folder().join("kept.new");
    let _ = serde_json::to_vec(&kept)
        .map_err(std::io::Error::other)
        .and_then(|kept| fs::write(&new, kept))
        .and_then(|()| fs::rename(&new, folder().join(KEPT)));
}

/// The server has told of the settings, which the pages need. Opens what the window before had open.
pub(crate) fn come_back(cx: &mut App) {
    if CAME_BACK.swap(true, Ordering::Relaxed) {
        return;
    }
    let before = BEFORE.lock().unwrap().take();
    let active = before.as_ref().is_some_and(|before| before.active);
    let hidden = before.as_ref().is_some_and(|before| before.hidden);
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
        if before.mini {
            ui::mini_window::open(cx);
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
                veil(window, false);
                if active {
                    cx.activate(true);
                    window.activate_window();
                }
            });
        }
        // From here on a page asks anew.
        ANSWERS.lock().unwrap().before.clear();
        SETTLED.store(true, Ordering::Relaxed);
        let _ = env::current_exe().and_then(|program| fs::write(program.with_file_name(SHOWN), ""));
        cx.background_executor().timer(Duration::from_secs(2)).await;
        TO_SCROLL.set(HashMap::new());
    })
    .detach();
}

/// Told of everything that scrolls as its bar is drawn. Takes it to where it was in the window before, as far as it
/// is laid out by now.
pub(crate) fn scrolled(id: &ElementId, area: &Rc<dyn ScrollbarHandle>, window: &mut Window) {
    let id = id.to_string();
    let left = TO_SCROLL.with_borrow(|places| places.get(&id).copied());
    if let Some(y) = left {
        let room = f32::from(area.content_size().height - area.viewport_bounds().size.height);
        area.set_offset(point(area.offset().x, px(y.max(-room.max(0.)))));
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

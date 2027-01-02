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
//! What is left to do once the app cannot go on (CrashDialog.kt): a window with what happened, to be copied, after
//! which the app ends. A panic takes this process with it, so another one of the same program shows it; when the
//! server is gone for good, this one does.

use crate::{
    api::{self, Client, Report, duties::Crash},
    components::crash::CrashNotice,
    theme, version,
};
use gpui_kit::*;
use std::{
    backtrace::Backtrace,
    io::{Read as _, Write as _},
    panic::PanicHookInfo,
    process::{Command, Stdio},
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

/// The program's own word for "show the report on standard input, and nothing else".
const SHOW: &str = "--crash-report";
const SIZE: (f32, f32) = (700., 500.);
const LEAST: (f32, f32) = (500., 350.);

/// The server a panic is reported to.
static SERVER: Mutex<Option<Client>> = Mutex::new(None);

pub(in crate::ui) fn connected(client: Client) {
    if let Ok(mut server) = SERVER.lock() {
        *server = Some(client);
    }
}

/// From now on a panic in any thread ends the app with its report.
pub(in crate::ui) fn install() {
    static ENDING: AtomicBool = AtomicBool::new(false);
    let print = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        print(info);
        if ENDING.swap(true, Ordering::AcqRel) {
            // The first one is on its way out and takes this thread along.
            loop {
                thread::park();
            }
        }
        end(info);
        std::process::exit(1);
    }));
}

fn end(info: &PanicHookInfo) {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("panic");
    let location = info.location().map(ToString::to_string).unwrap_or_default();
    let thread = thread::current().name().unwrap_or("unnamed").to_owned();
    let trace = trace(&thread, message, &location, &Backtrace::force_capture());
    let report = Report {
        thread: Some(thread.clone()),
        trace,
    };
    crate::platform::leave();
    if let Err(error) = show_elsewhere(&report) {
        eprintln!("Couldn't show the crash report ({error}).");
    }
    // Whoever panicked may hold the lock.
    let server = SERVER.try_lock().ok().and_then(|server| server.clone());
    if let Some(server) = server {
        let crash = Crash {
            message,
            location: &location,
            thread: &thread,
            trace: &report.trace,
        };
        // It sends the report on before it answers, and this process ends then.
        let _ = api::duties::crash(&server, &crash, Duration::from_secs(3));
    }
}

fn trace(thread: &str, message: &str, location: &str, stack: &dyn std::fmt::Display) -> String {
    format!("thread '{thread}' panicked at {location}:\n{message}\nstack backtrace:\n{stack}")
}

fn show_elsewhere(report: &Report) -> anyhow::Result<()> {
    let mut window = Command::new(std::env::current_exe()?)
        .arg(SHOW)
        .stdin(Stdio::piped())
        .spawn()?;
    // Closed as it is dropped, which is where the report ends.
    let mut input = window.stdin.take().expect("piped standard input");
    input.write_all(&serde_json::to_vec(report)?)?;
    Ok(())
}

/// Whether this process was started to show a report. It shows it, and is over when that is closed.
pub(in crate::ui) fn shown_here() -> bool {
    if !std::env::args_os().skip(1).any(|arg| arg == SHOW) {
        return false;
    }
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    let report = serde_json::from_str(&text).unwrap_or_default();
    let (app, text_system) = theme::application();
    app.with_assets(crate::icons::Assets).run(move |cx| {
        theme::install(cx, text_system);
        open(report, cx);
    });
    true
}

/// In front of whatever is there. Closed, it takes the app with it.
pub(in crate::ui) fn open(report: Report, cx: &mut App) {
    let size = size(px(SIZE.0), px(SIZE.1));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        window_min_size: Some(gpui_kit::size(px(LEAST.0), px(LEAST.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(CrashNotice::WINDOW_TITLE.into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some(crate::platform::APP_ID.into()),
        ..WindowOptions::default()
    };
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        window.on_window_should_close(cx, |_, cx| {
            cx.quit();
            true
        });
        window.activate_window();
        cx.new(|_| CrashWindow::new(report))
    });
    cx.spawn(async move |cx| {
        if opening.await.is_err() {
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

pub struct CrashWindow {
    report: Report,
    scroll: ScrollHandle,
    copied: bool,
}

impl CrashWindow {
    pub fn new(report: Report) -> Self {
        Self {
            report,
            scroll: ScrollHandle::new(),
            copied: false,
        }
    }
}

impl Render for CrashWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        CrashNotice {
            version: version::current(),
            thread: self.report.thread.clone().map(Into::into),
            trace: self.report.trace.clone().into(),
            scroll: self.scroll.clone(),
            copied: self.copied,
            copy: Rc::new(move |_, cx| {
                let _ = view.update(cx, |view, cx| {
                    let trace = view.report.trace.clone();
                    cx.write_to_clipboard(ClipboardItem::new_string(trace));
                    view.copied = true;
                    cx.notify();
                });
            }),
            close: Rc::new(|_, cx| cx.quit()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Report, trace};

    #[test]
    fn a_report_reads_like_the_panic_and_arrives_whole() {
        let trace = trace(
            "main",
            "index out of bounds",
            "src/ui/home.rs:3:9",
            &"   0: main",
        );
        assert_eq!(
            trace,
            "thread 'main' panicked at src/ui/home.rs:3:9:\nindex out of bounds\nstack backtrace:\n   0: main"
        );
        let report = Report {
            thread: Some("main".into()),
            trace,
        };
        let sent = serde_json::to_vec(&report).unwrap();
        assert_eq!(serde_json::from_slice::<Report>(&sent).unwrap(), report);
    }
}

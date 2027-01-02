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

//! The server companion restarts after a restore, or once after an unexpected exit.

#![cfg(unix)]

use simpmusic_desktop::{
    api::{Inbox, Message, Report, ServerExit},
    server::Server,
};
use std::{
    pin::pin,
    sync::Arc,
    task::{Context, Poll, Waker},
    thread,
    time::{Duration, Instant},
};

fn next(inbox: &Inbox<Message>) -> Message {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut message = pin!(inbox.next());
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(message) = message.as_mut().poll(&mut cx) {
            return message;
        }
        assert!(Instant::now() < deadline, "the server said nothing");
        thread::sleep(Duration::from_millis(5));
    }
}

/// The one test of this binary, so nothing else reads the environment while it is changed.
#[test]
fn restore_and_one_crash_restart_the_companion_but_the_second_crash_stops_it() {
    let runs = std::env::temp_dir().join(format!(
        "simpmusic-restart-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&runs)
        .unwrap();
    // Restore, then a crash, then another crash, which says what it was.
    let script = format!(
        r#"echo run >> "{0}"; echo "SIMPMUSIC_SERVER port=9 token=ab"; [ $(wc -l < "{0}") -eq 1 ] && exit 10; echo 'SIMPMUSIC_SERVER crash={{"thread":"main","trace":"java.lang.Error"}}'; exit 1"#,
        runs.display()
    );
    unsafe { std::env::set_var("SIMPMUSIC_SERVER_CMD", script) };
    let inbox = Inbox::default();
    let server = Arc::new(Server::default());
    server.start(inbox.clone());
    let mut ready = 0;
    let stopped = loop {
        match next(&inbox) {
            Message::Ready(_) => ready += 1,
            Message::Stopped(reason) => break reason,
            _ => {}
        }
    };
    let runs_seen = std::fs::read_to_string(&runs).unwrap().lines().count();
    let _ = std::fs::remove_file(&runs);
    assert_eq!(
        (ready, runs_seen),
        (3, 3),
        "restored once and recovered from one crash"
    );
    assert!(matches!(stopped, ServerExit::Exited));
    let left = Report {
        thread: Some("main".into()),
        trace: "java.lang.Error".into(),
    };
    assert!(matches!(next(&inbox), Message::Crashed(report) if report == left));
}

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

//! What stands between an AI app and SimpMusic. The AI app starts this program and speaks MCP with it over stdin and
//! stdout; with `--listen`, started by SimpMusic itself, it takes AI apps of other devices over HTTP.

mod door;
mod launch;
mod server;
mod upstream;

use std::{env, ffi::OsString, path::PathBuf, process::ExitCode, sync::Arc};
use upstream::{Timing, Upstream};

struct Options {
    /// Another folder than `~/.simpmusic`, which only a dev run has. Nothing is opened for it.
    data: Option<PathBuf>,
    listen: bool,
    version: bool,
}

impl Options {
    fn read(arguments: impl Iterator<Item = OsString>) -> Option<Self> {
        let mut options = Self {
            data: None,
            listen: false,
            version: false,
        };
        let mut arguments = arguments;
        while let Some(argument) = arguments.next() {
            match argument.to_str()? {
                "--data" if options.data.is_none() => options.data = Some(arguments.next()?.into()),
                "--listen" if !options.listen => options.listen = true,
                "--version" if !options.version => options.version = true,
                _ => return None,
            }
        }
        (!options.version || !options.listen && options.data.is_none()).then_some(options)
    }
}

fn main() -> ExitCode {
    let Some(options) = Options::read(env::args_os().skip(1)) else {
        eprintln!("Usage: simpmusic-mcp [--data <folder>] [--listen] | --version");
        return ExitCode::from(2);
    };
    if options.version {
        println!("simpmusic-mcp {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("simpmusic-mcp could not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    let code = runtime.block_on(run(options));
    // A read of stdin cannot be taken back, and must not hold up the end.
    runtime.shutdown_background();
    code
}

async fn run(options: Options) -> ExitCode {
    let trial = Trial::read();
    let is_dev = options.data.is_some();
    let data = options
        .data
        .or(trial.data)
        .or_else(|| Some(env::home_dir()?.join(".simpmusic")));
    if options.listen {
        return door::run(data, trial.timing, trial.loopback).await;
    }
    let starter = trial
        .starter
        .or_else(|| (!is_dev).then(|| Arc::new(launch::open) as _));
    server::over_stdio(Arc::new(Upstream::new(data, None, starter, trial.timing))).await
}

/// What the tests change about a run, over `SIMPMUSIC_MCP_TEST`. A release does not look at it.
#[derive(Default)]
struct Trial {
    timing: Timing,
    data: Option<PathBuf>,
    starter: Option<upstream::Starter>,
    /// Listens on this computer alone, so that no firewall asks about a test.
    loopback: bool,
}

impl Trial {
    #[cfg(not(debug_assertions))]
    fn read() -> Self {
        Self::default()
    }

    #[cfg(debug_assertions)]
    fn read() -> Self {
        use std::{io::Write, time::Duration};
        let mut trial = Self::default();
        let Some(text) = env::var("SIMPMUSIC_MCP_TEST").ok() else {
            return trial;
        };
        let told: serde_json::Value =
            serde_json::from_str(&text).expect("SIMPMUSIC_MCP_TEST is JSON");
        let path = |name: &str| told[name].as_str().map(PathBuf::from);
        for (name, time) in [
            ("deadlineMs", &mut trial.timing.deadline),
            ("startupMs", &mut trial.timing.startup),
            ("pollMs", &mut trial.timing.poll),
            ("watchMs", &mut trial.timing.watch),
        ] {
            if let Some(told) = told[name].as_u64() {
                *time = Duration::from_millis(told);
            }
        }
        trial.data = path("data");
        trial.loopback = told["loopback"] == true;
        trial.starter = path("startMarker").map(|marker| {
            Arc::new(move || {
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&marker)
                    .unwrap();
                file.write_all(b"start\n").is_ok()
            }) as _
        });
        trial
    }
}

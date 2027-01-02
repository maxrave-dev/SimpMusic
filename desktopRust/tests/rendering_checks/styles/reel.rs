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

//! Stands in for the server's mpv: it draws into the file for as long as somebody watches, and says so line by line.

use super::super::shell_fixture::Fixture;
use serde_json::{Value, json};
use simpmusic_desktop::ui::video::ring::Writer;
use std::{
    collections::HashMap,
    env,
    io::Write as _,
    net::TcpStream,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

const STEP: usize = 1024 * 1024;

pub struct Reel {
    /// The size each watcher has asked for last.
    watches: Mutex<HashMap<String, (u32, u32)>>,
    /// The width of the video over its height.
    shape: Mutex<f32>,
    pub written: AtomicUsize,
    /// Between two videos: the file is there, but nothing in it is of the next one yet.
    pub between: AtomicBool,
    pub opened: AtomicUsize,
    /// What the last request asked to have cropped.
    pub cropped: Mutex<Option<bool>>,
}

impl Reel {
    pub fn on(fixture: &Fixture) -> Arc<Self> {
        let reel = Arc::new(Self {
            watches: Mutex::default(),
            shape: Mutex::new(16. / 9.),
            written: AtomicUsize::new(0),
            between: AtomicBool::new(false),
            opened: AtomicUsize::new(0),
            cropped: Mutex::default(),
        });
        let served = reel.clone();
        *fixture.stream.lock().unwrap() = Some(Arc::new(move |path, body, socket| {
            served.answer(path, body, socket)
        }));
        reel
    }

    pub fn shape(&self, shape: f32) {
        *self.shape.lock().unwrap() = shape;
    }

    pub fn watchers(&self) -> Vec<(u32, u32)> {
        self.watches.lock().unwrap().values().copied().collect()
    }

    fn answer(&self, path: &str, body: &Value, socket: &mut TcpStream) -> bool {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let watch = body["watch"].as_str().unwrap_or_default();
        match route {
            "/video/frames" => {
                self.play(query, socket);
                return true;
            }
            "/video/size" => {
                let side = |name: &str| body[name].as_u64().unwrap() as u32;
                let mut watches = self.watches.lock().unwrap();
                if let Some(size) = watches.get_mut(watch) {
                    *size = (side("width"), side("height"));
                }
            }
            "/video/close" => {
                self.watches.lock().unwrap().remove(watch);
            }
            _ => {}
        }
        false
    }

    fn play(&self, query: &str, socket: &mut TcpStream) {
        let query: HashMap<_, _> = query.split('&').filter_map(|p| p.split_once('=')).collect();
        let (watch, crop) = (query["watch"].to_owned(), query["crop"] == "true");
        let side = |name: &str| query[name].parse::<u32>().unwrap();
        let first = (side("width"), side("height"));
        self.watches.lock().unwrap().insert(watch.clone(), first);
        self.opened.fetch_add(1, Ordering::AcqRel);
        *self.cropped.lock().unwrap() = Some(crop);
        let head =
            "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\n\r\n";
        if socket.write_all(head.as_bytes()).is_err() {
            return;
        }
        let mut writer: Option<Writer> = None;
        let mut picture = ((0, 0), 0., Vec::new());
        for number in 0.. {
            let size = self.watches.lock().unwrap().get(&watch).copied();
            let Some(size) = size else { return };
            if let Some(writer) = &writer
                && self.between.load(Ordering::Acquire)
            {
                let line = json!({ "path": writer.path(), "frame": 0, "aspect": null });
                let _ = socket.write_all(format!("{line}\n").as_bytes());
                while self.between.load(Ordering::Acquire) {
                    thread::sleep(Duration::from_millis(6));
                }
            }
            let shape = *self.shape.lock().unwrap();
            if (picture.0, picture.1) != (size, shape) {
                picture = (size, shape, drawn(size, (!crop).then_some(shape)));
            }
            let mut frame = picture.2.clone();
            mark(&mut frame, size, number);
            let room = frame.len().div_ceil(STEP) * STEP;
            if writer.as_ref().is_none_or(|writer| writer.room() < room) {
                static FILES: AtomicUsize = AtomicUsize::new(0);
                let file = FILES.fetch_add(1, Ordering::Relaxed);
                let name = format!("frames-check-{}-{file}", std::process::id());
                writer = Writer::create(&env::temp_dir().join(name), room).ok();
            }
            let writer = writer.as_mut().unwrap();
            let latest = writer.write(size.0, &frame);
            self.written.fetch_add(1, Ordering::AcqRel);
            let line = json!({ "path": writer.path(), "frame": latest, "aspect": shape });
            if socket.write_all(format!("{line}\n").as_bytes()).is_err() {
                self.watches.lock().unwrap().remove(&watch);
                return;
            }
            thread::sleep(Duration::from_millis(6));
        }
    }
}

/// Four colours with a white disc in the middle, which stays round only while the video keeps its shape. In bars of
/// black when it is to be seen whole, blue first in every pixel.
fn drawn((width, height): (u32, u32), whole: Option<f32>) -> Vec<u8> {
    let (w, h) = (width as f32, height as f32);
    let (across, high) = whole.map_or((w, h), |shape| {
        let across = w.min(h * shape);
        (across, across / shape)
    });
    let radius = across.min(high) * 0.2;
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let (x, y) = (x as f32 + 0.5 - w / 2., y as f32 + 0.5 - h / 2.);
            let color = if x.abs() > across / 2. + 0.5 || y.abs() > high / 2. + 0.5 {
                [0, 0, 0]
            } else if x.hypot(y) < radius {
                [250, 250, 250]
            } else {
                match (x < 0., y < 0.) {
                    (true, true) => [200, 90, 60],
                    (false, true) => [70, 160, 220],
                    (true, false) => [90, 190, 110],
                    (false, false) => [150, 70, 190],
                }
            };
            pixels.extend(color);
            pixels.push(0);
        }
    }
    pixels
}

/// A light that runs along the middle line, so that no two frames are the same.
fn mark(frame: &mut [u8], (width, height): (u32, u32), number: usize) {
    let (width, height) = (width as usize, height as usize);
    let at = number * 5 % width.saturating_sub(12).max(1);
    for y in height / 2..(height / 2 + 4).min(height) {
        for x in at..(at + 10).min(width) {
            let pixel = (y * width + x) * 4;
            frame[pixel..pixel + 3].copy_from_slice(&[40, 220, 250]);
        }
    }
}

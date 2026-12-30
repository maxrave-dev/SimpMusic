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

use super::shell_fixture::{Fixture, mock, preferences};
use anyhow::Context as _;
use gpui_kit::{test::TestWindowExt, *};
use serde_json::Value;
use simpmusic_desktop::{
    api::{Client, Inbox, Message},
    icons,
    models::player::Event,
    theme,
    ui::shell::Shell,
};
use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool},
    thread,
    time::{Duration, Instant},
};

pub struct Screen {
    pub app: HeadlessAppContext,
    pub view: AnyWindowHandle,
    pub inbox: Inbox<Message>,
    pub target: PathBuf,
}

impl Screen {
    /// The app's window on a mock server of its own. `answer` goes before the routes the mock already knows,
    /// so a slice adds its own and can change the shared ones; pictures go to `ui/<slice>/`.
    pub fn serving(
        slice: &str,
        (width, height): (u32, u32),
        answer: impl Fn(&str, &Value) -> Option<(&'static str, Value)> + Send + Sync + 'static,
    ) -> anyhow::Result<(Self, Arc<Fixture>, u16)> {
        let inbox = Inbox::default();
        let (fixture, port) = mock(inbox.clone(), answer)?;
        let mut screen = Self::new(width as f32, height as f32, inbox)?;
        screen.target = screen.target.join(slice);
        std::fs::create_dir_all(&screen.target)?;
        screen.connect(port);
        screen.event(preferences("en", false));
        Ok((screen, fixture, port))
    }
    pub fn connect(&self, port: u16) {
        self.inbox.send(Message::Ready(Client::connect(
            port,
            "fixture".into(),
            Arc::new(AtomicBool::new(false)),
            self.inbox.clone(),
        )));
    }
    pub fn new(width: f32, height: f32, inbox: Inbox<Message>) -> anyhow::Result<Self> {
        let text_system = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_platform(
            text_system.clone(),
            Arc::new(icons::Assets),
            platform::current_headless_renderer,
        );
        app.update(|cx| theme::install(cx, text_system));
        let view = {
            let inbox = inbox.clone();
            app.open_window(size(px(width), px(height)), move |w, cx| {
                cx.new(|cx| Shell::new(inbox, w, cx))
            })?
            .into()
        };
        app.simulate_window_scale_factor_change(view, 1.);
        let target = PathBuf::from(std::env::var("CARGO_TARGET_DIR")?).join("ui");
        std::fs::create_dir_all(&target)?;
        Ok(Self {
            app,
            view,
            inbox,
            target,
        })
    }

    pub fn event(&self, event: Event) {
        self.inbox.send(Message::Event(event));
    }

    pub fn draw(&mut self) -> anyhow::Result<()> {
        self.app.advance_clock(Duration::from_millis(16));
        self.app.run_until_parked();
        self.app
            .update_window(self.view, |_, w, cx| w.render_frame(cx))?;
        Ok(())
    }

    pub fn update<T>(&mut self, f: impl FnOnce(&mut Window, &mut App) -> T) -> anyhow::Result<T> {
        self.app.update_window(self.view, |_, w, cx| f(w, cx))
    }

    pub fn wait(
        &mut self,
        description: &str,
        mut ready: impl FnMut(&mut Self) -> anyhow::Result<bool>,
    ) -> anyhow::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            self.draw()?;
            if ready(self)? {
                return Ok(());
            }
            if Instant::now() >= deadline {
                self.capture("render-failure", (1500, 860)).ok();
                anyhow::bail!("Timed out waiting for {description}");
            }
            thread::sleep(Duration::from_millis(8));
        }
    }

    pub fn bounds(&mut self, id: impl Into<ElementId>) -> anyhow::Result<Option<Bounds<Pixels>>> {
        self.update(|w, _| w.try_find(id).map(|e| e.bounds()))
    }

    pub fn shown(&mut self, id: impl Into<ElementId>) -> anyhow::Result<()> {
        let id = id.into();
        self.wait(&format!("{id:?}"), |screen| {
            screen.update(|w, _| {
                w.try_find(id.clone())
                    .is_some_and(|element| element.visible())
            })
        })
    }

    pub fn renders(&mut self) -> anyhow::Result<[usize; 3]> {
        self.app.update_window(self.view, |root, _, cx| {
            let shell = root.downcast::<Shell>().unwrap();
            let shell = shell.read(cx);
            [
                shell.home.read(cx).render_count,
                shell.sidebar.read(cx).render_count,
                shell.player.read(cx).render_count,
            ]
        })
    }
    pub fn paced_draw(&mut self) -> anyhow::Result<usize> {
        self.app.run_until_parked();
        self.update(|w, cx| {
            let callbacks = w.simulate_next_frame(cx);
            w.draw(cx).clear(cx);
            callbacks
        })
    }
    pub fn centered_capsule(&mut self, width: f32) -> anyhow::Result<()> {
        self.wait("centered player with progress below the cover", |s| {
            Ok(s.bounds("player-capsule")?
                .zip(s.bounds("player-seek")?)
                .is_some_and(|(pill, seek)| {
                    (pill.center().x - px(width / 2.)).abs() < px(0.5)
                        && (seek.bottom() - pill.bottom()).abs() < px(0.5)
                }))
        })
    }
    pub fn click(&mut self, id: impl Into<ElementId>) -> anyhow::Result<()> {
        let id = id.into();
        self.shown(id.clone())?;
        self.update(|w, cx| w.click(id, cx))
    }

    /// The pixels of one element as they are on screen now.
    pub fn pixels(&mut self, id: impl Into<ElementId>) -> anyhow::Result<Vec<u8>> {
        let id = id.into();
        let at = self.bounds(id.clone())?;
        let at = at.with_context(|| format!("{id:?} is not there"))?;
        let mut image = self.app.capture_screenshot(self.view)?;
        let whole = |length: Pixels| f32::from(length).round() as u32;
        let (x, y) = (whole(at.left()), whole(at.top()));
        let (w, h) = (whole(at.size.width), whole(at.size.height));
        Ok(image::imageops::crop(&mut image, x, y, w, h)
            .to_image()
            .into_raw())
    }
    pub fn capture(&mut self, name: &str, expected: (u32, u32)) -> anyhow::Result<()> {
        self.draw()?;
        let image = self.app.capture_screenshot(self.view)?;
        anyhow::ensure!(
            image.dimensions() == expected,
            "{name}: unexpected image dimensions {:?}",
            image.dimensions()
        );
        image.save(self.target.join(format!("{name}.png")))?;
        Ok(())
    }
}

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

pub mod agent;
pub mod analytics;
pub mod app_log;
pub mod apple;
pub mod bars;
pub mod collections;
pub mod components;
pub mod composed;
pub mod controls;
pub mod desktop;
pub mod early;
#[cfg(feature = "hot")]
pub mod hot_reload;
pub mod kept;
pub mod layers;
pub mod library;
pub mod library_page;
pub mod lyrics;
pub mod menus;
mod navigation;
pub mod notifications;
pub mod oauth;
pub mod overlays;
pub mod player;
pub mod radio_builder;
pub mod raised;
pub mod room;
pub mod screen;
pub mod search;
pub mod settings;
mod settings_fixture;
pub mod shell;
pub mod shell_fixture;
pub mod sign_in;
pub mod speed_dial;
pub mod styles;
pub mod transitions;
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt as _, *};
use simpmusic_desktop::{
    api::{Client, Inbox, Message},
    components::text::Text,
    effects,
    i18n::{self, keys},
    icons::Assets,
    theme::{
        self, Appearance, Mode, Theme,
        color::lerp,
        scoped,
        typography::{self, Role},
    },
    ui::shell::Shell,
};
use std::{
    cell::{Cell, RefCell},
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, TcpListener},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

fn context() -> HeadlessAppContext {
    let text_system = gpui_platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_platform(
        text_system.clone(),
        Arc::new(Assets),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| theme::install(cx, text_system));
    app
}

pub fn foundation() -> Result<()> {
    let mut app = context();
    let seen = Rc::new(Cell::new(0));
    let marks = seen.clone();
    let handle = app
        .open_window(size(px(800.), px(720.)), move |_, cx| {
            cx.new(|_| Measures { seen: marks })
        })?
        .into();
    app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
    app.run_until_parked();
    ensure!(
        seen.get() & 0b11110 == 0b11110,
        "deferred theme was not preserved through list layout and paint"
    );
    let screenshot = app.capture_screenshot(handle)?;
    ensure!(
        screenshot.get_pixel(0, 0).0[0] < 64,
        "forced dark page was not dark"
    );
    println!("Measured 15 typography roles and checked deferred list theme scopes");
    Ok(())
}

/// run.sh --hot's frame round the window: every colour while it builds, one that has gone after a while, and red. And
/// the buttons beside it, what went wrong and the log.
#[cfg(feature = "hot")]
pub fn dev_tools() -> Result<()> {
    use simpmusic_desktop::components::dev_tools::{
        BigButton, Crash, DevBar, DevButton, DevLog, DevNotes, DevTip, Look, Picture, ReloadEdge,
        ReloadError, ReloadState, Says, Trouble,
    };
    fn trouble() -> Trouble {
        Trouble {
            title: "Reload failed",
            message: "It does not build".into(),
            details: "error[E0308]: mismatched types\n  --> src/version.rs:94:22".into(),
        }
    }
    fn bar(state: ReloadState, errors: bool, reloads: u32) -> DevBar {
        bar_with(state, errors, reloads, Look::Plain)
    }
    fn bar_with(state: ReloadState, errors: bool, reloads: u32, restart: Look) -> DevBar {
        let buttons = [
            Picture::Sync,
            Picture::Delete,
            Picture::Log,
            Picture::Restart,
            Picture::Close,
        ];
        let labels = ["sync", "delete", "log", "restart", "close"];
        DevBar {
            state,
            buttons: (buttons.into_iter().zip(labels))
                .map(|(picture, label)| DevButton {
                    picture,
                    label,
                    act: Rc::new(|_, _| ()),
                    look: if label == "restart" {
                        restart
                    } else {
                        Look::Plain
                    },
                })
                .collect(),
            errors: errors.then(|| Rc::new(|_: &mut Window, _: &mut App| ()) as _),
            reloads,
            hovered: Rc::new(|_, _| ()),
        }
    }
    struct Stage(fn() -> AnyElement);
    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .relative()
                .bg(rgb(0x101010))
                .child((self.0)())
        }
    }
    let target = std::path::PathBuf::from(std::env::var("CARGO_TARGET_DIR")?).join("ui");
    let look = |name: &str, stage: fn() -> AnyElement| -> Result<_> {
        let mut app = context();
        let handle = app
            .open_window(size(px(600.), px(400.)), move |_, cx| {
                cx.new(|_| Stage(stage))
            })?
            .into();
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        app.run_until_parked();
        let picture = app.capture_screenshot(handle)?;
        picture.save(target.join(format!("dev-{name}.png")))?;
        Ok(picture)
    };
    let sides = |picture: &image::RgbaImage| {
        let (w, h) = picture.dimensions();
        [(w / 2, 2), (w - 3, h / 2), (w / 2, h - 3), (2, h / 2)].map(|(x, y)| {
            let [r, g, b, _] = picture.get_pixel(x, y).0;
            [r, g, b]
        })
    };
    let turning = sides(&look("building", || {
        ReloadEdge(ReloadState::Building(Duration::from_millis(900))).into_any_element()
    })?);
    for (side, color) in turning.iter().enumerate() {
        let (low, high) = (color.iter().min(), color.iter().max());
        ensure!(
            low < Some(&80) && high > Some(&200),
            "side {side} is {color:?} while it builds, no colour of the rainbow"
        );
        ensure!(
            turning.iter().filter(|other| *other == color).count() == 1,
            "two sides have one colour while it builds: {turning:?}"
        );
    }
    let done = |run: u64| -> Result<_> {
        let stage: fn() -> AnyElement = match run {
            0 => || ReloadEdge(ReloadState::Done(Duration::from_millis(800))).into_any_element(),
            _ => || ReloadEdge(ReloadState::Done(Duration::from_secs(4))).into_any_element(),
        };
        Ok(sides(&look(if run == 0 { "done" } else { "gone" }, stage)?))
    };
    ensure!(
        done(0)?.iter().all(|[r, g, b]| g > r && g > b && *g > 180),
        "it is not green once it is in"
    );
    ensure!(
        done(1)?.iter().all(|color| *color == [16; 3]),
        "the green stays"
    );
    let failed = look("failed", || {
        div()
            .size_full()
            .child(ReloadError {
                trouble: trouble(),
                file: Some("/src/version.rs:94:22".into()),
                run: Duration::from_secs(12),
                scroll: ScrollHandle::new(),
                dismiss: Rc::new(|_, _| ()),
            })
            .child(ReloadEdge(ReloadState::Failed(Duration::from_secs(12))))
            .into_any_element()
    })?;
    ensure!(
        sides(&failed)
            .iter()
            .all(|[r, g, b]| r > g && r > b && *r > 200),
        "it is not red when it failed"
    );
    look("bars", || {
        let second = Duration::from_secs(1);
        div()
            .flex()
            .gap(px(24.))
            .p(px(24.))
            .children(
                [
                    bar(ReloadState::Idle, false, 0),
                    bar(ReloadState::Building(second), false, 3),
                    bar(ReloadState::Done(second / 2), false, 4),
                    bar(ReloadState::Failed(second), true, 12),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, bar)| div().id(index).child(bar)),
            )
            .child(div().child(DevTip("Reload UI")))
            .into_any_element()
    })?;
    // The big button over the bar, as its window stands there, and what is left of it once it was put away.
    let server = look("server", || {
        let says = [
            Some(Says::Changed(3)),
            Some(Says::Building),
            Some(Says::Failed("Server did not build".into())),
            None,
        ];
        let places = says.into_iter().enumerate().map(|(index, says)| {
            let (look, failed) = match &says {
                None => (Look::Lit, false),
                Some(says) => (Look::Under, matches!(says, Says::Failed(_))),
            };
            let big = says.map(|says| BigButton {
                says,
                act: Rc::new(|_, _| ()),
                put_away: Rc::new(|_, _| ()),
            });
            div()
                .id(index)
                .w(px(260.))
                .h(px(180.))
                .relative()
                .child(bar_with(ReloadState::Idle, failed, 2, look))
                .children(big.map(|big| {
                    div()
                        .absolute()
                        .left(px(-BigButton::OVER))
                        .top(px(DevBar::top(3)))
                        .child(big)
                }))
        });
        div()
            .p(px(20.))
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(places)
            .into_any_element()
    })?;
    let at = |x: f32, y: f32| {
        let [r, g, b, _] = server.get_pixel((x * 2.) as u32, (y * 2.) as u32).0;
        [r, g, b]
    };
    // On its edge, beside the restart arrow, and where it is put away.
    ensure!(
        at(24., 130.) == [0xfc, 0x80, 0x1d],
        "the big button is {:?}, not orange",
        at(24., 130.)
    );
    ensure!(
        at(288. + 8., 208. + 92.) == [0xfc, 0x80, 0x1d],
        "put away, the button is {:?}, not orange",
        at(288. + 8., 208. + 92.)
    );
    look("log", || {
        DevLog {
            text: (1..60)
                .map(|line| format!("   Compiling line {line} of what the terminal was told\n"))
                .collect::<String>()
                .into(),
            scroll: ScrollHandle::new(),
        }
        .into_any_element()
    })?;
    look("notes", || {
        DevNotes {
            notes: vec![(trouble(), Some(ScrollHandle::new())), (trouble(), None)],
            expand: Rc::new(|_, _| ()),
        }
        .into_any_element()
    })?;
    look("crash", || {
        Crash {
            trouble: Trouble {
                title: "UI exception",
                message: "index out of bounds: the len is 3 but the index is 7".into(),
                ..trouble()
            },
            scroll: ScrollHandle::new(),
            restart: Rc::new(|_, _| ()),
            shut_down: Rc::new(|_, _| ()),
            close: Rc::new(|_, _| ()),
        }
        .into_any_element()
    })?;
    println!("Checked the frame and the tools of hot reload");
    Ok(())
}

/// The bars beside the song playing: as high as its bass, middle and treble are just then, and dots at rest.
pub fn sound_bars() -> Result<()> {
    use simpmusic_desktop::components::progress::{Sound, SoundBars};
    struct Mark(Sound);
    impl Render for Mark {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bars = SoundBars::new("bars", self.0.clone(), white());
            div().size_full().bg(black()).child(bars)
        }
    }
    // Half a second of bass, then half a second of treble.
    let song = [[100, 50, 0, 0, 0].repeat(20), [0, 0, 0, 50, 100].repeat(20)].concat();
    let drawn = |playing: bool, position_ms: i64, levels: &[u8]| -> Result<[u32; 5]> {
        let mut app = context();
        let sound = Sound {
            playing,
            position_ms,
            levels: Some(levels.into()),
        };
        let handle = app
            .open_window(size(px(200.), px(180.)), move |_, cx| {
                cx.new(|_| Mark(sound))
            })?
            .into();
        app.simulate_window_scale_factor_change(handle, 1.);
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        app.run_until_parked();
        let picture = app.capture_screenshot(handle)?;
        let lit = |x: u32, y: u32| picture.get_pixel(x, y).0[0] > 128;
        Ok([12, 56, 100, 144, 188].map(|x| (0..180).filter(|&y| lit(x, y)).count() as u32))
    };
    let heights = |playing: bool, position_ms: i64| drawn(playing, position_ms, &song);
    let close = |found: [u32; 5], wanted: [u32; 5]| {
        ensure!(
            found.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) <= 2),
            "the bars are {found:?} high, not {wanted:?}"
        );
        Ok(())
    };
    close(heights(true, 200)?, [180, 102, 24, 24, 24])?;
    // The bass has died away by then.
    close(heights(true, 900)?, [24, 24, 24, 102, 180])?;
    close(heights(false, 200)?, [24; 5])?;
    // Nothing is made up of a song that is not measured yet, or not that far.
    close(drawn(true, 200, &[])?, [24; 5])?;
    close(heights(true, 1_400)?, [24; 5])?;
    println!("The bars follow the song and rest as dots");
    Ok(())
}

/// The angled tint against angledGradientBackground's own geometry, on a wide and on a tall panel.
pub fn angled_tint() -> Result<()> {
    let (from, to): (Hsla, Hsla) = (rgb(0xc8285a).into(), rgb(0x10181c).into());
    for (width, height) in [(300_f32, 100_f32), (100., 300.)] {
        let mut app = context();
        let handle = app
            .open_window(size(px(width), px(height)), move |_, cx| {
                cx.new(|_| Tint(from, to))
            })?
            .into();
        app.simulate_window_scale_factor_change(handle, 1.);
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        let image = app.capture_screenshot(handle)?;
        let (sin, cos) = 25_f32.to_radians().sin_cos();
        let length = (width / cos).min(height / sin);
        for (x, y) in [(0.1, 0.1), (0.9, 0.1), (0.5, 0.5), (0.1, 0.9), (0.7, 0.8)] {
            let (x, y) = ((x * width).floor(), (y * height).floor());
            let along = (x + 0.5 - width / 2.) * cos + (y + 0.5 - height / 2.) * sin;
            let t = (along / length + 0.5).clamp(0., 1.);
            let eased = t * t * (3. - 2. * t);
            let drawn = image.get_pixel(x as u32, y as u32).0;
            let expected = gpui_kit::Rgba::from(lerp(from, to, eased));
            for (drawn, expected) in drawn.iter().zip([expected.r, expected.g, expected.b]) {
                ensure!(
                    (f32::from(*drawn) - expected * 255.).abs() <= 3.,
                    "tint on {width}x{height} at ({x}, {y}): {drawn} should be {}",
                    expected * 255.
                );
            }
        }
    }
    println!("Angled tint keeps 25 degrees on wide and tall panels");
    Ok(())
}

struct Tint(Hsla, Hsla);

impl Render for Tint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(effects::angled_tint(self.0, self.1, 25.))
    }
}

struct Measures {
    seen: Rc<Cell<u32>>,
}

impl Render for Measures {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let light = Theme::new(
            Appearance {
                mode: Mode::Light,
                ..Appearance::default()
            },
            WindowAppearance::Light,
        );
        let dark = light.force_dark();
        let sheet = dark.sheet();
        let roles = Role::ALL.map(|role| {
            let value = "SimpMusic — Tiếng Việt";
            let kind = role.resolve(&dark, None, None);
            let shaped =
                window
                    .text_system()
                    .shape_line(value.into(), kind.size, &[kind.run(value)], None);
            let width = f32::from(shaped.width);
            assert!((65. ..=560.).contains(&width), "{role:?} width {width}");
            let expected = match role {
                Role::BodySmall => 16.5,
                Role::TitleSmall | Role::BodyMedium => 19.5,
                Role::LabelLarge => 20.,
                Role::LabelSmall => 21.,
                Role::LabelMedium => 24.,
                Role::TitleMedium | Role::BodyLarge => 27.,
                Role::DisplayLarge | Role::HeadlineMedium => 30.,
                Role::HeadlineSmall => 32.,
                Role::HeadlineLarge => 34.5,
                Role::TitleLarge => 37.5,
                Role::DisplaySmall => 44.,
                Role::DisplayMedium => 52.,
            };
            for sample in ["SimpMusic", value] {
                let height = f32::from(kind.line_height(sample, window, cx));
                assert!(
                    (height - expected).abs() <= 0.01,
                    "{role:?} height of {sample:?}: {height} vs {expected}"
                );
            }
            // Material's own four keep the line height it gives them, whatever draws the text.
            let is_fixed = matches!(
                role,
                Role::LabelLarge | Role::HeadlineSmall | Role::DisplayMedium | Role::DisplaySmall
            );
            assert_eq!(kind.font.family, typography::FAMILY, "{role:?}");
            if !is_fixed {
                let height = |text| f32::from(kind.line_height(text, window, cx));
                assert!(
                    (height("音楽") - expected).abs() > 0.5,
                    "{role:?} gave a line drawn in another font the height of Poppins"
                );
                assert!(height("SimpMusic 音楽") >= expected - 0.01);
            }
            div().child(Text::new(value).role(role).lines(1))
        });
        let marks = self.seen.clone();
        scoped(
            dark,
            div()
                .size_full()
                .bg(rgb(0x101010))
                .flex()
                .flex_col()
                .children(roles)
                .child(
                    deferred(scoped(
                        sheet,
                        div()
                            .absolute()
                            .top(px(50.))
                            .right(px(10.))
                            .w(px(120.))
                            .h(px(90.))
                            .bg(rgb(0xfafafa))
                            .child(
                                list(
                                    ListState::new(2, ListAlignment::Top, px(0.)),
                                    move |i, _, cx| {
                                        let scoped = Theme::current(cx);
                                        assert!(
                                            !scoped.dark
                                                && !scoped.force_dark_text
                                                && scoped.sheet_over_dark
                                        );
                                        marks.set(marks.get() | (1 << (i + 1)));
                                        let marks = marks.clone();
                                        div()
                                            .h(px(32.))
                                            .relative()
                                            .child(Text::new("Sheet list row"))
                                            .child(
                                                canvas(
                                                    |_, _, _| {},
                                                    move |_, (), _, cx| {
                                                        assert!(Theme::current(cx).sheet_over_dark);
                                                        marks.set(marks.get() | (1 << (i + 3)));
                                                    },
                                                )
                                                .absolute()
                                                .size_full(),
                                            )
                                            .into_any_element()
                                    },
                                )
                                .size_full(),
                            ),
                    ))
                    .with_priority(1),
                ),
        )
    }
}

pub fn home_handshake() -> Result<()> {
    for ready_first in [true, false] {
        let mut app = context();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let alive = Arc::new(AtomicBool::new(true));
        let server_alive = alive.clone();
        let (sender, requests) = mpsc::channel();
        let worker = thread::spawn(move || {
            for (mut socket, _) in std::iter::from_fn(|| listener.accept().ok()) {
                if !server_alive.load(Ordering::Acquire) {
                    break;
                }
                let sender = sender.clone();
                thread::spawn(move || {
                    let mut start = String::new();
                    let _ = BufReader::new(&socket).read_line(&mut start);
                    let path = start.split_whitespace().nth(1).unwrap_or("");
                    if path.starts_with("/home?") {
                        let _ = sender.send(path.to_owned());
                    }
                    let (status, body) = if path == "/events" {
                        ("404 Not Found", "{}")
                    } else if path == "/library" {
                        ("200 OK", "{}")
                    } else {
                        ("200 OK", "{\"shelves\":[]}")
                    };
                    let _ = write!(
                        socket,
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                });
            }
        });
        let inbox = Inbox::default();
        let client = Client::connect(port, "fixture".into(), alive.clone(), inbox.clone());
        let root = Rc::new(RefCell::new(None));
        let slot = root.clone();
        app.open_window(size(px(800.), px(540.)), move |w, cx| {
            let shell = cx.new(|cx| Shell::new(inbox, w, cx));
            *slot.borrow_mut() = Some(shell.clone());
            shell
        })?;
        let root = root.borrow().clone().unwrap();
        let pref = || Message::Event(shell_fixture::preferences("vi", false));
        app.update(|cx| {
            root.update(cx, |shell, cx| {
                shell.home.update(cx, |home, cx| home.select(None, cx));
            })
        });
        let send = |app: &mut HeadlessAppContext, msg| {
            app.update(|cx| root.update(cx, |s, cx| s.receive(msg, cx)))
        };
        send(
            &mut app,
            if ready_first {
                Message::Ready(client.clone())
            } else {
                pref()
            },
        );
        ensure!(
            requests.recv_timeout(Duration::from_millis(120)).is_err(),
            "Home fetched after only one startup signal"
        );
        send(
            &mut app,
            if ready_first {
                pref()
            } else {
                Message::Ready(client)
            },
        );
        let path = requests.recv_timeout(Duration::from_secs(2))?;
        let decoded = decode_query(&path);
        for (name, key) in [
            ("viewCount", keys::view_count),
            ("song", keys::song),
            ("newRelease", keys::new_release),
            ("musicVideo", keys::music_video),
        ] {
            assert!(
                decoded
                    .split('&')
                    .any(|part| part.split_once('=') == Some((name, i18n::lookup("vi", key)))),
                "{name} missing from localized Home query: {decoded}"
            );
        }
        send(&mut app, pref());
        ensure!(
            requests.recv_timeout(Duration::from_millis(120)).is_err(),
            "identical preferences triggered another Home request"
        );
        send(
            &mut app,
            Message::Event(shell_fixture::preferences("en", false)),
        );
        let path = requests.recv_timeout(Duration::from_secs(2))?;
        ensure!(
            decode_query(&path)
                .split('&')
                .any(|p| p.split_once('=') == Some(("song", i18n::lookup("en", keys::song)))),
            "language change did not refresh Home in English"
        );
        alive.store(false, Ordering::Release);
        let _ = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port));
        worker.join().unwrap();
    }
    println!("Home requested exactly once with Vietnamese labels in each startup order");
    Ok(())
}

fn decode_query(path: &str) -> String {
    let mut bytes = path.split_once('?').unwrap().1.bytes();
    let mut decoded = Vec::new();
    while let Some(b) = bytes.next() {
        decoded.push(match b {
            b'%' => [bytes.next().unwrap(), bytes.next().unwrap()]
                .into_iter()
                .fold(0, |v, n| {
                    (v << 4) | char::from(n).to_digit(16).unwrap() as u8
                }),
            b'+' => b' ',
            _ => b,
        });
    }
    String::from_utf8(decoded).unwrap()
}

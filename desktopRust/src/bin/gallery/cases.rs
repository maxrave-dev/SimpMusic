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

use anyhow::{Context as _, Result, ensure};
use gpui_kit::{test::TestWindowExt as _, *};
use serde::{Deserialize, Serialize};
use simpmusic_desktop::{
    components::{
        Anchor,
        badge::Badge,
        button::{Button, ButtonKind},
        checkbox::Checkbox,
        chip::{Chip, ExpandableChip},
        dialog::{AlertDialog, DialogAction},
        divider::Divider,
        icon_button::{IconButton, IconButtonKind},
        menu::{Menu, MenuItem},
        progress::Progress,
        radio::Radio,
        slider::Slider,
        surface::{Card, Surface},
        switch::Switch,
        text::Text,
        text_field::{OutlinedTextField, SearchField},
        top_bar::TopBar,
    },
    icons::{Assets, Icon},
    theme::{self, Appearance, Mode, Theme, typography::Role},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    path::Path,
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const VERSION: u32 = 1;
const DENSITY: u32 = 2;
const CASES: &[(&str, [u32; 2])] = &[
    ("type", [520, 640]),
    ("button", [720, 80]),
    ("button-off", [720, 80]),
    ("button-hover", [720, 80]),
    ("icon-button", [480, 80]),
    ("chip", [640, 80]),
    ("chip-expandable", [900, 140]),
    ("switch", [480, 80]),
    ("checkbox", [480, 80]),
    ("radio", [480, 80]),
    ("slider", [360, 80]),
    ("progress", [480, 120]),
    ("card", [640, 140]),
    ("badge", [240, 60]),
    // The two 200dp rules and their 24dp gap do not fit the brief's 240dp canvas.
    ("divider", [460, 40]),
    ("search-field", [640, 100]),
    ("outlined-field", [640, 120]),
    ("menu", [400, 240]),
    ("dialog", [640, 320]),
    ("top-bar", [640, 100]),
    ("card-song", [640, 300]),
    ("card-playlist", [640, 300]),
    ("card-video", [760, 300]),
    ("card-artist", [640, 300]),
    ("mood", [640, 100]),
    ("section-header", [860, 80]),
    ("row-playlist", [640, 100]),
    ("row-artist", [640, 100]),
    ("settings", [640, 360]),
];
type Frames = BTreeMap<String, [f32; 4]>;
#[derive(Deserialize, Serialize)]
struct Manifest {
    version: u32,
    density: u32,
    cases: BTreeMap<String, Measurement>,
}
#[derive(Deserialize, Serialize)]
struct Measurement {
    size: [u32; 2],
    frames: Frames,
    samples: BTreeMap<String, Sample>,
}
#[derive(Deserialize, Serialize)]
struct Sample {
    at: [f32; 2],
    rgb: String,
}

struct ReferenceCase {
    name: &'static str,
    frames: Rc<RefCell<Frames>>,
    anchor: Anchor,
}
impl Render for ReferenceCase {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let mut content = div().flex().items_start().gap(px(24.));
        if self.name == "type" {
            content = content.flex_col().gap_0();
        }
        for (name, component) in items(self.name, &theme) {
            let frames = self.frames.clone();
            content = content.child(
                div()
                    .relative()
                    .flex()
                    .items_start()
                    .child(component)
                    .child(
                        canvas(
                            move |b, _, _| {
                                frames.borrow_mut().insert(
                                    name.to_owned(),
                                    [b.left(), b.top(), b.size.width, b.size.height].map(f32::from),
                                );
                            },
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    ),
            );
        }
        let canvas = div()
            .size_full()
            .bg(theme.scheme.background)
            .p(px(16.))
            .child(content);
        match self.name {
            "menu" => canvas
                .child(
                    div()
                        .relative()
                        .w(px(200.))
                        .h(px(40.))
                        .child(self.anchor.measure()),
                )
                .child(
                    Menu::new("reference-menu", self.anchor.clone())
                        .open(true)
                        .width(200.)
                        .item(MenuItem::new("Recents", |_, _| {}))
                        .item(MenuItem::new("Alphabetical", |_, _| {})),
                ),
            "dialog" => canvas.child(
                AlertDialog::new("reference-dialog", "Delete lyrics?")
                    .open(true)
                    .scrim(0.)
                    .text("This removes the saved copy.")
                    .action(DialogAction::new("Cancel", |_, _| {}))
                    .action(DialogAction::new("Delete", |_, _| {})),
            ),
            _ => canvas,
        }
    }
}

fn items(name: &str, theme: &Theme) -> Vec<(&'static str, AnyElement)> {
    let composed = super::composed::reference_items(name);
    if !composed.is_empty() {
        return composed;
    }
    macro_rules! row { ($($id:literal => $child:expr),+ $(,)?) => { vec![$(($id, $child.into_any_element())),+] }; }
    match name {
        "search-field" => row!(
            "empty" => SearchField::new("search-field-empty", "", "Search").width(280.),
            "typed" => SearchField::new("search-field-typed", "Nang am xa dan", "Search").width(280.),
        ),
        "outlined-field" => row!(
            "empty" => OutlinedTextField::new("outline-empty", "", "Playlist name").width(280.),
            "filled" => OutlinedTextField::new("outline-filled", "Road trip", "Playlist name").width(280.),
        ),
        "top-bar" => row!(
            "bar" => div().w(px(600.)).child(TopBar::new("reference-bar", "Settings")
                .navigation(IconButton::new("nav", Icon::ArrowBackIosNew, "Back"))
                .action(IconButton::new("search", Icon::Search, "Search"))),
        ),
        "menu" | "dialog" => Vec::new(),
        "type" => {
            let names = [
                "titleSmall",
                "titleMedium",
                "titleLarge",
                "bodySmall",
                "bodyMedium",
                "bodyLarge",
                "displayLarge",
                "headlineMedium",
                "headlineLarge",
                "labelMedium",
                "labelSmall",
                "labelLarge",
                "headlineSmall",
                "displayMedium",
                "displaySmall",
            ];
            names
                .into_iter()
                .zip(Role::ALL)
                .map(|(id, role)| {
                    (
                        id,
                        Text::new("SimpMusic Tieng Viet 2026")
                            .role(role)
                            .lines(1)
                            .into_any_element(),
                    )
                })
                .collect()
        }
        "button" | "button-off" | "button-hover" => [
            ("filled", ButtonKind::Filled),
            ("tonal", ButtonKind::Tonal),
            ("outlined", ButtonKind::Outlined),
            ("text", ButtonKind::Text),
        ]
        .into_iter()
        .map(|(id, kind)| {
            (
                id,
                Button::new(id, "Save")
                    .kind(kind)
                    .disabled(name == "button-off")
                    .on_click(|_, _, _| {})
                    .into_any_element(),
            )
        })
        .collect(),
        "icon-button" => row![
            "standard" => IconButton::new("standard", Icon::Search, "Search"),
            "tonal" => IconButton::new("tonal", Icon::Search, "Search").kind(IconButtonKind::Tonal),
            "small" => IconButton::new("small", Icon::Search, "Search").size(36.).dense(),
            "off" => IconButton::new("off", Icon::Search, "Search").disabled(true),
        ],
        "chip" => row![
            "plain" => Chip::new("plain", "Songs"), "selected" => Chip::new("selected", "Playlists").selected(true),
            "compact" => Chip::new("compact", "Artists").compact(), "compactSelected" => Chip::new("compactSelected", "Albums").compact().selected(true),
        ],
        "chip-expandable" => {
            let group = |id| ExpandableChip::new(id, "Mood", ["Relax", "Sleep", "Energize"]);
            row!["closed" => group("closed"), "open" => group("open").expanded(true), "folded" => group("folded").selected(Some(1))]
        }
        "switch" => {
            row!["off" => Switch::new("off", "Off"), "on" => Switch::new("on", "On").checked(true),
            "offDisabled" => Switch::new("offDisabled", "Off disabled").disabled(true), "onDisabled" => Switch::new("onDisabled", "On disabled").checked(true).disabled(true)]
        }
        "checkbox" => {
            row!["off" => Checkbox::new("off", "Off"), "on" => Checkbox::new("on", "On").checked(true), "onDisabled" => Checkbox::new("onDisabled", "On disabled").disabled(true).checked(true)]
        }
        "radio" => {
            row!["off" => Radio::new("off", "Off"), "on" => Radio::new("on", "On").checked(true), "onDisabled" => Radio::new("onDisabled", "On disabled").disabled(true).checked(true)]
        }
        "slider" => row!["default" => Slider::new("default", "Playback position", 0.5)],
        "progress" => row![
            "linear" => Progress::linear("linear", "Progress").extent(200.).progress(0.4).without_stop(),
            "circular" => Progress::circular("circular", "Progress").stroke(3.).progress(0.4),
            "linearIdle" => Progress::linear("linearIdle", "Progress").extent(120.).progress(0.).without_stop(),
        ],
        "card" => {
            row!["filled" => Card::new().size(160., 80.), "elevated" => Card::new().size(160., 80.).elevated(), "outlined-surface" => Surface::new().size(160., 80.).radius(12.).border(1., theme.scheme.outline_variant)]
        }
        "badge" => row!["explicit" => Badge::Explicit, "live" => Badge::Live, "ai" => Badge::Ai],
        "divider" => {
            row!["full" => Divider::horizontal().length(200.), "half" => Divider::horizontal().length(200.).thickness(0.5)]
        }
        _ => unreachable!("unknown shared case"),
    }
}

pub(super) fn hover(window: &mut Window, cx: &mut App, position: Point<Pixels>) {
    window.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }),
        cx,
    );
}
pub(super) fn mouse(window: &mut Window, cx: &mut App, position: Point<Pixels>, down: bool) {
    if down {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    } else {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    }
}

fn graphics() -> HeadlessAppContext {
    let text = gpui_platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_platform(
        text.clone(),
        Arc::new(Assets),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| theme::install(cx, text));
    app
}

pub(super) fn compare(reference: &Path, report: &Path) -> Result<()> {
    let expected: Manifest =
        serde_json::from_reader(std::fs::File::open(reference.join("reference.json"))?)?;
    ensure!(
        expected.version == VERSION && expected.density == DENSITY,
        "Incompatible reference version or density: expected {VERSION} at {DENSITY}×"
    );
    let pictures = report.join("actual");
    let copies = report.join("reference");
    std::fs::create_dir_all(&pictures)?;
    std::fs::create_dir_all(&copies)?;
    let mut actual = Manifest {
        version: VERSION,
        density: DENSITY,
        cases: BTreeMap::new(),
    };
    let mut reports = Vec::new();
    let mut app = graphics();
    for mode in [Mode::Dark, Mode::Light] {
        app.update(|cx| {
            Theme::apply(
                Appearance {
                    mode,
                    ..Appearance::default()
                },
                WindowAppearance::Dark,
                cx,
            )
        });
        for &(case, size_dp @ [width, height]) in CASES {
            let name = format!("{case}-{mode:?}").to_ascii_lowercase();
            let frames = Rc::new(RefCell::new(Frames::new()));
            let output = frames.clone();
            let window = app
                .open_window(size(px(width as f32), px(height as f32)), move |_, cx| {
                    cx.new(|_| ReferenceCase {
                        name: case,
                        frames: output,
                        anchor: Anchor::default(),
                    })
                })?
                .into();
            app.simulate_window_scale_factor_change(window, DENSITY as f32);
            app.update_window(window, |_, w, cx| w.render_frame(cx))?;
            if case == "button-hover" {
                let [x, y, w, h] = frames.borrow()["filled"];
                app.update_window(window, |_, window, cx| {
                    hover(window, cx, point(px(x + w / 2.), px(y + h / 2.)))
                })?;
                app.update_window(window, |_, w, cx| w.render_frame(cx))?;
            }
            if matches!(case, "menu" | "dialog") {
                app.run_until_parked();
                app.update_window(window, |_, w, cx| {
                    w.refresh();
                    w.render_frame(cx);
                })?;
            }
            app.advance_clock(Duration::from_secs(2));
            app.update_window(window, |_, w, cx| {
                w.refresh();
                w.render_frame(cx);
            })?;
            if let Some((element, name)) = match case {
                "menu" => Some(("menu-scroll", "surface")),
                "dialog" => Some(("alert-dialog-surface", "dialog")),
                _ => None,
            } {
                let bounds = app.update_window(window, |_, w, _| {
                    w.try_find(element)
                        .expect("rendered comparison layer")
                        .bounds()
                })?;
                frames.borrow_mut().insert(
                    name.into(),
                    [
                        bounds.left(),
                        bounds.top(),
                        bounds.size.width,
                        bounds.size.height,
                    ]
                    .map(f32::from),
                );
            }
            let image = app.capture_screenshot(window)?;
            ensure!(
                image.dimensions() == (width * DENSITY, height * DENSITY),
                "Wrong capture size for {name}"
            );
            image.save(pictures.join(format!("{name}.png")))?;
            app.update_window(window, |_, w, _| w.remove_window())?;
            let mut measured = Measurement {
                size: size_dp,
                frames: std::mem::take(&mut *frames.borrow_mut()),
                samples: BTreeMap::new(),
            };
            let mut problems = Vec::new();
            let mut differences = Vec::new();
            for (key, at) in sample_points(case, &measured.frames) {
                let [x, y] = at.map(|coord| (coord * DENSITY as f32).floor() as u32);
                if x >= image.width() || y >= image.height() {
                    problems.push(format!("Sample {key} is outside the canvas"));
                    continue;
                }
                let [r, g, b, _] = image.get_pixel(x, y).0;
                measured.samples.insert(
                    key,
                    Sample {
                        at,
                        rgb: format!("{r:02X}{g:02X}{b:02X}"),
                    },
                );
            }
            for (key, frame) in &measured.frames {
                if !draws_in(&image, *frame) {
                    problems.push(format!("Rust draws nothing where {key} should be"));
                }
            }
            if let Some(other) = expected.cases.get(&name) {
                if other.size != size_dp {
                    problems.push(format!("Canvas: {:?} vs {:?}", other.size, size_dp));
                }
                compare_frames(
                    case,
                    &measured.frames,
                    &other.frames,
                    &mut differences,
                    &mut problems,
                );
                for (key, sample) in &measured.samples {
                    let Some(reference) = other.samples.get(key) else {
                        problems.push(format!("Missing reference sample {key}"));
                        continue;
                    };
                    let okay = near(channels(&reference.rgb), channels(&sample.rgb))
                        && sample
                            .at
                            .into_iter()
                            .zip(reference.at)
                            .all(|(a, b)| (a - b).abs() <= 0.5);
                    differences.push((
                        format!("Sample {key}"),
                        format!("{:?} #{}", reference.at, reference.rgb),
                        format!("{:?} #{}", sample.at, sample.rgb),
                        okay,
                    ));
                }
                for key in other
                    .samples
                    .keys()
                    .filter(|key| !measured.samples.contains_key(*key))
                {
                    problems.push(format!("Unexpected reference sample {key}"));
                }
            } else {
                problems.push("Missing reference measurement".into());
            }
            let file = format!("{name}.png");
            let reference_image = reference.join(&file);
            let has_picture = reference_image.is_file();
            if has_picture {
                let picture = image::open(&reference_image)
                    .with_context(|| format!("Invalid reference for {name}"))?
                    .to_rgba8();
                if picture.dimensions() != image.dimensions() {
                    problems.push(format!("Reference PNG size: {:?}", picture.dimensions()));
                }
                // The numbers and the picture must come from the same run, or a blank picture would pass.
                if picture.pixels().any(|pixel| pixel.0[3] != 255) {
                    problems.push("Reference PNG is not opaque".into());
                }
                for (key, frame) in expected.cases.get(&name).iter().flat_map(|c| &c.frames) {
                    if !draws_in(&picture, *frame) {
                        problems.push(format!("Reference PNG is empty where {key} should be"));
                    }
                }
                for (key, sample) in expected.cases.get(&name).iter().flat_map(|c| &c.samples) {
                    let [x, y] = sample.at.map(|at| (at * DENSITY as f32).floor() as u32);
                    let drawn = picture.get_pixel_checked(x, y).map(|pixel| {
                        let [r, g, b, _] = pixel.0;
                        [r, g, b]
                    });
                    if !near(drawn, channels(&sample.rgb)) {
                        problems.push(format!("Reference PNG does not show sample {key}"));
                    }
                }
                std::fs::copy(reference_image, copies.join(file))?;
            } else {
                problems.push("Missing reference PNG".into());
            }
            let passed = problems.is_empty() && differences.iter().all(|diff| diff.3);
            actual.cases.insert(name.clone(), measured);
            reports.push(Report {
                name,
                has_picture,
                passed,
                problems,
                differences,
            });
        }
    }
    let mut extras: BTreeSet<_> = expected
        .cases
        .keys()
        .filter(|name| !actual.cases.contains_key(*name))
        .cloned()
        .collect();
    for entry in std::fs::read_dir(reference)? {
        let entry = entry?;
        if let Some(name) = entry
            .file_name()
            .to_str()
            .and_then(|file| file.strip_suffix(".png"))
            && !actual.cases.contains_key(name)
        {
            extras.insert(name.to_owned());
        }
    }
    reports.extend(extras.into_iter().map(|name| Report {
        name,
        passed: false,
        has_picture: false,
        problems: vec!["Unexpected reference case".into()],
        differences: Vec::new(),
    }));
    let failed = reports.iter().filter(|report| !report.passed).count();
    reports.sort_by_key(|report| report.passed);
    write_report(report, &reports, failed)?;
    serde_json::to_writer_pretty(
        std::fs::File::create(pictures.join("reference.json"))?,
        &actual,
    )?;
    println!("{} passed; {failed} failed", reports.len() - failed);
    ensure!(failed == 0, "Reference comparison failed; see report.html");
    Ok(())
}

/// Anything but the page's own colour, which every case keeps in its top left corner.
fn draws_in(picture: &image::RgbaImage, [x, y, width, height]: [f32; 4]) -> bool {
    let page = picture.get_pixel_checked(0, 0);
    let pixels = |from: f32, length: f32| {
        let at = |dp: f32| (dp * DENSITY as f32).max(0.) as u32;
        at(from)..at(from + length)
    };
    pixels(y, height).any(|y| {
        pixels(x, width).any(|x| {
            let pixel = picture.get_pixel_checked(x, y);
            pixel.is_some() && pixel != page
        })
    })
}

fn channels(rgb: &str) -> Option<[u8; 3]> {
    let value = u32::from_str_radix(rgb, 16)
        .ok()
        .filter(|_| rgb.len() == 6)?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn near(a: Option<[u8; 3]>, b: Option<[u8; 3]>) -> bool {
    a.zip(b)
        .is_some_and(|(a, b)| a.into_iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2))
}

fn sample_points(case: &str, frames: &Frames) -> Vec<(String, [f32; 2])> {
    let mut points = Vec::new();
    let mut point = |sample: String, frame: &str, inset: Option<f32>| {
        if let Some(&[x, y, width, height]) = frames.get(frame) {
            points.push((sample, [x + inset.unwrap_or(width / 2.), y + height / 2.]));
        }
    };
    let left: &[(&str, &str, f32)] = match case {
        "button" | "button-off" => &[("filled", "filled", 6.), ("tonal", "tonal", 6.)],
        "button-hover" => &[("filled", "filled", 6.)],
        "icon-button" => &[("tonal", "tonal", 8.)],
        "chip" => &[("selected", "selected", 8.)],
        "chip-expandable" => &[("open", "open", 8.), ("folded", "folded", 8.)],
        "slider" => &[("track", "default", 16.)],
        "progress" => &[
            ("linearActive", "linear", 10.),
            ("linearTrack", "linear", 150.),
        ],
        "mood" => &[("tile", "tile", 12.)],
        "row-playlist" => &[("playlist", "playlist", 39.)],
        "row-artist" => &[("artist", "artist", 39.)],
        "badge" => &[
            ("explicit", "explicit", 4.),
            ("live", "live", 4.),
            ("ai", "ai", 4.),
        ],
        _ => &[],
    };
    for &(sample, frame, inset) in left {
        point(sample.into(), frame, Some(inset));
    }
    match case {
        "switch" => {
            for frame in ["off", "on", "offDisabled", "onDisabled"] {
                point(format!("{frame}Track"), frame, Some(6.));
                let thumb = if frame.starts_with("on") {
                    frames[frame][2] - 16.
                } else {
                    16.
                };
                point(format!("{frame}Thumb"), frame, Some(thumb));
            }
        }
        "checkbox" | "radio" => {
            for frame in ["off", "on", "onDisabled"] {
                point(frame.into(), frame, None);
            }
        }
        "slider" => point("thumb".into(), "default", None),
        "card" => {
            for frame in ["filled", "elevated", "outlined-surface"] {
                point(frame.into(), frame, None);
            }
        }
        "divider" => point("full".into(), "full", None),
        "dialog" => point("dialog".into(), "dialog", Some(12.)),
        _ => {}
    }
    for (key, dx, dy) in match case {
        "search-field" => &[("empty", 100., 6.), ("typed", 100., 6.)][..],
        "menu" => &[("surface", 100., 4.)][..],
        "card-song" | "card-playlist" => &[("short", 20., 20.), ("long", 20., 20.)][..],
        "card-video" => &[("video", 20., 20.), ("live", 20., 20.)][..],
        "card-artist" => &[("artist", 90., 90.)][..],
        "settings" => &[("group", 520., 100.)][..],
        _ => &[],
    } {
        if let Some([x, y, _, _]) = frames.get(*key) {
            points.push(((*key).into(), [*x + dx, *y + dy]));
        }
    }
    points
}

type Difference = (String, String, String, bool);
fn compare_frames(
    case: &str,
    actual: &Frames,
    expected: &Frames,
    differences: &mut Vec<Difference>,
    problems: &mut Vec<String>,
) {
    for (id, want) in expected {
        if let Some(got) = actual.get(id) {
            let okay = want.iter().zip(got).enumerate().all(|(i, (want, got))| {
                let tolerance = if case == "type" && i == 2 {
                    want.abs() * 0.01
                } else {
                    0.5
                };
                (want - got).abs() <= tolerance
            });
            differences.push((id.clone(), format!("{want:?}"), format!("{got:?}"), okay));
        } else {
            problems.push(format!("Missing frame {id}"));
        }
    }
    for id in actual.keys().filter(|id| !expected.contains_key(*id)) {
        problems.push(format!("Unexpected frame {id}"));
    }
}

struct Report {
    name: String,
    has_picture: bool,
    passed: bool,
    problems: Vec<String>,
    differences: Vec<Difference>,
}
fn html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn write_report(report: &Path, reports: &[Report], failed: usize) -> Result<()> {
    let mut out = format!(
        r#"<!doctype html><meta charset="utf-8"><title>SimpMusic reference comparison</title><style>
body{{font:14px system-ui;margin:24px;background:#171717;color:#eee}} section{{padding:16px;border-top:1px solid #555}} .pictures{{display:grid;grid-template-columns:repeat(3,1fr);gap:8px}} figure{{margin:0}} img{{display:block;width:100%}} .overlay{{display:grid}} .overlay img{{grid-area:1/1}} .overlay img+img{{opacity:.5}} td,th{{text-align:left;padding:4px 12px}} .fail{{color:#ffa2a2}}
</style><h1>Reference comparison</h1><p>{} passed · {failed} failed</p>"#,
        reports.len() - failed
    );
    for Report {
        name,
        has_picture,
        passed,
        problems,
        differences,
    } in reports
    {
        let name = html(name);
        write!(
            out,
            r#"<section><h2 class="{}">{name}</h2>"#,
            if *passed { "pass" } else { "fail" }
        )?;
        if *has_picture {
            write!(
                out,
                r#"<div class="pictures"><figure><figcaption>Compose</figcaption><img src="reference/{name}.png"></figure><figure><figcaption>Rust</figcaption><img src="actual/{name}.png"></figure><figure><figcaption>Overlay (50%)</figcaption><div class="overlay"><img src="reference/{name}.png"><img src="actual/{name}.png"></div></figure></div>"#
            )?;
        }
        for problem in problems {
            write!(out, r#"<p class="fail">{}</p>"#, html(problem))?;
        }
        out.push_str("<table><tr><th>Measurement<th>Compose<th>Rust<th>Result");
        for (key, expected, actual, passed) in differences {
            write!(
                out,
                r#"<tr><td>{}<td>{}<td>{}<td class="{}">{}"#,
                html(key),
                html(expected),
                html(actual),
                if *passed { "pass" } else { "fail" },
                if *passed { "Pass" } else { "Fail" }
            )?;
        }
        out.push_str("</table></section>");
    }
    std::fs::write(report.join("report.html"), out)?;
    Ok(())
}

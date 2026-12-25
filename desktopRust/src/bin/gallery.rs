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

#[path = "gallery/cases.rs"]
mod cases;
#[path = "gallery/components.rs"]
mod components;
#[path = "gallery/composed.rs"]
mod composed;
#[path = "gallery/effect_page.rs"]
mod effect_page;
#[path = "gallery/layers.rs"]
mod layers;

use anyhow::{Context as _, Result, bail, ensure};
use effect_page::{effects_page, pattern};
use gpui_kit::{prelude::FluentBuilder as _, test::TestWindowExt as _, *};
use simpmusic_desktop::{
    components::text::Text,
    effects::{self, Glass},
    i18n,
    icons::{Assets, ICONS, Icon, icon},
    theme::{self, Appearance, Mode, Theme, color::SEED, motion::Motion, scoped, typography::Role},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Page {
    Colors,
    Type,
    Icons,
    Effects,
    Motion,
    Buttons,
    Chips,
    Controls,
    Progress,
    Surfaces,
    Marquee,
    Sheets,
    Dialogs,
    Menus,
    Fields,
    Overlays,
    TopBars,
    Cards,
    Hero,
    Rows,
    Settings,
    States,
}

impl Page {
    const ALL: [Self; 22] = [
        Self::Colors,
        Self::Type,
        Self::Icons,
        Self::Effects,
        Self::Motion,
        Self::Buttons,
        Self::Chips,
        Self::Controls,
        Self::Progress,
        Self::Surfaces,
        Self::Marquee,
        Self::Sheets,
        Self::Dialogs,
        Self::Menus,
        Self::Fields,
        Self::Overlays,
        Self::TopBars,
        Self::Cards,
        Self::Hero,
        Self::Rows,
        Self::Settings,
        Self::States,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::Colors => "Colors",
            Self::Type => "Type",
            Self::Icons => "Icons",
            Self::Effects => "Effects",
            Self::Motion => "Motion",
            Self::Buttons => "Buttons",
            Self::Chips => "Chips",
            Self::Controls => "Controls",
            Self::Progress => "Progress",
            Self::Surfaces => "Surfaces",
            Self::Marquee => "Marquee",
            Self::Sheets => "Sheets",
            Self::Dialogs => "Dialogs",
            Self::Menus => "Menus",
            Self::Fields => "Fields",
            Self::Overlays => "Overlays",
            Self::TopBars => "TopBars",
            Self::Cards => "Cards",
            Self::Hero => "Hero",
            Self::Rows => "Rows",
            Self::Settings => "Settings",
            Self::States => "States",
        }
    }
    fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Colors => (1100, 730),
            Self::Type => (1200, 840),
            Self::Icons => (1160, 1030),
            Self::Effects => (1140, 1110),
            Self::Motion => (1080, 620),
            Self::Buttons => (990, 455),
            Self::Chips => (990, 400),
            Self::Controls => (990, 540),
            Self::Marquee => (990, 575),
            Self::Progress | Self::Surfaces => (990, 370),
            Self::Sheets | Self::Menus | Self::Overlays => (990, 700),
            Self::Dialogs | Self::Fields => (990, 560),
            Self::TopBars => (990, 400),
            Self::Cards => (1110, 520),
            Self::Hero => (1580, 1270),
            Self::Rows => (850, 510),
            Self::Settings => (850, 680),
            Self::States => (990, 1170),
        }
    }
}

struct Gallery {
    page: Page,
    appearance: Appearance,
    language: usize,
    artwork: Arc<RenderImage>,
    blurred: Arc<RenderImage>,
    offset: f32,
    live: bool,
    components: components::Controls,
    layers: layers::Layers,
    composed: composed::Composed,
    _appearance: Subscription,
}

const LANGUAGES: [&str; 4] = ["en", "vi", "ja", "he"];
const MODES: [Mode; 4] = [Mode::System, Mode::Dark, Mode::Light, Mode::Amoled];
const SEEDS: [u32; 3] = [SEED, 0xd10000, 0x4caf50];
const TEXT_SCALES: [f32; 3] = [0.9, 1., 1.1];
const TINTS: [f32; 3] = [0., 0.5, 1.];

impl Gallery {
    fn new(page: Page, mode: Mode, live: bool, window: &Window, cx: &mut App) -> Self {
        let appearance = Appearance {
            mode,
            liquid_glass: true,
            ..Appearance::default()
        };
        Theme::apply(appearance, window.appearance(), cx);
        let image = pattern();
        let blurred = effects::blurred_picture(&image, 440, 122, 26.);
        let mut bgra = image;
        for pixel in bgra.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        let artwork = Arc::new(RenderImage::new([image::Frame::new(bgra)]));
        Self {
            page,
            appearance,
            language: 0,
            artwork,
            blurred,
            offset: 44.,
            live,
            components: components::Controls::default(),
            layers: layers::Layers::default(),
            composed: composed::Composed::default(),
            _appearance: Theme::observe_window(window),
        }
    }

    fn select(&mut self, option: Setting, window: &Window, cx: &mut Context<Self>) {
        match option {
            Setting::Page(page) => {
                self.page = page;
                self.layers = layers::Layers::default();
            }
            Setting::Mode => self.appearance.mode = next(&MODES, self.appearance.mode),
            Setting::Seed => self.appearance.seed = next(&SEEDS, self.appearance.seed),
            Setting::TextSize => {
                self.appearance.text_scale = next(&TEXT_SCALES, self.appearance.text_scale)
            }
            Setting::Font => self.appearance.system_font = !self.appearance.system_font,
            Setting::Glass => self.appearance.liquid_glass = !self.appearance.liquid_glass,
            Setting::Tint => self.appearance.tint = next(&TINTS, self.appearance.tint),
            Setting::Language => {
                self.language = (self.language + 1) % LANGUAGES.len();
                i18n::set_language(LANGUAGES[self.language], cx);
            }
        }
        Theme::apply(self.appearance, window.appearance(), cx);
        cx.notify();
    }

    fn controls(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let choice = |id: &'static str, label: String, option: Setting, selected: bool| {
            div()
                .id(id)
                .px(px(10.))
                .py(px(5.))
                .rounded(px(8.))
                .cursor_pointer()
                .bg(if selected {
                    theme.scheme.secondary_container
                } else {
                    theme.scheme.surface_container
                })
                .hover(|s| s.bg(theme.scheme.surface_container_high))
                .on_click(cx.listener(move |this, _, window, cx| this.select(option, window, cx)))
                .child(Text::new(label).role(Role::LabelLarge))
        };
        div()
            .flex()
            .gap(px(6.))
            .flex_wrap()
            .children(Page::ALL.into_iter().map(|page| {
                choice(
                    page.name(),
                    page.name().into(),
                    Setting::Page(page),
                    page == self.page,
                )
            }))
            .children(
                [
                    (
                        "mode",
                        format!("Mode: {:?}", self.appearance.mode),
                        Setting::Mode,
                    ),
                    (
                        "seed",
                        format!("Seed: #{:06X}", self.appearance.seed),
                        Setting::Seed,
                    ),
                    (
                        "text-size",
                        format!("Text: {:.0}%", 100. * self.appearance.text_scale),
                        Setting::TextSize,
                    ),
                    (
                        "font",
                        if self.appearance.system_font {
                            "System font"
                        } else {
                            "Poppins"
                        }
                        .into(),
                        Setting::Font,
                    ),
                    (
                        "glass",
                        if self.appearance.liquid_glass {
                            "Glass on"
                        } else {
                            "Glass off"
                        }
                        .into(),
                        Setting::Glass,
                    ),
                    (
                        "tint",
                        format!("Tint: {:.1}", self.appearance.tint),
                        Setting::Tint,
                    ),
                    (
                        "language",
                        format!("Language: {}", LANGUAGES[self.language]),
                        Setting::Language,
                    ),
                ]
                .into_iter()
                .map(|(id, label, setting)| choice(id, label, setting, false)),
            )
    }
}

#[derive(Clone, Copy)]
enum Setting {
    Page(Page),
    Mode,
    Seed,
    TextSize,
    Font,
    Glass,
    Tint,
    Language,
}

fn next<T: Copy + PartialEq>(options: &[T], current: T) -> T {
    options[(options
        .iter()
        .position(|&item| item == current)
        .unwrap_or(0)
        + 1)
        % options.len()]
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let page = match self.page {
            Page::Colors => colors(&theme),
            Page::Type => types(&theme),
            Page::Icons => icons(&theme),
            Page::Effects => {
                let opacity = effects::bar_fade(self.offset > 0., window, cx);
                let demos =
                    effects_page(&theme, &self.artwork, &self.blurred, self.offset, opacity);
                div().child(
                    div()
                        .id("effect-demos")
                        .child(demos)
                        .when(self.live, |page| {
                            page.on_scroll(cx.listener(|gallery, event: &ScrollEvent, _, cx| {
                                let delta = event.delta.pixel_delta(px(36.));
                                if !event.modifiers.shift && delta.x == px(0.) {
                                    return;
                                }
                                gallery.offset =
                                    (gallery.offset - f32::from(delta.x + delta.y)).clamp(0., 96.);
                                cx.notify();
                                cx.stop_propagation();
                            }))
                        }),
                )
            }
            Page::Motion => motion(&theme),
            Page::Sheets
            | Page::Dialogs
            | Page::Menus
            | Page::Fields
            | Page::Overlays
            | Page::TopBars => layers::page(self, &theme, cx),
            Page::Cards | Page::Hero | Page::Rows | Page::Settings | Page::States => {
                composed::page(self, &theme, cx)
            }
            _ => components::page(self, &theme, cx),
        };
        div()
            .id("gallery-root")
            .tab_group()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(18.))
            .bg(theme.window_bg())
            .when(self.live, |root| root.child(self.controls(&theme, cx)))
            .child(
                div()
                    .id("gallery")
                    .bg(theme.panel_bg())
                    .rounded(px(12.))
                    .px(px(18.))
                    .py(px(14.))
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(Text::new(self.page.name()).role(Role::TitleLarge))
                    .child(
                        Text::new(format!(
                            "SimpMusic Desktop / Design system  •  {}",
                            simpmusic_desktop::t!(your_library)
                        ))
                        .role(Role::BodySmall),
                    )
                    .child(div().mt(px(12.)).child(page)),
            )
    }
}

fn colors(theme: &Theme) -> Div {
    let cells: Vec<_> = theme.scheme.roles().collect();
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(cells.chunks(6).map(|row| {
            div()
                .flex()
                .gap(px(4.))
                .children(row.iter().map(|&(name, color)| {
                    let rgb = gpui_kit::Rgba::from(color);
                    let hex = [rgb.r, rgb.g, rgb.b].map(|channel| (channel * 255.).round() as u8);
                    let ink = if 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b > 0.53 {
                        gpui_kit::rgb(0)
                    } else {
                        gpui_kit::rgb(0xffffff)
                    };
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(70.))
                        .px(px(8.))
                        .rounded(px(4.))
                        .bg(color)
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(4.))
                        .child(
                            Text::new(name)
                                .role(Role::BodySmall)
                                .size(9.5)
                                .color(ink)
                                .lines(1),
                        )
                        .child(
                            Text::new(format!("#{:02X}{:02X}{:02X}", hex[0], hex[1], hex[2]))
                                .role(Role::BodySmall)
                                .color(ink),
                        )
                }))
        }))
}

fn types(theme: &Theme) -> Div {
    let title = |style: &str| Text::new(style.to_owned()).role(Role::LabelLarge);
    let mut table = div().flex().flex_col().gap(px(2.));
    table = table.child(
        div()
            .flex()
            .gap(px(8.))
            .child(div().w(px(130.)).child(title("Role")))
            .children(
                [
                    "Small / 90%",
                    "Default / 100%",
                    "Large / 110%",
                    "System font",
                ]
                .into_iter()
                .map(|label| div().flex_1().min_w_0().child(title(label))),
            ),
    );
    for role in Role::ALL {
        let mut row = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(27.))
            .border_b_1()
            .border_color(theme.scheme.outline_variant)
            .child(
                div()
                    .w(px(130.))
                    .flex_shrink_0()
                    .child(title(&format!("{role:?}"))),
            );
        for (scale, system_font) in [(0.9, false), (1., false), (1.1, false), (1., true)] {
            let mut local = theme.clone();
            local.appearance.text_scale = scale * theme.appearance.text_scale;
            local.appearance.system_font = system_font || theme.appearance.system_font;
            row = row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(scoped(local, Text::new("SimpMusic").role(role).lines(1))),
            );
        }
        table = table.child(row);
    }
    table.child(div().mt(px(8.)).flex().gap(px(8.)).children([
        ("Vietnamese", "Nghe Như Tình Yêu — Những bài hát yêu thích", TextAlign::Left),
        ("Japanese", "音楽を聴く — お気に入りの曲", TextAlign::Left),
        ("Hebrew with Latin", "נגינה עכשיו · SimpMusic (2026)", TextAlign::Right),
    ].map(|(label, example, align)| {
        div().flex_1().min_w_0().p(px(8.)).bg(theme.scheme.surface_container)
            .child(title(label)).child(Text::new(example).role(Role::TitleMedium).align(align).lines(2))
    }))).child(div().w(px(310.)).mt(px(8.)).child(Text::new("A very long track title that cannot fit in the space available — the end is ellipsized.").role(Role::TitleMedium).lines(1).align(TextAlign::Left)))
}

fn icons(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(ICONS.chunks(10).map(|row| {
            div()
                .flex()
                .gap(px(4.))
                .children(row.iter().map(|&(symbol, name, _)| {
                    div()
                        .w(relative(0.096))
                        .h(px(60.))
                        .bg(theme.scheme.surface_container)
                        .rounded(px(4.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(icon(symbol, 24., theme.scheme.on_surface))
                        .child(
                            Text::new(name.replace('_', "_\u{200b}"))
                                .role(Role::LabelLarge)
                                .size(9.)
                                .lines(2)
                                .align(TextAlign::Center),
                        )
                }))
        }))
}

fn motion(theme: &Theme) -> Div {
    let times = [0, 16, 33, 67, 100, 150, 200, 300, 450];
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(Motion::ALL.map(|spring| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(48.))
                .child(
                    div()
                        .w(px(120.))
                        .child(Text::new(format!("{spring:?}")).role(Role::LabelLarge)),
                )
                .children(times.map(|ms| {
                    let sample = spring.sample(Duration::from_millis(ms));
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(42.))
                        .relative()
                        .bg(theme.scheme.surface_container)
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .bottom_0()
                                .w(relative((sample * 0.85).clamp(0., 1.)))
                                .h(px(3.))
                                .bg(theme.scheme.primary),
                        )
                        .child(
                            Text::new(format!("{ms} ms / {sample:.2}"))
                                .role(Role::BodySmall)
                                .lines(1),
                        )
                }))
        }))
}

fn shots(output: &Path) -> Result<()> {
    std::fs::create_dir_all(output)?;
    let text_system = gpui_platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_platform(
        text_system.clone(),
        Arc::new(Assets),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| theme::install(cx, text_system));
    for mode in [Mode::Dark, Mode::Light, Mode::Amoled] {
        for page in Page::ALL {
            let (width, height) = page.dimensions();
            let window = app.open_window(
                size(px(width as f32), px(height as f32)),
                move |window, cx| {
                    let view = cx.new(|cx| Gallery::new(page, mode, false, window, cx));
                    cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
                },
            )?;
            let handle = window.into();
            app.simulate_window_scale_factor_change(handle, 2.);
            app.update_window(handle, |_, window, cx| window.render_frame(cx))?;
            app.advance_clock(Duration::from_millis(if matches!(page, Page::Marquee) {
                2500
            } else {
                1600
            }));
            app.update_window(handle, |_, window, cx| window.render_frame(cx))?;
            let image = app.capture_screenshot(handle)?;
            ensure!(
                image.dimensions() == (width * 2, height * 2),
                "{} capture has the wrong dimensions",
                page.name()
            );
            let name = format!("{}-{mode:?}.png", page.name()).to_ascii_lowercase();
            image
                .save(output.join(&name))
                .with_context(|| format!("Writing {name}"))?;
            println!("Captured {name}");
            let target = match page {
                Page::Buttons => Some("button-0"),
                Page::Controls => Some("switch-off"),
                Page::Cards => Some("gallery-card-song"),
                _ => None,
            };
            if let Some(target) = target {
                let center = app.update_window(handle, |_, window, cx| {
                    let position = window
                        .try_find(target)
                        .expect("gallery control")
                        .bounds()
                        .center();
                    cases::hover(window, cx, position);
                    window.render_frame(cx);
                    position
                })?;
                for state in ["hover", "focus", "pressed"] {
                    app.update_window(handle, |_, window, cx| {
                        match state {
                            "focus" => window.press("tab", cx),
                            "pressed" => cases::mouse(window, cx, center, true),
                            _ => {}
                        }
                        window.render_frame(cx);
                    })?;
                    app.advance_clock(Duration::from_millis(180));
                    app.update_window(handle, |_, window, cx| window.render_frame(cx))?;
                    app.capture_screenshot(handle)?
                        .save(output.join(format!("{state}-{name}")))?;
                }
                app.update_window(handle, |_, window, cx| {
                    cases::mouse(window, cx, center, false)
                })?;
            }
            layers::captures(
                page,
                &format!("{mode:?}").to_ascii_lowercase(),
                &mut app,
                handle,
                output,
            )?;
            app.update_window(handle, |_, window, _| window.remove_window())?;
        }
    }
    app.update(|cx| i18n::set_language("he", cx));
    for page in [
        Page::Buttons,
        Page::Chips,
        Page::Controls,
        Page::Marquee,
        Page::Fields,
        Page::TopBars,
        Page::Cards,
        Page::Hero,
        Page::Rows,
        Page::Settings,
        Page::States,
    ] {
        let (width, height) = page.dimensions();
        let handle = app
            .open_window(
                size(px(width as f32), px(height as f32)),
                move |window, cx| {
                    let view = cx.new(|cx| {
                        let mut gallery = Gallery::new(page, Mode::Dark, false, window, cx);
                        gallery.appearance.text_scale = 1.1;
                        Theme::apply(gallery.appearance, window.appearance(), cx);
                        gallery
                    });
                    cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
                },
            )?
            .into();
        app.simulate_window_scale_factor_change(handle, 2.);
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        app.advance_clock(Duration::from_millis(2500));
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        let name = format!("{}-rtl-110.png", page.name()).to_ascii_lowercase();
        app.capture_screenshot(handle)?.save(output.join(&name))?;
        println!("Captured {name}");
        app.update_window(handle, |_, w, _| w.remove_window())?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag, output] if flag == "--shots" => return shots(&PathBuf::from(output)),
        [flag, reference, report] if flag == "--compare" => {
            return cases::compare(Path::new(reference), Path::new(report));
        }
        [] => {}
        _ => bail!("Usage: simpmusic-gallery [--shots DIRECTORY | --compare REFERENCE REPORT]"),
    }
    let (app, text_system) = theme::application();
    app.with_assets(Assets).run(move |cx| {
        theme::install(cx, text_system);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let opening = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1200.), px(860.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("SimpMusic Design System".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| {
                let view = cx.new(|cx| Gallery::new(Page::Colors, Mode::System, true, window, cx));
                cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                eprintln!("Could not open the gallery: {error}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    Ok(())
}

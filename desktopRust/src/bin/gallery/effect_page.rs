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

use super::*;

fn art(image: &Arc<RenderImage>) -> Img {
    img(ImageSource::Render(image.clone())).object_fit(ObjectFit::Cover)
}

pub(super) fn pattern() -> image::RgbaImage {
    let palette = [
        [233, 164, 75],
        [174, 54, 113],
        [29, 110, 122],
        [32, 45, 111],
        [247, 224, 162],
        [225, 102, 76],
    ];
    image::RgbaImage::from_fn(640, 360, |x, y| {
        let i = ((x / 58 + y / 40 * 3 + (x + y) / 83) % 6) as usize;
        let base = palette[i];
        let detail = if (x + 2 * y) % 19 < 4 {
            1.17
        } else if (2 * x + y) % 43 < 3 {
            0.65
        } else {
            1.
        };
        let [r, g, b] = base.map(|v| (v as f32 * detail).min(255.) as u8);
        image::Rgba([r, g, b, 255])
    })
}

fn bars(theme: &Theme, artwork: &Arc<RenderImage>, offset: f32, opacity: f32) -> Div {
    let tiles = |label, bar: Div| {
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(136.))
            .overflow_hidden()
            .rounded(px(8.))
            .child(
                art(artwork)
                    .absolute()
                    .top(px(-offset))
                    .w_full()
                    .h(px(240.)),
            )
            .child(
                bar.absolute()
                    .top_0()
                    .w_full()
                    .h(px(46.))
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .child(
                        Text::new(label)
                            .role(Role::TitleSmall)
                            .color(theme.scheme.on_surface),
                    ),
            )
    };
    div()
        .flex()
        .gap(px(8.))
        .child(tiles(
            "Home / Ultra thin   ·   Shift-scroll artwork",
            effects::bar_ultra_thin(theme.scheme.surface, theme.dark, opacity),
        ))
        .child(tiles(
            "Sidebar / 24 dp blur, tinted",
            effects::bar_tinted(theme.panel_bg(), 0.3, opacity),
        ))
}

fn glass_row(theme: &Theme, artwork: &Arc<RenderImage>, image: bool, id: usize) -> Div {
    let sheet = theme.sheet();
    let label = |label, role| Text::new(label).role(role).color(theme.scheme.on_surface);
    let slot = |width: f32, h: f32| {
        div()
            .w(px(width))
            .h(px(h))
            .flex()
            .items_center()
            .justify_center()
    };
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .h(px(94.))
        .overflow_hidden()
        .bg(theme.scheme.surface)
        .when(image, |row| row.child(art(artwork).absolute().size_full()))
        .child(scoped(
            theme.clone(),
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(effects::glass_control(
                    ("glass-control", id),
                    slot(44., 44.).child(icon(Icon::Search, 24., theme.scheme.on_surface)),
                    Glass::Control,
                    22.,
                ))
                .child(effects::glass_control(
                    ("glass-nav", id),
                    slot(96., 40.).child(label("Navigation", Role::LabelLarge)),
                    Glass::Control,
                    20.,
                ))
                .child(effects::glass_control(
                    ("glass-capsule", id),
                    slot(110., 48.)
                        .child(icon(Icon::PlayArrow, 24., theme.scheme.on_surface))
                        .child(label("Capsule", Role::LabelLarge)),
                    Glass::Capsule,
                    24.,
                ))
                .child(
                    effects::sheet_preview(&sheet)
                        .w(px(88.))
                        .h(px(71.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(label("Sheet", Role::LabelLarge)),
                ),
        ))
}

pub(super) fn effects_page(
    theme: &Theme,
    artwork: &Arc<RenderImage>,
    blurred: &Arc<RenderImage>,
    offset: f32,
    opacity: f32,
) -> Div {
    let label = |text| Text::new(text).role(Role::LabelLarge);
    let mut page = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(bars(theme, artwork, offset, opacity));
    for (i, (glass, tint)) in [(true, 0.), (true, 0.5), (true, 1.), (false, 0.5)]
        .into_iter()
        .enumerate()
    {
        let mut local = theme.clone();
        local.appearance.liquid_glass = glass;
        local.appearance.tint = tint;
        page = page.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().w(px(90.)).child(label(if glass {
                    ["Clear / 0", "Default / .5", "Tinted / 1"][i]
                } else {
                    "Glass off"
                })))
                .child(glass_row(&local, artwork, true, i * 2))
                .child(glass_row(&local, artwork, false, i * 2 + 1)),
        );
    }
    page = page.child(
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().w(px(90.)).child(label("Current look")))
            .child(glass_row(theme, artwork, true, 8))
            .child(glass_row(theme, artwork, false, 9)),
    );
    let mut light_appearance = theme.appearance;
    light_appearance.mode = Mode::Light;
    light_appearance.liquid_glass = true;
    light_appearance.tint = 0.5;
    let dark_page = Theme::new(light_appearance, WindowAppearance::Light).force_dark();
    let sheet = dark_page.sheet();
    page = page.child(
        div()
            .flex()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(126.))
                    .bg(dark_page.panel_bg())
                    .child(art(artwork).absolute().size_full())
                    .child(div().absolute().size_full().bg(rgba(0x00000080)))
                    .child(
                        effects::sheet_preview(&sheet)
                            .absolute()
                            .inset(px(12.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(scoped(
                                sheet,
                                Text::new("Light sheet over a forced-dark page")
                                    .role(Role::TitleMedium),
                            )),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(126.))
                    .bg(theme.scheme.surface)
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(6.))
                    .p(px(12.))
                    .child(label("Chip strip / both edge fades"))
                    .child(
                        effects::content_mask(
                            div().w_full().flex().gap(px(9.)).overflow_hidden(),
                            0.,
                            24.,
                            0.,
                            24.,
                        )
                        .children(
                            [
                                "Songs",
                                "Playlists",
                                "Artists",
                                "Albums",
                                "Podcasts",
                                "Recently played",
                            ]
                            .map(|name| {
                                div()
                                    .flex_shrink_0()
                                    .px(px(10.))
                                    .py(px(4.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(theme.scheme.outline_variant)
                                    .child(label(name))
                            }),
                        ),
                    )
                    .child(effects::group_opacity(
                        Text::new("Synthetic bold at 40% opacity").role(Role::TitleLarge),
                        0.4,
                    )),
            ),
    );
    let cell = |title, sample: Div| div().flex_1().min_w_0().child(label(title)).child(sample);
    let demo = || {
        div()
            .relative()
            .w_full()
            .h(px(118.))
            .overflow_hidden()
            .bg(theme.panel_bg())
    };
    let surface = theme.panel_bg();
    page.child(
        div()
            .flex()
            .gap(px(8.))
            .child(cell(
                "Picture mask",
                demo().child(
                    effects::content_mask(div().size_full(), 0., 0., 82., 0.)
                        .child(art(artwork).size_full()),
                ),
            ))
            .child(cell(
                "Smooth scrim",
                demo()
                    .child(art(artwork).absolute().size_full())
                    .child(effects::scrim(surface.opacity(0.), surface)),
            ))
            .child(cell(
                "Angled tint / 25°",
                demo().child(effects::angled_tint(theme.scheme.primary, surface, 25.)),
            ))
            .child(cell(
                "Blurred picture",
                demo().child(art(blurred).size_full()),
            ))
            .child(cell(
                "Hover zoom / clipped",
                demo().child(effects::hover_zoom(art(artwork).size_full(), 8., 1.)),
            )),
    )
    .child(
        effects::interactive(
            "effects-state-layer",
            theme.scheme.on_surface_variant,
            8.,
            div()
                .p(px(10.))
                .child(label("Hover, focus or press to see the state layer")),
        )
        .card(theme.scheme.on_surface),
    )
}

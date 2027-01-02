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

mod rendering_checks;

type Check = fn() -> anyhow::Result<()>;

fn main() -> anyhow::Result<()> {
    if !std::env::args().any(|arg| arg == "--ignored") {
        return Ok(());
    }
    // `-- --ignored shell layers` runs only those two.
    let checks: &[(&str, Check)] = &[
        ("foundation", rendering_checks::foundation),
        #[cfg(feature = "hot")]
        ("dev-tools", rendering_checks::dev_tools),
        #[cfg(feature = "hot")]
        ("hot-scroll", rendering_checks::hot_reload::scroll),
        ("sound-bars", rendering_checks::sound_bars),
        ("components", rendering_checks::components::run),
        ("composed", rendering_checks::composed::run),
        ("controls", rendering_checks::controls::run),
        ("overlays", rendering_checks::overlays::run),
        ("layers", rendering_checks::layers::run),
        ("transitions", rendering_checks::transitions::run),
        ("angled-tint", rendering_checks::angled_tint),
        ("home-handshake", rendering_checks::home_handshake),
        ("shell", rendering_checks::shell::run),
        ("speed-dial", rendering_checks::speed_dial::run),
        ("bars", rendering_checks::bars::run),
        ("early", rendering_checks::early::run),
        ("collections", rendering_checks::collections::run),
        ("menus", rendering_checks::menus::run),
        ("search", rendering_checks::search::run),
        ("player", rendering_checks::player::run),
        ("expressive", rendering_checks::styles::expressive::run),
        (
            "expressive-cards",
            rendering_checks::styles::expressive::under_the_fold,
        ),
        ("apple", rendering_checks::apple::run),
        ("soundcloud", rendering_checks::styles::soundcloud::run),
        (
            "soundcloud-looks",
            rendering_checks::styles::soundcloud::looks,
        ),
        ("desktop", rendering_checks::desktop::run),
        ("mini-window", rendering_checks::styles::mini_window::run),
        ("video", rendering_checks::styles::video::run),
        ("canvas", rendering_checks::styles::video::canvases),
        (
            "animated-artwork",
            rendering_checks::styles::video::animated_artwork,
        ),
        ("fullscreen", rendering_checks::styles::video::fullscreen),
        ("artist-clip", rendering_checks::styles::video::artist),
        ("video-memory", rendering_checks::styles::video::memory),
        ("lyrics", rendering_checks::lyrics::page),
        ("lyrics-styles", rendering_checks::lyrics::looks),
        ("lyrics-motion", rendering_checks::lyrics::moving),
        ("lyrics-panel", rendering_checks::lyrics::player_panel),
        ("lyrics-sheets", rendering_checks::lyrics::sheets),
        ("analytics", rendering_checks::analytics::run),
        ("library", rendering_checks::library::run),
        ("artist", rendering_checks::library::an_artist),
        ("library-layout", rendering_checks::library::other_windows),
        ("library-page", rendering_checks::library_page::run),
        ("settings", rendering_checks::settings::run),
        ("ai_apps", rendering_checks::settings::ai_apps),
        ("apple-model", rendering_checks::settings::apple_model),
        ("agent", rendering_checks::agent::run),
        ("pet", rendering_checks::agent::pet),
        ("agent-marks", rendering_checks::player::agent_marks),
        ("notifications", rendering_checks::notifications::run),
        ("app-log", rendering_checks::app_log::run),
        ("oauth", rendering_checks::oauth::run),
        ("sign-in", rendering_checks::sign_in::run),
        ("room", rendering_checks::room::run),
        ("radio-builder", rendering_checks::radio_builder::run),
        ("raised", rendering_checks::raised::run),
        ("kept", rendering_checks::kept::run),
        ("keyboard", rendering_checks::kept::by_keyboard),
        ("kept-lists", rendering_checks::kept::lists),
    ];
    let named: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .collect();
    for name in &named {
        anyhow::ensure!(
            checks.iter().any(|(check, _)| check == name),
            "no check is named {name}"
        );
    }
    for (name, check) in checks {
        if named.is_empty() || named.iter().any(|wanted| wanted == name) {
            println!("Checking {name}");
            check()?;
        }
    }
    println!("Rendered every check off-screen");
    Ok(())
}

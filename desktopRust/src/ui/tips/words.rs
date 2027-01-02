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
use crate::t;

/// One tip. `since` is the version that brought what it points at, "0" for what was always there.
pub(super) struct Tip {
    pub id: &'static str,
    pub since: &'static str,
    /// Its title and what it says, in the app's language.
    pub words: fn() -> [&'static str; 2],
}

macro_rules! tips {
    ($($id:literal, $since:literal, $title:ident, $body:ident;)*) => {
        &[$(Tip { id: $id, since: $since, words: || [t!($title), t!($body)] }),*]
    };
}

/// FeatureTips.kt, in its order, without the five whose controls only a phone has: search_recognize,
/// library_cached, settings_android_auto, settings_watch and ai_siri. The server has to know each of them (tipIds).
pub(super) const TIPS: &[Tip] = tips! {
    "home_ai", "3.0.0", tip_home_ai_title, tip_home_ai_body;
    "home_agent", "3.0.0", tip_home_agent_title, tip_home_agent_body;
    "home_create", "2.4.0", tip_home_create_title, tip_home_create_body;
    "home_avatar", "2.9.0", tip_home_avatar_title, tip_home_avatar_body;
    "home_moods", "0", tip_home_moods_title, tip_home_moods_body;
    "home_speed_dial", "3.0.0", tip_home_speed_dial_title, tip_home_speed_dial_body;
    "search_filters", "0", tip_search_filters_title, tip_search_filters_body;
    "player_output", "2.10.0", tip_player_output_title, tip_player_output_body;
    "player_lyrics", "0", tip_player_lyrics_title, tip_player_lyrics_body;
    "player_comments", "2.4.0", tip_player_comments_title, tip_player_comments_body;
    "player_queue", "3.0.0", tip_player_queue_title, tip_player_queue_body;
    "lyrics_share", "0", tip_lyrics_share_title, tip_lyrics_share_body;
    "menu_find_lyrics", "2.9.0", tip_menu_find_lyrics_title, tip_menu_find_lyrics_body;
    "menu_block", "2.9.0", tip_menu_block_title, tip_menu_block_body;
    "menu_sleep_timer", "2.9.0", tip_menu_sleep_timer_title, tip_menu_sleep_timer_body;
    "menu_share_image", "2.9.0", tip_menu_share_image_title, tip_menu_share_image_body;
    "library_replay_mix", "2.7.0", tip_library_replay_mix_title, tip_library_replay_mix_body;
    "library_wrapped", "0", tip_library_wrapped_title, tip_library_wrapped_body;
    "library_taste", "2.3.0", tip_library_taste_title, tip_library_taste_body;
    "analytics_range", "2.9.0", tip_analytics_range_title, tip_analytics_range_body;
    "analytics_receipt", "2.3.0", tip_analytics_receipt_title, tip_analytics_receipt_body;
    "analytics_calendar", "2.9.0", tip_analytics_calendar_title, tip_analytics_calendar_body;
    "artist_you_and", "2.9.0", tip_artist_you_and_title, tip_artist_you_and_body;
    "artist_liked", "2.2.0", tip_artist_liked_title, tip_artist_liked_body;
    "settings_media_quality", "2.9.0", tip_settings_media_quality_title, tip_settings_media_quality_body;
    "settings_equalizer", "2.9.0", tip_settings_equalizer_title, tip_settings_equalizer_body;
    "settings_network", "2.9.0", tip_settings_network_title, tip_settings_network_body;
    "settings_devices", "2.6.0", tip_settings_devices_title, tip_settings_devices_body;
    "settings_scrobbling", "2.10.0", tip_settings_scrobbling_title, tip_settings_scrobbling_body;
    "ai_agent", "3.0.0", tip_ai_agent_title, tip_ai_agent_body;
    "ai_apple", "3.0.0", tip_ai_apple_title, tip_ai_apple_body;
    "ai_apps", "3.0.0", tip_ai_apps_title, tip_ai_apps_body;
    "ai_pet", "3.0.0", tip_ai_pet_title, tip_ai_pet_body;
    "ai_instructions", "3.0.0", tip_ai_instructions_title, tip_ai_instructions_body;
    "desktop_sidebar", "2.4.0", tip_desktop_sidebar_title, tip_desktop_sidebar_body;
    "desktop_mini_player", "0", tip_desktop_mini_player_title, tip_desktop_mini_player_body;
};

#[cfg(test)]
mod tests {
    use super::TIPS;
    use std::{collections::HashSet, fs, path::Path};

    fn read(directory: &Path, into: &mut String) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(&path, into);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                into.push_str(&fs::read_to_string(&path).unwrap());
            }
        }
    }

    /// A control without its tip, or a tip whose control has gone, shows in nothing but this.
    #[test]
    fn every_tip_stands_at_a_control_and_every_control_has_one() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut code = String::new();
        read(&source.join("components"), &mut code);
        read(&source.join("ui"), &mut code);
        let placed = regex::Regex::new(r#"(?:Tipped::new|\.tip)\(\s*"(\w+)""#).unwrap();
        let placed: HashSet<_> = placed
            .captures_iter(&code)
            .map(|found| found.get(1).unwrap().as_str())
            .collect();
        let known: HashSet<_> = TIPS.iter().map(|tip| tip.id).collect();
        assert_eq!(known.len(), TIPS.len(), "an id is there twice");
        assert_eq!(placed, known);
    }
}

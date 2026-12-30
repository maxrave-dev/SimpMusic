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

//! What the server says about the settings (GET /settings, SettingsDto.kt).

use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Switch(pub &'static str);
#[derive(Clone, Copy)]
pub struct Text(pub &'static str);
#[derive(Clone, Copy)]
pub struct Whole(pub &'static str);
#[derive(Clone, Copy)]
pub struct Real(pub &'static str);
#[derive(Clone, Copy)]
pub struct Secret(pub &'static str);

macro_rules! keys {
    ($($name:ident: $kind:ident = $key:literal,)*) => {
        $(pub const $name: $kind = $kind($key);)*
        #[cfg(test)]
        const ALL: &[(&str, &str)] = &[$(($key, stringify!($kind)),)*];
    };
}

/// The settings by the names the server's table knows them by; the kind says what each of them holds.
pub mod keys {
    use super::{Real, Secret, Switch, Text, Whole};

    keys! {
        TIPS: Switch = "feature_tips_enabled",
        THEME_MODE: Text = "theme_mode",
        NOW_PLAYING_STYLE: Text = "now_playing_style",
        LYRICS_STYLE: Text = "lyrics_style",
        ANIMATED_LYRICS_BACKGROUND: Switch = "animated_lyrics_background",
        LYRICS_BACKGROUND_PULSE: Switch = "lyrics_background_pulse",
        ROMANIZATION: Text = "romanization_languages",
        THEME_COLOR_SOURCE: Text = "theme_color_source",
        CUSTOM_THEME_COLOR: Text = "custom_theme_color",
        LIQUID_GLASS: Switch = "enable_liquid_glass",
        LIQUID_GLASS_TINT: Real = "liquid_glass_tint",
        TITLE_MARQUEE: Switch = "title_marquee",
        SYSTEM_FONT: Switch = "system_font",
        TEXT_SIZE: Text = "text_size",
        LANGUAGE: Text = "language",
        LOCATION: Text = "location",
        PREFERRED_AUDIO_LANGUAGE: Text = "preferred_audio_language",
        QUALITY: Text = "quality",
        DOWNLOAD_QUALITY: Text = "download_quality",
        VIDEO_QUALITY: Text = "video_quality",
        VIDEO_DOWNLOAD_QUALITY: Text = "video_download_quality",
        AUTO_DOWNLOAD_LIKED: Switch = "auto_download_liked_songs",
        PLAY_VIDEO: Switch = "play_video",
        RADIO_AUDIO_ONLY: Switch = "radio_audio_only",
        SKIP_AI_ARTISTS: Switch = "skip_ai_artists",
        SYNC_FOLLOW: Switch = "sync_follow_to_youtube",
        SEND_BACK_TO_GOOGLE: Switch = "send_back_to_google",
        EXPLICIT_CONTENT: Switch = "explicit_content",
        KEEP_YOUTUBE_PLAYLIST_OFFLINE: Switch = "keep_youtube_playlist_offline",
        OFFLINE_ONLY: Switch = "offline_only",
        DNS_PROVIDER: Text = "doh_provider",
        DNS_CUSTOM_URL: Text = "doh_custom_url",
        USING_PROXY: Switch = "using_proxy",
        PROXY_TYPE: Text = "proxy_type",
        PROXY_HOST: Text = "proxy_host",
        PROXY_PORT: Whole = "proxy_port",
        PROXY_USERNAME: Text = "proxy_username",
        PROXY_PASSWORD: Secret = "proxy_password",
        EQUALIZER: Switch = "equalizer_enabled",
        EQUALIZER_PER_OUTPUT: Switch = "equalizer_per_output",
        DELAY: Switch = "delay_enabled",
        DELAY_TIME: Whole = "delay_time_ms",
        DELAY_FEEDBACK: Real = "delay_feedback",
        DELAY_MIX: Real = "delay_mix",
        REVERB: Switch = "reverb_enabled",
        REVERB_PRESET: Text = "reverb_preset",
        REVERB_MIX: Real = "reverb_mix",
        EIGHT_D: Switch = "eight_d_enabled",
        EIGHT_D_DIRECTION: Text = "eight_d_direction",
        EIGHT_D_PERIOD: Real = "eight_d_period_seconds",
        MODULATION: Switch = "modulation_enabled",
        MODULATION_TYPE: Text = "modulation_type",
        MODULATION_SPEED: Real = "modulation_speed_hz",
        MODULATION_DEPTH: Real = "modulation_depth",
        MODULATION_MIX: Real = "modulation_mix",
        DISTORTION: Switch = "distortion_enabled",
        DISTORTION_AMOUNT: Real = "distortion_amount",
        CROSSFEED: Switch = "crossfeed_enabled",
        CROSSFEED_LEVEL: Text = "crossfeed_level",
        NIGHT_MODE: Switch = "night_mode_enabled",
        NIGHT_MODE_LEVEL: Text = "night_mode_level",
        OUTPUT_MIX: Switch = "output_mix_enabled",
        OUTPUT_MONO: Switch = "output_mono",
        OUTPUT_BALANCE: Real = "output_balance",
        SAVE_PLAYBACK_STATE: Switch = "save_playback_state",
        SKIP_DISLIKED: Switch = "skip_disliked_songs",
        PAUSE_WHEN_MUTED: Switch = "pause_when_muted",
        RESUME_LONG_TRACKS: Switch = "resume_long_tracks",
        CROSSFADE: Switch = "crossfade_enabled",
        CROSSFADE_DURATION: Whole = "crossfade_duration",
        CROSSFADE_DJ_MODE: Switch = "crossfade_dj_mode",
        CROSSFADE_SKIP_ALBUM: Switch = "crossfade_skip_album",
        LOCAL_TRACKING: Switch = "local_tracking",
        PREFER_WORD_SYNCED: Switch = "prefer_word_synced_lyrics",
        LYRICS_OFFSET: Whole = "lyrics_offset_ms",
        TRANSLATION_LANGUAGE: Text = "translation_language",
        SUBTITLE_LANGUAGE: Text = "youtube_subtitle_language",
        TRANSCRIPT_FOR_VIDEOS: Switch = "youtube_transcript_for_videos",
        AUTO_CAPTIONS: Switch = "youtube_auto_captions",
        HELP_BUILD_LYRICS: Switch = "help_build_lyrics_database",
        CONTRIBUTOR_NAME: Text = "contributor_name",
        CONTRIBUTOR_EMAIL: Text = "contributor_email",
        AI_PROVIDER: Text = "ai_provider",
        AI_KEY: Secret = "ai_api_key",
        EXA_KEY: Secret = "exa_api_key",
        AGENT_INSTRUCTIONS: Text = "agent_instructions",
        AGENT_PET: Switch = "agent_pet",
        AI_MODEL: Text = "custom_model_id",
        AI_BASE_URL: Text = "custom_openai_base_url",
        AI_HEADERS: Secret = "custom_openai_headers",
        AI_TRANSLATION: Switch = "use_ai_translation",
        SPOTIFY_LYRICS: Switch = "spotify_lyrics",
        SPOTIFY_CANVAS: Switch = "spotify_canvas",
        ANIMATED_ARTWORK: Switch = "am_animated_artwork",
        RICH_PRESENCE: Switch = "rich_presence",
        LASTFM_SCROBBLE: Switch = "lastfm_scrobble",
        LISTENBRAINZ_SCROBBLE: Switch = "listenbrainz_scrobble",
        LIBREFM_SCROBBLE: Switch = "librefm_scrobble",
        TEAL_SCROBBLE: Switch = "teal_scrobble",
        TEAL_STATUS: Switch = "teal_status",
        SPONSOR_BLOCK: Switch = "sponsor_block_enabled",
        SPONSOR_BLOCK_CATEGORIES: Text = "sponsor_block_categories",
        BACKUP_DOWNLOADED: Switch = "backup_downloaded",
        AUTO_CHECK_FOR_UPDATES: Switch = "auto_check_for_updates",
        USAGE_STATISTICS: Switch = "usage_statistics",
        UPDATE_CHANNEL: Text = "update_channel",
    }

    #[cfg(test)]
    pub(super) fn all() -> &'static [(&'static str, &'static str)] {
        ALL
    }
}

/// Equal to the one before it means nothing on the page has changed.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub revision: i64,
    values: HashMap<String, Value>,
    secrets: HashMap<String, bool>,
    pub accounts: Accounts,
    pub casting: bool,
    pub eight_d_available: bool,
    pub usage_statistics_available: bool,
    pub last_checked_at: i64,
    pub sync: Sync,
    pub equalizer: Equalizer,
    pub presets: Vec<Preset>,
    pub lyrics_sources: Vec<LyricsSource>,
    pub blocked_songs: Vec<BlockedSong>,
    pub blocked_artists: Vec<BlockedArtist>,
    pub importing: Option<Import>,
    pub options: Options,
    /// Hot reload can put this window over a server from before AI apps.
    #[serde(default)]
    pub ai_tools: AiTools,
    /// Newest first.
    pub memories: Vec<Memory>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTools {
    /// AI apps, from outside.
    pub apps: Allowance,
    /// The agent inside the app.
    pub agent: Allowance,
    pub other_devices: bool,
    pub door: AiDoor,
    pub port: u16,
    pub addresses: Vec<String>,
    pub key: Option<String>,
    pub command: String,
    pub arguments: Vec<String>,
    pub last_caller: Option<String>,
    pub last_call_at: Option<i64>,
}

/// What one of them may do: what it reads, and what it can use.
#[derive(Clone, Default, Deserialize)]
pub struct Allowance {
    pub enabled: bool,
    pub data: Vec<Tick>,
    pub tools: Vec<Tick>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tick {
    /// As the server calls it.
    pub access: String,
    pub is_ticked: bool,
}

impl Tick {
    pub fn name(&self) -> &str {
        use crate::t;
        match self.access.as_str() {
            "library" => t!(ai_access_library),
            "history" => t!(ai_access_history),
            "play" => t!(ai_access_play),
            "queue" => t!(ai_access_queue),
            "save" => t!(ai_access_save),
            "playlists" => t!(ai_access_playlists),
            "sound" => t!(ai_access_sound),
            "outputs" => t!(ai_access_outputs),
            "view" => t!(ai_access_view),
            other => other,
        }
    }
}

/// One thing the agent remembers about the user.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    pub id: i64,
    /// "likes" or "asked".
    pub kind: String,
    pub text: String,
    /// Milliseconds since 1970.
    pub created_at: i64,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiDoor {
    #[default]
    Off,
    Starting,
    On,
    PortTaken,
    Failed,
}

impl AiTools {
    /// Whether other devices may connect. How far the door is says `door`.
    pub fn is_open(&self) -> bool {
        self.apps.enabled && self.other_devices
    }
}

impl Settings {
    pub fn on(&self, key: Switch) -> bool {
        self.values
            .get(key.0)
            .and_then(Value::as_bool)
            .unwrap_or_default()
    }
    pub fn text(&self, key: Text) -> &str {
        self.values
            .get(key.0)
            .and_then(Value::as_str)
            .unwrap_or_default()
    }
    pub fn whole(&self, key: Whole) -> i64 {
        self.values
            .get(key.0)
            .and_then(Value::as_i64)
            .unwrap_or_default()
    }
    pub fn real(&self, key: Real) -> f32 {
        self.values
            .get(key.0)
            .and_then(Value::as_f64)
            .unwrap_or_default() as f32
    }
    /// All there is to know about a secret.
    pub fn is_set(&self, key: Secret) -> bool {
        self.secrets.get(key.0).copied().unwrap_or_default()
    }
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Accounts {
    pub youtube: bool,
    pub spotify: bool,
    pub discord: bool,
    pub lastfm_available: bool,
    pub lastfm: Option<String>,
    pub listen_brainz: Option<String>,
    pub listen_brainz_server: String,
    pub librefm: Option<String>,
    pub teal: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sync {
    pub peers: Vec<String>,
    pub last_sync_at: Option<i64>,
    pub public_network: bool,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Equalizer {
    pub bands: Vec<f32>,
    pub preamp: f32,
    pub auto_eq_profile: String,
    pub per_output: bool,
    pub editable: bool,
    /// The output this curve belongs to; None is the one curve for all of them.
    pub target: Option<String>,
    pub output_name: Option<String>,
    pub output_kind: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub bands: Vec<f32>,
    pub preamp: f32,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LyricsSource {
    pub id: String,
    pub enabled: bool,
    pub word_times: bool,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct BlockedSong {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct BlockedArtist {
    pub id: Option<String>,
    pub name: String,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Import {
    pub step: String,
    pub processed: i32,
    pub total: i32,
    pub playlists: i32,
    pub songs: i32,
    pub skipped: i32,
    pub not_found: i32,
    pub message: String,
}

impl Import {
    /// Only a finished one can be closed: stopping it half written would leave no way to say which half.
    pub fn finished(&self) -> bool {
        matches!(self.step.as_str(), "success" | "error")
    }
    pub fn part(&self) -> f32 {
        if self.total > 0 {
            self.processed as f32 / self.total as f32
        } else {
            0.
        }
    }
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    pub languages: Vec<Named>,
    pub countries: Vec<String>,
    pub audio_qualities: Vec<String>,
    pub video_qualities: Vec<String>,
    pub ai_providers: Vec<Named>,
    pub dns_providers: Vec<DnsProvider>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Named {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct DnsProvider {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[cfg(test)]
mod tests {
    use super::{Settings, keys};
    use std::collections::HashMap;

    /// The server's table, read off its source: a key, how it is declared there, and whether it can be written.
    fn table() -> HashMap<String, (String, bool)> {
        let source = include_str!(
            "../../../desktopServer/src/main/kotlin/com/maxrave/simpmusic/server/bridge/SettingsTable.kt"
        );
        let end = source
            .find("private val TEXT_SIZES")
            .expect("end of the tables");
        let shown = source.find("val shownSettings").expect("second table");
        let mut found = HashMap::new();
        for kind in [
            "switch", "flag", "stored", "text", "secret", "whole", "real",
        ] {
            for (at, _) in source[..end].match_indices(&format!(" {kind}(")) {
                let rest = source[at..].split_once('(').unwrap().1.trim_start();
                let key = match rest.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next().unwrap().to_owned(),
                    None => {
                        assert!(rest.starts_with("NetworkPrefs.OFFLINE_ONLY"), "{rest:.40}");
                        "offline_only".to_owned()
                    }
                };
                let known = found.insert(key.clone(), (kind.to_owned(), at < shown));
                assert!(known.is_none(), "{key} is there twice");
            }
        }
        found
    }

    #[test]
    fn every_setting_of_the_pages_is_in_the_servers_table_with_its_kind() {
        let table = table();
        assert!(table.len() > 90, "the table was not read: {}", table.len());
        for (key, kind) in keys::all() {
            let (declared, _) = table
                .get(*key)
                .unwrap_or_else(|| panic!("{key} is unknown"));
            let expected = match declared.as_str() {
                "switch" | "flag" | "stored" => "Switch",
                "text" => "Text",
                "secret" => "Secret",
                "whole" => "Whole",
                _ => "Real",
            };
            assert_eq!(*kind, expected, "{key}");
        }
        assert_eq!(keys::all().len(), table.len(), "one the pages never use");
    }

    #[test]
    fn a_secret_has_no_value_to_read() {
        let table = table();
        for key in [
            "proxy_password",
            "custom_openai_headers",
            "ai_api_key",
            "exa_api_key",
        ] {
            assert_eq!(table[key].0, "secret", "{key}");
        }
        let source = include_str!(
            "../../../desktopServer/src/main/kotlin/com/maxrave/simpmusic/server/bridge/SettingsTable.kt"
        );
        for private in [
            "Token",
            "SessionKey",
            "cookie",
            "spdc",
            "appPassword",
            "Secret }",
        ] {
            assert!(
                !source.contains(private),
                "{private} is within the table's reach"
            );
        }
        let said: Settings = serde_json::from_str(
            r#"{"revision":-5,"values":{"proxy_port":8000},"secrets":{"proxy_password":true}}"#,
        )
        .unwrap();
        assert!(said.is_set(keys::PROXY_PASSWORD));
        assert!(!said.is_set(keys::AI_KEY));
        assert_eq!(said.whole(keys::PROXY_PORT), 8000);
        assert_eq!(said.revision, -5);
    }
}

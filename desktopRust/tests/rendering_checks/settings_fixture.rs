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

//! A server that keeps settings as the real one does: a change makes a new revision, and whoever waits for one hears
//! of it.

use serde_json::{Map, Value, json};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct Kept(Arc<Mutex<Value>>);

impl Kept {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(document())))
    }

    /// Changes what the server knows, as something else in the app would.
    pub fn change(&self, change: impl FnOnce(&mut Value)) {
        let mut kept = self.0.lock().unwrap();
        change(&mut kept);
        let revision = kept["revision"].as_i64().unwrap() + 1;
        kept["revision"] = revision.into();
    }

    pub fn value(&self, key: &str) -> Value {
        self.0.lock().unwrap()["values"][key].clone()
    }

    pub fn read(&self, pointer: &str) -> Value {
        let kept = self.0.lock().unwrap();
        kept.pointer(pointer).cloned().unwrap_or(Value::Null)
    }

    /// The answer to a request under /settings.
    pub fn answer(&self, path: &str, body: &Value) -> Option<(&'static str, Value)> {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let ok = json!({ "ok": true });
        if let Some(part) = route.strip_prefix("/ai-tools") {
            self.change(|kept| answer_ai_tools(&mut kept["aiTools"], part, body));
            return Some(("application/json", ok));
        }
        let part = route.strip_prefix("/settings")?;
        let answer = match part {
            "" if body.is_null() => {
                let seen = query.strip_prefix("seen=").and_then(|it| it.parse().ok());
                let until = Instant::now() + Duration::from_secs(2);
                while seen == self.read("/revision").as_i64() && Instant::now() < until {
                    thread::sleep(Duration::from_millis(5));
                }
                self.0.lock().unwrap().clone()
            }
            "" => {
                let key = body["key"].as_str().expect("a key").to_owned();
                self.change(|kept| {
                    if kept["secrets"].get(&key).is_some() {
                        kept["secrets"][&key] = (body["value"] != "").into();
                    } else {
                        assert!(kept["values"].get(&key).is_some(), "{key} is unknown");
                        if key == "equalizer_per_output" {
                            kept["equalizer"]["perOutput"] = body["value"].clone();
                            kept["equalizer"]["target"] = if body["value"] == true {
                                json!("headset")
                            } else {
                                Value::Null
                            };
                        }
                        kept["values"][&key] = body["value"].clone();
                    }
                });
                json!({ "enabled": true })
            }
            "/auto-download-liked" => {
                self.change(|kept| {
                    kept["values"]["auto_download_liked_songs"] = body["enabled"].clone()
                });
                json!({ "count": 12 })
            }
            "/ai-key" => {
                self.change(|kept| kept["secrets"]["ai_api_key"] = true.into());
                ok
            }
            "/ai-models" => json!({ "models": models() }),
            "/clear-history" => json!({ "count": 1200 }),
            "/check-update" => {
                self.change(|kept| kept["lastCheckedAt"] = 1_766_000_000_000_i64.into());
                json!({ "update": null })
            }
            "/secure-dns/probe" => {
                let millis = match query {
                    it if it.contains("cloudflare") => 18,
                    it if it.contains("google") => 23,
                    it if it.contains("mine") => 40,
                    _ => 0,
                };
                if millis > 0 {
                    json!({ "millis": millis, "failure": null })
                } else {
                    json!({ "millis": null, "failure": "TIMEOUT" })
                }
            }
            "/equalizer" => {
                self.change(|kept| {
                    for part in ["bands", "preamp"] {
                        if let Some(value) = body.get(part) {
                            kept["equalizer"][part] = value.clone();
                        }
                    }
                });
                ok
            }
            "/equalizer/save-preset" => {
                self.change(|kept| kept["presets"].as_array_mut().unwrap().push(body.clone()));
                ok
            }
            "/equalizer/delete-preset" => {
                self.change(|kept| {
                    kept["presets"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|it| it["name"] != body["value"])
                });
                ok
            }
            "/autoeq" => json!({ "entries": headphones(query), "known": 8850 }),
            "/autoeq/refresh" => json!({ "changed": false, "known": 8850 }),
            "/autoeq/apply" => {
                self.change(|kept| {
                    let bands = json!([1.5, -2.0, 0.0, 0.0, 1.0, 0.5, -1.0, 2.0, 3.0, 0.0]);
                    let gains = "1.5,-2.0,0.0,0.0,1.0,0.5,-1.0,2.0,3.0,0.0";
                    let entry = &body["entry"];
                    let label = [&entry["name"], &entry["source"]]
                        .map(|it| it.as_str().unwrap().to_owned())
                        .join(" · ");
                    kept["equalizer"]["bands"] = bands;
                    kept["equalizer"]["preamp"] = json!(-3.2);
                    kept["equalizer"]["autoEqProfile"] = format!("{label}\n{gains}").into();
                });
                ok
            }
            "/lyrics-sources" => {
                self.change(|kept| {
                    let known = kept["lyricsSources"].clone();
                    let order: Vec<Value> = body["sources"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|it| {
                            let known = known.as_array().unwrap();
                            let mut source =
                                known.iter().find(|k| k["id"] == it["id"]).unwrap().clone();
                            source["enabled"] = it["enabled"].clone();
                            source
                        })
                        .collect();
                    kept["lyricsSources"] = order.into();
                });
                ok
            }
            "/unblock-artist" => {
                self.change(|kept| {
                    kept["blockedArtists"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|it| it["id"] != body["id"])
                });
                ok
            }
            "/log-out" => {
                self.change(|kept| {
                    let service = body["value"].as_str().unwrap();
                    kept["accounts"][service] = match kept["accounts"][service] {
                        Value::Bool(_) => false.into(),
                        _ => Value::Null,
                    };
                });
                ok
            }
            "/librefm/authorize-url" => json!({ "value": "https://libre.fm/api/auth/?api_key=x" }),
            "/teal" => json!({ "username": null, "problem": "handle" }),
            "/import/dismiss" => {
                self.change(|kept| kept["importing"] = Value::Null);
                ok
            }
            _ => ok,
        };
        Some(("200 OK", answer))
    }
}

fn models() -> Vec<String> {
    [
        "claude-opus-5-6",
        "claude-sonnet-5-5",
        "gemini-4-pro",
        "gpt-6.2",
        "gpt-6.2-mini",
    ]
    .map(str::to_owned)
    .into_iter()
    .chain((1..40).map(|i| format!("open/model-{i}")))
    .collect()
}

fn headphones(query: &str) -> Vec<Value> {
    [
        ("Apple AirPods Pro 2", "crinacle", Some("711"), true),
        ("Sennheiser HD 600", "oratory1990", None, false),
        ("Sony WH-1000XM5", "Rtings", None, false),
        ("Moondrop Aria", "crinacle", Some("711"), false),
        ("Beyerdynamic DT 770 Pro 80 Ohm", "oratory1990", None, false),
        ("AKG K371", "oratory1990", None, true),
    ]
    .into_iter()
    .filter(|(name, ..)| {
        let query = query.trim_start_matches("query=").replace("%20", " ");
        name.to_lowercase().contains(&query.to_lowercase())
    })
    .map(|(name, source, rig, cached)| {
        json!({ "path": name.replace(' ', "-"), "name": name, "source": source, "rig": rig, "cached": cached })
    })
    .collect()
}

fn values() -> Value {
    const ON: [&str; 26] = [
        "feature_tips_enabled",
        "title_marquee",
        "play_video",
        "send_back_to_google",
        "explicit_content",
        "equalizer_enabled",
        "save_playback_state",
        "resume_long_tracks",
        "local_tracking",
        "youtube_auto_captions",
        "help_build_lyrics_database",
        "spotify_lyrics",
        "lastfm_scrobble",
        "teal_scrobble",
        "sponsor_block_enabled",
        "auto_check_for_updates",
        "usage_statistics",
        "crossfade_enabled",
        "delay_enabled",
        "reverb_enabled",
        "eight_d_enabled",
        "modulation_enabled",
        "distortion_enabled",
        "crossfeed_enabled",
        "night_mode_enabled",
        "output_mix_enabled",
    ];
    const OFF: [&str; 27] = [
        "animated_lyrics_background",
        "lyrics_background_pulse",
        "enable_liquid_glass",
        "system_font",
        "auto_download_liked_songs",
        "radio_audio_only",
        "skip_ai_artists",
        "sync_follow_to_youtube",
        "keep_youtube_playlist_offline",
        "offline_only",
        "using_proxy",
        "equalizer_per_output",
        "output_mono",
        "skip_disliked_songs",
        "pause_when_muted",
        "crossfade_dj_mode",
        "crossfade_skip_album",
        "prefer_word_synced_lyrics",
        "youtube_transcript_for_videos",
        "use_ai_translation",
        "spotify_canvas",
        "am_animated_artwork",
        "rich_presence",
        "listenbrainz_scrobble",
        "librefm_scrobble",
        "teal_status",
        "backup_downloaded",
    ];
    let mut values: Map<String, Value> = [
        ("theme_mode", json!("DARK")),
        ("now_playing_style", json!("APPLE_MUSIC")),
        ("lyrics_style", json!("CLASSIC")),
        ("romanization_languages", json!("JAPANESE,KOREAN")),
        ("theme_color_source", json!("CUSTOM")),
        ("custom_theme_color", json!("FF1ED760")),
        ("liquid_glass_tint", json!(0.5)),
        ("text_size", json!("DEFAULT")),
        ("language", json!("English")),
        ("location", json!("VN")),
        ("preferred_audio_language", json!("")),
        ("quality", json!("Medium - 129kps")),
        ("download_quality", json!("High Opus - 256kps (YT Premium)")),
        ("video_quality", json!("720p")),
        ("video_download_quality", json!("1080p")),
        ("doh_provider", json!("cloudflare")),
        ("doh_custom_url", json!("")),
        ("proxy_type", json!("PROXY_TYPE_HTTP")),
        ("proxy_host", json!("10.0.0.2")),
        ("proxy_port", json!(8080)),
        ("proxy_username", json!("listener")),
        ("delay_time_ms", json!(400)),
        ("delay_feedback", json!(0.45)),
        ("delay_mix", json!(0.3)),
        ("reverb_preset", json!("HALL")),
        ("reverb_mix", json!(0.25)),
        ("eight_d_direction", json!("LEFT_TO_RIGHT")),
        ("eight_d_period_seconds", json!(10.0)),
        ("modulation_type", json!("CHORUS")),
        ("modulation_speed_hz", json!(0.8)),
        ("modulation_depth", json!(0.5)),
        ("modulation_mix", json!(0.4)),
        ("distortion_amount", json!(0.2)),
        ("crossfeed_level", json!("MEDIUM")),
        ("night_mode_level", json!("LIGHT")),
        ("output_balance", json!(-0.25)),
        ("crossfade_duration", json!(5000)),
        ("lyrics_offset_ms", json!(120)),
        ("translation_language", json!("vi")),
        ("youtube_subtitle_language", json!("en")),
        ("contributor_name", json!("")),
        ("contributor_email", json!("")),
        ("ai_provider", json!("custom_openai")),
        ("custom_model_id", json!("gpt-6.2")),
        ("agent_instructions", json!("")),
        ("custom_openai_base_url", json!("")),
        ("sponsor_block_categories", json!("sponsor,intro")),
        ("update_channel", json!("github_release")),
    ]
    .map(|(key, value)| (key.to_owned(), value))
    .into_iter()
    .collect();
    for (keys, on) in [(&ON[..], true), (&OFF[..], false)] {
        for key in keys {
            values.insert((*key).to_owned(), on.into());
        }
    }
    values.into()
}

/// What an AI app on this computer starts.
pub const COMMAND: &str = "/Applications/SimpMusic.app/Contents/MacOS/simpmusic-mcp";
pub const KEY: &str = "smp_7Qd4_A_KEY_FOR_CHECKS_ONLY_x9";

/// The door opens at once, with an address and a key, while both switches are on.
fn answer_ai_tools(kept: &mut Value, part: &str, body: &Value) {
    if part == "/settings" {
        for (name, value) in body.as_object().expect("the choice") {
            let Some(choice) = value.as_object() else {
                kept[name] = value.clone();
                continue;
            };
            for (what, value) in choice {
                if what == "enabled" {
                    kept[name][what] = value.clone();
                    continue;
                }
                let ticked = value.as_array().expect("what is ticked");
                for tick in kept[name][what].as_array_mut().expect("the ticks") {
                    tick["isTicked"] = ticked.contains(&tick["access"]).into();
                }
            }
        }
    }
    let open = kept["apps"]["enabled"] == true && kept["otherDevices"] == true;
    kept["door"] = if open { "on" } else { "off" }.into();
    kept["addresses"] = if open {
        json!(["computer.local"])
    } else {
        json!([])
    };
    kept["key"] = match (open, part) {
        (false, _) => Value::Null,
        (true, "/new-key") => "smp_9new_ANOTHER_KEY_FOR_CHECKS_z1".into(),
        (true, _) => KEY.into(),
    };
}

/// Whoever may use the tools, with what is ticked before anybody chooses.
fn allowance(enabled: bool) -> Value {
    let ticks = |all: &[(&str, bool)]| -> Vec<Value> {
        all.iter()
            .map(|(access, on)| json!({ "access": access, "isTicked": on }))
            .collect()
    };
    json!({
        "enabled": enabled,
        "data": ticks(&[("library", false), ("history", false)]),
        "tools": ticks(&[("play", true), ("queue", true), ("save", false), ("playlists", false), ("sound", true),
            ("outputs", true), ("view", true)]),
    })
}

fn document() -> Value {
    let named = |pairs: &[(&str, &str)]| -> Vec<Value> {
        pairs
            .iter()
            .map(|(id, name)| json!({ "id": id, "name": name }))
            .collect()
    };
    let sources: Vec<Value> = [
        ("simpmusic", true, true),
        ("lrclib", true, true),
        ("better_lyrics", true, true),
        ("spotify", true, false),
        ("lrc_red", true, true),
        ("kugou", false, true),
        ("netease", false, true),
        ("youtube", false, false),
    ]
    .map(|(id, on, words)| json!({ "id": id, "enabled": on, "wordTimes": words }))
    .to_vec();
    json!({
        "revision": 1,
        "values": values(),
        "secrets": { "proxy_password": true, "custom_openai_headers": true, "ai_api_key": true, "exa_api_key": false },
        "accounts": {
            "youtube": true, "spotify": true, "discord": false, "lastfmAvailable": true,
            "lastfm": "listener", "listenBrainz": null, "listenBrainzServer": "",
            "librefm": null, "teal": null,
        },
        "casting": false,
        "eightDAvailable": true,
        "usageStatisticsAvailable": true,
        "lastCheckedAt": 1_765_000_000_000_i64,
        "sync": { "peers": ["Nothing Phone"], "lastSyncAt": 1_765_000_000_000_i64, "publicNetwork": false },
        "equalizer": {
            "bands": [5.0, 4.0, 3.0, 1.5, -0.5, -1.0, 0.5, 3.0, 4.0, 4.5], "preamp": -5.0,
            "autoEqProfile": "", "perOutput": false, "editable": true, "target": null,
            "outputName": "Studio Display Speakers", "outputKind": "DEVICE_SPEAKER",
        },
        "presets": [{ "name": "Late night", "bands": [2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, -2.0, -3.0], "preamp": -2.0 }],
        "lyricsSources": sources,
        "blockedSongs": [{ "id": "dQw4w9WgXcQ", "title": "Never Gonna Give You Up", "artists": "Rick Astley", "thumbnail": null }],
        "blockedArtists": [
            { "id": "UC1", "name": "A channel of endless loops", "thumbnail": null },
            { "id": "UC2", "name": "Another one", "thumbnail": null },
        ],
        "importing": null,
        "memories": [
            { "id": 1, "kind": "likes", "text": "Piano without vocals while working", "createdAt": 1_765_000_000_000_i64 },
            { "id": 2, "kind": "likes", "text": "No remixes", "createdAt": 1_766_000_000_000_i64 },
            { "id": 3, "kind": "asked", "text": "Talk to me in Vietnamese", "createdAt": 1_766_500_000_000_i64 },
        ],
        "aiTools": {
            "apps": allowance(false), "agent": allowance(false), "otherDevices": false, "door": "off", "port": 2608,
            "addresses": [], "key": null, "command": COMMAND, "arguments": [], "lastCaller": null, "lastCallAt": null,
        },
        "options": {
            "languages": named(&[("en-US", "English"), ("vi-VN", "Tiếng Việt"), ("it-IT", "Italiano"), ("de-DE", "Deutsch"),
                ("ru-RU", "Русский"), ("tr-TR", "Türkçe"), ("fi-FI", "Suomi"), ("he-IL", "עברית"), ("ar-SA", "العربية")]),
            "countries": ["AE", "AR", "AT", "AU", "AZ", "BA", "BD", "BE", "BG", "BH", "BO", "BR", "BY", "CA", "CH", "CL", "CO", "VN"],
            "audioQualities": ["Low - 66kps", "Medium - 129kps", "High Opus - 256kps (YT Premium)", "High AAC - 256kps (YT Premium)"],
            "videoQualities": ["1080p", "720p", "360p"],
            "aiProviders": named(&[("openrouter", "OpenRouter"), ("groq", "Groq"), ("deepseek", "DeepSeek"),
                ("mistral", "Mistral AI"), ("xai", "xAI (Grok)"), ("together", "Together AI"), ("fireworks", "Fireworks AI"),
                ("cerebras", "Cerebras"), ("anthropic", "Anthropic"), ("kilo", "Kilo (free, no API key)")]),
            "dnsProviders": [
                { "id": "cloudflare", "name": "Cloudflare", "url": "https://cloudflare-dns.com/dns-query" },
                { "id": "google", "name": "Google", "url": "https://dns.google/dns-query" },
                { "id": "adguard", "name": "AdGuard", "url": "https://dns.adguard-dns.com/dns-query" },
                { "id": "quad9", "name": "Quad9", "url": "https://dns.quad9.net/dns-query" },
                { "id": "custom", "name": "Custom", "url": "" },
            ],
        },
    })
}

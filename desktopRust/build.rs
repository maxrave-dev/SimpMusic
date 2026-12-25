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

use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};

/// The icon of the .exe, which GPUI gives the window and the taskbar as well: it looks for number 1.
#[cfg(windows)]
fn embed_icon() {
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join(r"..\composeApp\icon\circle_app_icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let script = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icon.rc");
    // Quoted the way Rust does, with the backslashes doubled, as the resource compiler reads it.
    fs::write(&script, format!("1 ICON {:?}\n", icon.to_str().unwrap())).unwrap();
    embed_resource::compile(script, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

type Strings = BTreeMap<String, [Option<String>; 6]>;

fn main() {
    #[cfg(windows)]
    embed_icon();
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../composeApp/src/commonMain/composeResources");
    println!("cargo:rerun-if-changed={}", root.display());
    println!("cargo:rerun-if-changed=../gradle/libs.versions.toml");
    let catalog = fs::read_to_string("../gradle/libs.versions.toml").expect("version catalog");
    let version = catalog
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "version-name").then(|| value.trim().trim_matches('"'))
        })
        .expect("version-name in version catalog");
    println!("cargo:rustc-env=SIMPMUSIC_VERSION={version}");
    for name in ["strings.xml", "app_name.xml"] {
        assert!(
            root.join("values").join(name).is_file(),
            "Missing base resource {name}"
        );
    }
    let mut locales = BTreeMap::new();
    for entry in fs::read_dir(&root).expect("Compose resources") {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap_or("");
        let locale = if name == "values" {
            "en".into()
        } else if let Some(tag) = name.strip_prefix("values-") {
            tag.replace("-r", "-")
        } else {
            continue;
        };
        let path = entry.path();
        println!("cargo:rerun-if-changed={}", path.display());
        let mut strings = Strings::new();
        let mut plurals = Strings::new();
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "xml") {
                continue;
            }
            println!("cargo:rerun-if-changed={}", path.display());
            if matches!(locale.as_str(), "iw" | "in") {
                continue;
            }
            let xml = fs::read_to_string(&path).unwrap();
            let doc = roxmltree::Document::parse(&xml)
                .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
            for node in doc
                .root_element()
                .children()
                .filter(roxmltree::Node::is_element)
            {
                let Some(name) = node.attribute("name") else {
                    continue;
                };
                match node.tag_name().name() {
                    "string" => {
                        strings.entry(name.into()).or_default()[5] = Some(text(node));
                    }
                    "plurals" => {
                        let entries = plurals.entry(name.into()).or_default();
                        for item in node.children().filter(roxmltree::Node::is_element) {
                            let slot = match item.attribute("quantity").unwrap() {
                                "zero" => 0,
                                "one" => 1,
                                "two" => 2,
                                "few" => 3,
                                "many" => 4,
                                "other" => 5,
                                category => panic!("Unknown plural category {category}"),
                            };
                            entries[slot] = Some(text(item));
                        }
                    }
                    _ => {}
                }
            }
        }
        if !matches!(locale.as_str(), "iw" | "in") {
            locales.insert(locale, (strings, plurals));
        }
    }
    let (base, base_plurals) = &locales["en"];
    let mut out = String::from(
        "#[allow(non_upper_case_globals)]\npub mod keys {\nuse super::{Key, PluralKey};\n",
    );
    for (map, ty) in [(base, "Key"), (base_plurals, "PluralKey")] {
        for (i, name) in map.keys().enumerate() {
            writeln!(out, "pub const r#{name}: {ty} = {ty}({i});").unwrap();
        }
    }
    out.push_str("}\nstatic LOCALES: &[(&str, Locale)] = &[\n");
    for (locale, (strings, plurals)) in &locales {
        writeln!(out, "({locale:?}, Locale {{ strings: &[").unwrap();
        for (i, name) in base.keys().enumerate() {
            if let Some(value) = strings.get(name).and_then(|item| item[5].as_ref()) {
                writeln!(out, "({i}, {value:?}),").unwrap();
            }
        }
        out.push_str("], plurals: &[\n");
        for (i, name) in base_plurals.keys().enumerate() {
            if let Some(value) = plurals.get(name) {
                writeln!(out, "({i}, {value:?}),").unwrap();
            }
        }
        out.push_str("] }),\n");
    }
    out.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("translations.rs"),
        out,
    )
    .unwrap();
}

fn text(node: roxmltree::Node<'_, '_>) -> String {
    let text: String = node
        .descendants()
        .filter(roxmltree::Node::is_text)
        .filter_map(|n| n.text())
        .collect();
    unescape(&text)
}

fn unescape(text: &str) -> String {
    let mut chars = text.chars();
    let mut decoded = String::with_capacity(text.len());
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            decoded.push(ch);
            continue;
        }
        let mut next = chars.clone();
        let replacement = match next.next() {
            Some('n') => Some('\n'),
            Some('t') => Some('\t'),
            Some('\\') => Some('\\'),
            Some('u') => {
                let hex = |iter: &mut std::str::Chars<'_>| {
                    (0..4).try_fold(0u16, |n, _| {
                        Some((n << 4) | iter.next()?.to_digit(16)? as u16)
                    })
                };
                hex(&mut next).and_then(|unit| {
                    if (0xd800..=0xdbff).contains(&unit) {
                        if next.next() != Some('\\') || next.next() != Some('u') {
                            return None;
                        }
                        let trail = hex(&mut next)?;
                        if !(0xdc00..=0xdfff).contains(&trail) {
                            return None;
                        }
                        char::from_u32(
                            0x10000 + ((u32::from(unit) - 0xd800) << 10) + u32::from(trail)
                                - 0xdc00,
                        )
                    } else {
                        char::from_u32(unit.into())
                    }
                })
            }
            _ => None,
        };
        if let Some(ch) = replacement {
            decoded.push(ch);
            chars = next;
        } else {
            decoded.push(ch);
        }
    }
    decoded
}

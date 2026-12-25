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

use std::{fs, path::Path};

fn violations(source: &str) -> Vec<(usize, &'static str)> {
    const STYLE: [&str; 7] = [
        "rgb(",
        "rgba(",
        "hsla(",
        "text_size(",
        "font_family(",
        "font_weight(",
        "backdrop_blur(",
    ];
    const LABELS: [&str; 7] = [
        ".child(",
        "Text::new(",
        ".placeholder(",
        "MenuItem::new(",
        ".show_toast(",
        "SectionHeader::new(",
        "Button::new(",
    ];
    let mut findings: Vec<_> = source
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            let line = line.split("//").next().unwrap_or_default();
            let mut found: Vec<_> = STYLE
                .into_iter()
                .filter(|needle| line.contains(needle))
                .collect();
            if line.match_indices("0x").any(|(i, _)| {
                line.as_bytes()[i + 2..]
                    .iter()
                    .filter(|&&c| c != b'_')
                    .take(6)
                    .filter(|c| c.is_ascii_hexdigit())
                    .count()
                    == 6
            }) {
                found.push("hex color");
            }
            found.into_iter().map(move |category| (index + 1, category))
        })
        .collect();
    for sink in LABELS {
        for (start, _) in source.match_indices(sink) {
            let prefix = &source[..start];
            if prefix
                .rsplit('\n')
                .next()
                .is_some_and(|line| line.contains("//"))
            {
                continue;
            }
            let mut arg = source[start + sink.len()..].trim_start();
            if matches!(sink, "SectionHeader::new(" | "Button::new(")
                && let Some((_, rest)) = arg.strip_prefix('"').and_then(|s| s.split_once('"'))
                && let Some(rest) = rest.trim_start().strip_prefix(',')
            {
                arg = rest.trim_start();
            }
            if arg
                .strip_prefix('"')
                .and_then(|s| s.split('"').next())
                .is_some_and(|literal| literal.chars().any(char::is_alphabetic))
            {
                findings.push((
                    prefix.bytes().filter(|&b| b == b'\n').count() + 1,
                    "display text",
                ));
            }
        }
    }
    findings
}

#[test]
fn appearance_and_display_copy_stay_in_the_design_system() {
    fn scan(directory: &Path, failures: &mut Vec<String>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if matches!(
                name,
                "theme"
                    | "components"
                    | "artwork"
                    | "effects.rs"
                    | "artwork.rs"
                    | "palette.rs"
                    | "gallery"
                    | "gallery.rs"
            ) || name.starts_with("icons")
            {
                continue;
            }
            if path.is_dir() {
                scan(&path, failures);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                for (line, category) in violations(&source_of(&path)) {
                    failures.push(format!("{}:{line}: {category}", path.display()));
                }
            }
        }
    }
    let mut failures = Vec::new();
    scan(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path(),
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn rejects_each_planted_style_and_display_text() {
    for (source, category) in [
        ("div().bg(rgb(42))", "rgb("),
        ("div().bg(rgba(42))", "rgba("),
        ("div().bg(hsla(0., 0., 0., 1.))", "hsla("),
        ("let color = 0x12_34_56;", "hex color"),
        ("div().text_size(px(12.))", "text_size("),
        ("div().font_family(family)", "font_family("),
        ("div().font_weight(weight)", "font_weight("),
        ("div().backdrop_blur(px(24.))", "backdrop_blur("),
        (r#"div().child("Hardcoded label")"#, "display text"),
        ("Text::new(\n    \"Hardcoded text\")", "display text"),
        (
            "Button::new(\"internal-id\", \"Hardcoded button\")",
            "display text",
        ),
    ] {
        assert_eq!(violations(source), [(1, category)], "{source}");
    }
    assert!(violations(r#"div().id("internal-id").child(t!(your_library))"#).is_empty());
}

fn source_of(path: &Path) -> String {
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// The lines before the tests that write out a path of the server, as "/album" is one.
fn server_paths(source: &str) -> Vec<usize> {
    // Where the module is another file, the line that names it says nothing of where the code ends.
    let tests = source.match_indices("\n#[cfg(test)]\n").find(|(at, mark)| {
        let module = source[at + mark.len()..].lines().next();
        module.is_some_and(|line| line.contains("mod ") && line.ends_with('{'))
    });
    let code = &source[..tests.map_or(source.len(), |(at, _)| at)];
    code.lines()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.split("//").next().unwrap_or_default();
            line.match_indices("\"/")
                .any(|(at, _)| line[at + 2..].starts_with(|c: char| c.is_ascii_lowercase()))
        })
        .map(|(index, _)| index + 1)
        .collect()
}

/// The parts of the crate a source names, by themselves or in a group, each with its line.
fn parts_used(source: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    for (start, prefix) in source.match_indices("crate::") {
        let written = source[..start].rsplit('\n').next().unwrap_or_default();
        if written.contains("//") {
            continue;
        }
        let (mut depth, mut name) = (0, Some(start + prefix.len()));
        for (at, c) in source
            .char_indices()
            .skip_while(|&(at, _)| at < start + prefix.len())
        {
            if c.is_alphanumeric() || c == '_' {
                continue;
            }
            // Only what stands first in an entry of the outermost group is a part of the crate.
            if let Some(from) = name.take().filter(|_| depth < 2) {
                let part = source[from..at].trim_start();
                if part.is_empty() && c.is_whitespace() {
                    name = Some(from);
                } else if !part.is_empty() {
                    let line = source[..at].bytes().filter(|&b| b == b'\n').count() + 1;
                    found.push((line, part));
                }
            }
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            if depth == 1 && matches!(c, '{' | ',') {
                name = Some(at + 1);
            }
        }
    }
    found
}

/// Every source file under `folder` of src, with its name from there.
fn sources(folder: &str) -> Vec<(String, String)> {
    fn read(directory: &Path, found: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let source = source_of(&path);
                found.push((path.display().to_string(), source));
            }
        }
    }
    let mut found = Vec::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    read(&src.join(folder), &mut found);
    assert!(!found.is_empty(), "nothing in {folder}");
    found
}

#[test]
fn only_the_api_knows_the_servers_paths() {
    let mut failures = Vec::new();
    for (name, source) in ["ui", "platform"].into_iter().flat_map(sources) {
        for line in server_paths(&source) {
            failures.push(format!("{name}:{line}: a path of the server"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn neither_the_api_nor_a_component_reaches_up_to_the_screens() {
    let mut failures = Vec::new();
    for (folder, others) in [("api", ["ui", "components"]), ("components", ["ui", "api"])] {
        for (name, source) in sources(folder) {
            for (line, part) in parts_used(&source) {
                // It says in words what a request failed of.
                let allowed = part == "api" && name.ends_with("states.rs");
                if others.contains(&part) && !allowed {
                    failures.push(format!("{name}:{line}: crate::{part}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn finds_each_planted_path_and_part() {
    assert_eq!(server_paths("client.get(\"/album\", &[])"), [1]);
    assert_eq!(server_paths("let path =\n    \"/player/save\";"), [2]);
    for source in [
        "// asks \"/album\"",
        "format!(\"/{year}\")",
        "open(\"https://simpmusic.org/download\")",
        "work();\n\n#[cfg(test)]\nmod tests {\n    const FILE: &str = \"/home/cover.jpg\";\n}",
    ] {
        assert!(server_paths(source).is_empty(), "{source}");
    }
    for (source, parts) in [
        ("use crate::ui::session;", vec![(1, "ui")]),
        ("fn f() { crate::components::f() }", vec![(1, "components")]),
        (
            "use crate::{\n    models::{ui::A, track::Track},\n    t,\n    api,\n};",
            vec![(2, "models"), (3, "t"), (4, "api")],
        ),
        (
            "use crate::{api::{self, Client}, ui};",
            vec![(1, "api"), (1, "ui")],
        ),
        ("// crate::ui", vec![]),
        ("use super::ui;", vec![]),
    ] {
        assert_eq!(parts_used(source), parts, "{source}");
    }
}

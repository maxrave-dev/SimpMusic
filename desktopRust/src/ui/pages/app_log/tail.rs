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

//! Reading back the files the server's Logger writes: parsing, following and exporting them (AppLogFiles.kt).

use jiff::{Timestamp, ZonedDateTime};
use regex::Regex;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

/// One entry of the log: its head line, and whatever followed it, which is a stack trace.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub id: u64,
    /// In milliseconds since 1970.
    pub time: i64,
    pub level: char,
    pub tag: String,
    pub message: String,
    pub detail: String,
}

impl Line {
    pub fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        query.trim().is_empty()
            || self.tag.to_lowercase().contains(&query)
            || self.message.to_lowercase().contains(&query)
    }

    pub fn render(&self) -> String {
        let (clock, level) = (clock(self.time), self.level);
        let mut text = format!("{clock} {level}/{}: {}", self.tag, self.message);
        if !self.detail.is_empty() {
            text.push('\n');
            text.push_str(&self.detail);
        }
        text
    }
}

pub(super) fn rank(level: char) -> usize {
    "VDIWEA".find(level).unwrap_or_default()
}

/// Follows one rolling log the way `tail -f` follows a file: the first look reads every file of it, later ones only
/// what the live file has gained.
pub(super) struct Tail {
    /// Oldest first; the last one is being written.
    files: Vec<PathBuf>,
    keep: usize,
    /// How far the live file has been read. None before the first look.
    read: Option<u64>,
    next_id: u64,
    pub lines: Vec<Arc<Line>>,
}

impl Tail {
    /// Holds no more than `keep` lines, the newest.
    pub fn new(files: Vec<PathBuf>, keep: usize) -> Self {
        Self {
            files,
            keep,
            read: None,
            next_id: 0,
            lines: Vec::new(),
        }
    }

    /// Whether `lines` are others now.
    pub fn poll(&mut self) -> bool {
        let Some(live) = self.files.last() else {
            return false;
        };
        let size = fs::metadata(live).map_or(0, |file| file.len());
        match self.read {
            Some(read) if size == read => false,
            Some(read) if size > read => {
                let (text, end) = complete_lines(live, read);
                self.read = Some(end);
                if text.is_empty() {
                    return false;
                }
                self.append(&text);
                true
            }
            // The first look, or the live file rolled over and began again from nothing.
            _ => {
                let (live, end) = complete_lines(live, 0);
                let mut text = self.older();
                text.push_str(&live);
                self.read = Some(end);
                self.next_id = 0;
                self.lines.clear();
                self.append(&text);
                true
            }
        }
    }

    fn older(&self) -> String {
        let older = &self.files[..self.files.len() - 1];
        older.iter().filter_map(|file| text_of(file)).collect()
    }

    fn append(&mut self, text: &str) {
        let (leading, lines) = parse(text, self.next_id);
        self.next_id += lines.len() as u64;
        // A look can end between a head line and its stack trace; the rest belongs to the last entry.
        if !leading.is_empty()
            && let Some(last) = self.lines.last_mut()
        {
            let last = Arc::make_mut(last);
            if !last.detail.is_empty() {
                last.detail.push('\n');
            }
            last.detail.push_str(&leading);
        }
        self.lines.extend(lines.into_iter().map(Arc::new));
        let over = self.lines.len().saturating_sub(self.keep);
        self.lines.drain(..over);
    }
}

fn text_of(file: &Path) -> Option<String> {
    let bytes = fs::read(file).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Everything from `from` to the last whole line, and where that ends.
fn complete_lines(file: &Path, from: u64) -> (String, u64) {
    let mut bytes = Vec::new();
    let read = fs::File::open(file).and_then(|mut file| {
        file.seek(SeekFrom::Start(from))?;
        file.read_to_end(&mut bytes)
    });
    let end = bytes.iter().rposition(|&byte| byte == b'\n');
    match end.filter(|_| read.is_ok()) {
        Some(end) => {
            let text = String::from_utf8_lossy(&bytes[..=end]).into_owned();
            (text, from + end as u64 + 1)
        }
        None => (String::new(), from),
    }
}

fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a pattern of the log")
}

// "2026-10-06T07:02:31.802Z I/Tag: message": the writer's own time, then what LogLineFormatter makes.
static HEAD: LazyLock<Regex> = LazyLock::new(|| pattern(r"^(\S+) ([VDIWEA])/([^:]*): (.*)$"));

/// What stands before the first head line, and the entries.
fn parse(text: &str, first_id: u64) -> (String, Vec<Line>) {
    let mut leading = String::new();
    let mut lines: Vec<Line> = Vec::new();
    for raw in text.lines() {
        let head = HEAD.captures(raw).and_then(|head| {
            let time: Timestamp = head[1].parse().ok()?;
            Some(Line {
                id: first_id + lines.len() as u64,
                time: time.as_millisecond(),
                level: head[2].chars().next()?,
                tag: head[3].to_owned(),
                message: head[4].to_owned(),
                detail: String::new(),
            })
        });
        if let Some(line) = head {
            lines.push(line);
        } else if !raw.trim().is_empty() {
            let rest = lines
                .last_mut()
                .map_or(&mut leading, |line| &mut line.detail);
            if !rest.is_empty() {
                rest.push('\n');
            }
            rest.push_str(raw);
        }
    }
    (leading, lines)
}

/// `HH:mm:ss.SSS` for today, with the date before it for anything older.
pub(super) fn clock(time: i64) -> String {
    clock_in(time, &ZonedDateTime::now())
}

fn clock_in(time: i64, now: &ZonedDateTime) -> String {
    let at = Timestamp::from_millisecond(time).unwrap_or_default();
    let at = at.to_zoned_datetime(now.time_zone().clone());
    let clock = format!(
        "{:02}:{:02}:{:02}.{:03}",
        at.hour(),
        at.minute(),
        at.second(),
        at.millisecond()
    );
    if at.date() == now.date() {
        clock
    } else {
        format!("{:02}/{:02} {clock}", at.day(), at.month())
    }
}

/// Cookies, tokens and what else signs somebody in never leave the computer with an export, though the files on it
/// are the app's own. Patterns, not a parser: a line of a log has no grammar.
static SECRETS: LazyLock<[(Regex, &str); 7]> = LazyLock::new(|| {
    [
        (
            pattern(r"(?i)\b(authorization|cookie|set-cookie)(\s*[:=]\s*)[^\r\n]+"),
            "${1}${2}[redacted]",
        ),
        (
            pattern(
                r#"\b(SAPISID|APISID|HSID|SSID|SID|SIDCC|LOGIN_INFO|sp_dc|sp_key|__Secure-[\w-]+)=[^;\s&"']+"#,
            ),
            "${1}=[redacted]",
        ),
        (
            pattern(
                r#"(?i)([?&](?:key|token|access_token|refresh_token|api_key|sig|signature)=)[^&\s"']+"#,
            ),
            "${1}[redacted]",
        ),
        (pattern(r"(?i)\b(bearer\s+)[\w.~+/=-]+"), "${1}[redacted]"),
        // Keys of AI providers: OpenAI, OpenRouter, Anthropic and most routers like them begin with sk-.
        (pattern(r"\bsk-[\w-]{16,}"), "sk-[redacted]"),
        // Rows of a Netscape cookie file: domain, flag, path, secure, expiry, name, value, a tab between two.
        (
            pattern(r"((?:TRUE|FALSE)\t\d+\t[^\t\r\n]+\t)[^\t\r\n]+"),
            "${1}[redacted]",
        ),
        // A googlevideo link carries the listener's address, as ip=… or as an /ip/… part of its path.
        (pattern(r"(?i)([?&/]ip[=/])[0-9a-f:.]+"), "${1}[redacted]"),
    ]
});

fn redacted(text: String) -> String {
    SECRETS.iter().fold(text, |text, (secret, instead)| {
        secret.replace_all(&text, *instead).into_owned()
    })
}

/// Every file of both logs, oldest first, as one text without its secrets.
pub(super) fn export(app: &[PathBuf], error: &[PathBuf], version: &str, os: &str) -> String {
    let mut text = format!("SimpMusic {version} · {os}\n");
    for (name, files) in [("app", app), ("error", error)] {
        text.push_str(&format!("\n===== {name}.log =====\n"));
        text.extend(files.iter().filter_map(|file| text_of(file)));
    }
    redacted(text)
}

/// `simpmusic-log-20261223-160501.txt`
pub(super) fn export_name(now: &ZonedDateTime) -> String {
    format!(
        "simpmusic-log-{:04}{:02}{:02}-{:02}{:02}{:02}.txt",
        now.year(),
        now.month(),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}

#[cfg(test)]
mod tests {
    use super::{Line, Tail, clock_in, export, export_name, parse, rank, redacted};
    use jiff::{
        civil::date,
        tz::{TimeZone, offset},
    };
    use std::{fs, io::Write, path::PathBuf, sync::Arc};

    const RESTORED: &str = "2026-10-06T07:02:31.802Z I/Player: Restored: 12 songs\n";
    const FAILED: &str = "2026-10-06T07:02:33.004Z E/Stream: HTTP 403\n";
    const TRACE: &str = "java.io.IOException: refused\n\tat Stream.open(Stream.kt:12)\n";

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("simpmusic-log-{name}-{}", std::process::id()));
        fs::remove_dir_all(&folder).ok();
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn told(lines: &[Arc<Line>]) -> Vec<(char, &str)> {
        let line = |line: &Arc<Line>| (line.level, Arc::as_ptr(line));
        lines
            .iter()
            .map(|it| (line(it).0, it.message.as_str()))
            .collect()
    }

    #[test]
    fn a_head_line_takes_what_follows_it() {
        let text = format!("\tat Before.kt:1\n{RESTORED}{FAILED}{TRACE}\nnot a head I/x: y\n");
        let (leading, lines) = parse(&text, 7);
        assert_eq!(leading, "\tat Before.kt:1");
        let [restored, failed] = &lines[..] else {
            panic!("{lines:?}")
        };
        assert_eq!((restored.id, restored.time), (7, 1_791_270_151_802));
        assert_eq!(
            (&*restored.tag, &*restored.message),
            ("Player", "Restored: 12 songs")
        );
        assert_eq!((failed.id, failed.level), (8, 'E'));
        assert_eq!(
            failed.detail,
            "java.io.IOException: refused\n\tat Stream.open(Stream.kt:12)\nnot a head I/x: y"
        );
        // A time that is none makes no head line.
        assert!(parse("yesterday I/Player: Restored\n", 0).1.is_empty());
    }

    #[test]
    fn a_line_is_found_by_its_tag_or_its_message() {
        let line = parse(FAILED, 0).1.remove(0);
        assert!(line.matches("") && line.matches("  ") && line.matches("STREAM"));
        assert!(line.matches("http 403") && !line.matches("player"));
        assert!(rank('I') < rank('W') && rank('W') < rank('E') && rank('E') < rank('A'));
        assert!(line.render().ends_with(" E/Stream: HTTP 403"));
    }

    #[test]
    fn a_log_is_followed_as_it_grows_and_rolls_over() {
        let folder = folder("tail");
        let (older, live) = (folder.join("app-1.log"), folder.join("app.log"));
        fs::write(&older, RESTORED).unwrap();
        let mut tail = Tail::new(
            vec![folder.join("app-2.log"), older.clone(), live.clone()],
            3,
        );
        assert!(tail.poll());
        assert_eq!(told(&tail.lines), [('I', "Restored: 12 songs")]);
        assert!(!tail.poll(), "nothing was added");

        let mut file = fs::File::create(&live).unwrap();
        file.write_all(FAILED.as_bytes()).unwrap();
        file.write_all(b"java.io.IOException: ref").unwrap();
        assert!(tail.poll());
        // Half a line waits for its end, and then belongs to the entry before it.
        assert_eq!(tail.lines[1].detail, "");
        file.write_all(b"used\n").unwrap();
        assert!(tail.poll());
        assert_eq!(tail.lines[1].detail, "java.io.IOException: refused");
        file.write_all(RESTORED.repeat(2).as_bytes()).unwrap();
        assert!(tail.poll());
        // Three are kept, and each keeps the name it was given.
        assert_eq!(told(&tail.lines)[0], ('E', "HTTP 403"));
        assert_eq!(
            tail.lines.iter().map(|line| line.id).collect::<Vec<_>>(),
            [1, 2, 3]
        );

        fs::rename(&live, &older).unwrap();
        fs::write(&live, FAILED).unwrap();
        assert!(tail.poll());
        let kept = told(&tail.lines);
        assert_eq!(kept.last(), Some(&('E', "HTTP 403")));
        assert_eq!(kept.len(), 3);
        fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn an_export_leaves_no_secret_in() {
        for (line, expected) in [
            ("Cookie: SID=abc; HSID=def", "Cookie: [redacted]"),
            ("authorization=SAPISIDHASH 1_a", "authorization=[redacted]"),
            ("got SAPISID=abc/def; next", "got SAPISID=[redacted]; next"),
            (
                "__Secure-3PSID=g.a000 sp_dc=AQ",
                "__Secure-3PSID=[redacted] sp_dc=[redacted]",
            ),
            (
                "GET /x?a=1&token=abc&b=2",
                "GET /x?a=1&token=[redacted]&b=2",
            ),
            ("/api?KEY=abc\"", "/api?KEY=[redacted]\""),
            ("sent Bearer ya29.a0-b_c~d+e/f=", "sent Bearer [redacted]"),
            ("key sk-or-v1-0123456789abcdef!", "key sk-[redacted]!"),
            (
                ".youtube.com\tTRUE\t/\tTRUE\t1790000000\tPREF\ttz=Asia",
                ".youtube.com\tTRUE\t/\tTRUE\t1790000000\tPREF\t[redacted]",
            ),
            (
                "https://r1.googlevideo.com/videoplayback?ip=203.0.113.7&itag=251",
                "https://r1.googlevideo.com/videoplayback?ip=[redacted]&itag=251",
            ),
            (
                "/videoplayback/ip/2001:db8::1/itag/251",
                "/videoplayback/ip/[redacted]/itag/251",
            ),
            // What is no secret stays as it was written.
            (
                "Restored: 12 songs, task-1 skipped",
                "Restored: 12 songs, task-1 skipped",
            ),
        ] {
            assert_eq!(redacted(line.to_owned()), expected);
        }
    }

    #[test]
    fn an_export_holds_both_logs_oldest_first() {
        let folder = folder("export");
        let file = |name: &str, text: &str| {
            let path = folder.join(name);
            fs::write(&path, text).unwrap();
            path
        };
        let app = [
            folder.join("app-2.log"),
            file("app-1.log", RESTORED),
            file("app.log", "Cookie: SID=abc\n"),
        ];
        let error = [file("error.log", FAILED)];
        assert_eq!(
            export(&app, &error, "2.9.0", "Mac OS X"),
            format!(
                "SimpMusic 2.9.0 · Mac OS X\n\n===== app.log =====\n{RESTORED}Cookie: [redacted]\n\n===== error.log =====\n{FAILED}"
            )
        );
        let now = date(2026, 1, 2)
            .at(3, 4, 5, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap();
        assert_eq!(export_name(&now), "simpmusic-log-20260102-030405.txt");
        fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn an_older_line_carries_its_day() {
        let zone = TimeZone::fixed(offset(7));
        let now = date(2026, 10, 6)
            .at(23, 0, 0, 0)
            .to_zoned_datetime(zone)
            .unwrap();
        // 07:02:31.802 in Greenwich, and a day before that.
        assert_eq!(clock_in(1_791_270_151_802, &now), "14:02:31.802");
        assert_eq!(clock_in(1_791_183_751_802, &now), "05/10 14:02:31.802");
    }
}

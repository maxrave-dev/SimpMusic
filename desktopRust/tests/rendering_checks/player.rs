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

//! Now Playing beside the app: the panel in the Classic style, the queue and the player's sheets.

mod sheets;

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, player_data, timeline},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt, TestWindowExt},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    models::now_playing::Rating,
    ui::{
        nav::{self, Route},
        pages,
        player::{self, NowPlaying, classic},
    },
};
use std::{
    ops::Range,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

// The panel is 852 high in it.
const WIDE: (u32, u32) = (1500, 924);

pub fn run() -> Result<()> {
    panel()?;
    looks()?;
    turning()?;
    crossfade()?;
    sheets::queue()?;
    sheets::queue_kinds()?;
    sheets::queue_wheel()?;
    sheets::queue_quick_drop()?;
    sheets::queue_drop()?;
    sheets::sheets()?;
    sheets::comments()
}

/// What the server knows of the queue and of the songs in it.
#[derive(Default)]
struct Server {
    port: OnceLock<u16>,
    /// The queue and the revision it is at.
    queue: Mutex<(u64, Vec<Value>)>,
    /// How often it was asked how loud the song is.
    measured: AtomicUsize,
}

impl Server {
    fn picture(&self, index: usize) -> String {
        artwork(self.port.get().copied().unwrap_or_default(), index)
    }

    fn fill(&self, songs: Range<usize>) {
        let songs = songs.map(|index| {
            json!({
                "videoId": song(index), "title": format!("Song number {index}"),
                "rowId": index + 1, "queueSource": "CONTEXT",
                "artists": [{ "id": format!("UC{index}"), "name": format!("Artist {}", index % 7) }],
                "isAvailable": true, "isExplicit": index % 5 == 0,
                "thumbnails": [{ "url": self.picture(index), "width": 544, "height": 544 }],
            })
        });
        let songs = songs.collect();
        let mut queue = self.queue.lock().unwrap();
        *queue = (queue.0 + 1, songs);
    }

    /// Those rows are of another kind now: added by the user, or recommended.
    fn mark(&self, rows: Range<usize>, source: &str) {
        let mut queue = self.queue.lock().unwrap();
        for row in &mut queue.1[rows] {
            row["queueSource"] = json!(source);
        }
        queue.0 += 1;
    }

    fn answer(&self, path: &str, body: &Value) -> Option<(&'static str, Value)> {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let answer = match route {
            "/queue" => {
                let queue = self.queue.lock().unwrap();
                json!({ "revision": queue.0, "tracks": queue.1 })
            }
            "/queue/move" => {
                let mut queue = self.queue.lock().unwrap();
                let from = queue.1.iter().position(|row| row["rowId"] == body["rowId"]);
                let after = queue
                    .1
                    .iter()
                    .position(|row| row["rowId"] == body["afterRowId"]);
                let (Some(from), Some(after)) = (from, after) else {
                    return Some(("409 Conflict", json!({ "error": "The queue has changed" })));
                };
                let song = queue.1.remove(from);
                queue.1.insert(after + usize::from(after < from), song);
                queue.0 += 1;
                json!({ "ok": true })
            }
            // Being measured, then there for a minute and a half of it, then whole.
            "/player/levels" => {
                let seconds = [0, 90].get(self.measured.fetch_add(1, Ordering::Relaxed));
                json!([90, 60, 100, 45, 70].repeat(40 * seconds.unwrap_or(&300)))
            }
            "/song/info" => json!({
                "author": "The Weeknd", "authorId": "UCweeknd", "authorThumbnail": self.picture(3),
                "description": "The title track, from the album of the same name.\n0:42 the first chorus\n\
                    https://example.com/after-hours\nWritten and recorded over one long winter.\nThanks to everyone.",
                "subscribers": "34.5M subscribers", "viewCount": 1_234_567, "uploadDate": "Mar 20, 2020",
                "like": 98_765, "dislike": 1_234,
            }),
            "/song/youtube-rating" if body.is_null() => json!({ "rating": "INDIFFERENT" }),
            "/song/youtube-rating" => json!({ "status": 200 }),
            "/song/details" => json!({
                "album": "After Hours", "genres": null, "extractSource": "PipePipe · local",
                "format": { "itag": 774, "mimeType": "audio/webm", "codecs": "opus", "bitrate": 256_000, "bpm": 171,
                    "musicKey": "F", "keyScale": "MINOR" },
            }),
            "/song/genres" => json!([
                { "label": "R&B", "radioId": "RDATGrnbE" }, { "label": "Synth-pop", "radioId": "RDATGsynE" },
                { "label": "Dance & electronic", "radioId": null },
            ]),
            "/comments" => json!({ "page": {
                "header": { "count": "24K", "createParams": "write here", "placeholder": "Add a comment…",
                    "userAvatar": self.picture(5) },
                "comments": (0..14).map(|index| self.comment(index)).collect::<Vec<_>>(),
                "nextToken": "page two", "nextLabel": null,
            } }),
            "/comments/page" if query.contains("replies") => json!({
                "header": null, "nextLabel": "Show more replies",
                "nextToken": (!query.contains("more")).then_some("replies, more"),
                "comments": (30..32).map(|index| self.comment(if query.contains("more") { index + 2 } else { index }))
                    .collect::<Vec<_>>(),
            }),
            "/comments/page" => json!({
                "header": null, "nextToken": null, "nextLabel": null,
                "comments": (14..20).map(|index| self.comment(index)).collect::<Vec<_>>(),
            }),
            "/comments/post" => json!({ "comment": self.comment(40) }),
            _ => return None,
        };
        Some(("200 OK", answer))
    }

    fn comment(&self, index: usize) -> Value {
        let text = match index {
            0 => "That drop at 1:05 is unreal, and the bridge after it even more so.",
            1 => {
                "I have listened to this every single day since it came out and I still find something new in it: the \
                bass under the second verse, the breath before the last chorus, the way the whole thing falls apart and \
                comes back. Nobody else could have written it. Nobody. See you all here again next year, and the year \
                after that, and every one after it until they take the internet away from us."
            }
            40 => "First!",
            _ => "Still the best one.",
        };
        let replies = index < 2;
        json!({
            "id": format!("c{index}"), "author": "@nightlistener", "authorAvatar": self.picture(index),
            "isVerified": index == 0, "text": text, "publishedTime": "2 days ago", "likeCount": "41",
            "likeCountLiked": "42", "likeState": "NONE", "isHearted": index == 1,
            "repliesLabel": replies.then_some("4 replies"), "repliesToken": replies.then_some("replies"),
            "likeAction": "like it", "unlikeAction": "unlike it", "dislikeAction": "dislike it",
            "undislikeAction": "undislike it", "replyParams": "reply here", "replyPlaceholder": "Add a reply…",
        })
    }
}

fn song(index: usize) -> String {
    format!("song{index:03}")
}

struct Stage {
    screen: Screen,
    server: Arc<Server>,
    fixture: Arc<Fixture>,
    port: u16,
    size: (u32, u32),
}

impl Stage {
    /// A window with song `playing` of `songs` in the capsule, and a listener who is signed in.
    fn new(size: (u32, u32), songs: Range<usize>, playing: usize) -> Result<Self> {
        let server = Arc::new(Server::default());
        let answers = server.clone();
        let (screen, fixture, port) =
            Screen::serving("player", size, move |path, body| answers.answer(path, body))?;
        server.port.set(port).unwrap();
        server.fill(songs);
        let mut stage = Self {
            screen,
            server,
            fixture,
            port,
            size,
        };
        stage.session(json!({}));
        stage.queue(playing);
        stage.play(playing, |_| {});
        stage.screen.event(timeline(54_000, false));
        stage.settle()?;
        Ok(stage)
    }

    fn event(&self, base: Value, change: Value) {
        let mut event = base;
        for (key, value) in change.as_object().unwrap() {
            event[key] = value.clone();
        }
        self.screen.event(serde_json::from_value(event).unwrap());
    }

    fn play(&self, index: usize, change: impl FnOnce(&mut Value)) {
        let mut player = player_data(self.port, true);
        player["videoId"] = json!(song(index));
        player["title"] = json!(format!("Song number {index}"));
        player["artists"] = json!([format!("Artist {}", index % 7)]);
        player["artworkUrl"] = json!(self.server.picture(index));
        player["isLiked"] = json!(false);
        change(&mut player);
        self.screen.event(serde_json::from_value(player).unwrap());
    }

    /// The server's queue has changed, and the player is at `index` of it.
    fn queue(&self, index: usize) {
        self.queue_with(index, json!({}));
    }

    fn queue_with(&self, index: usize, change: Value) {
        let (revision, row_id) = {
            let queue = self.server.queue.lock().unwrap();
            (queue.0, queue.1.get(index).map(|row| row["rowId"].clone()))
        };
        let queue = json!({
            "type": "queue", "revision": revision, "index": index, "name": "Late-night mix", "isRadio": false,
            "isEndless": false, "canLoadMore": true, "isLoadingMore": false,
            "playingRowId": row_id, "undoCount": 0, "fromQueue": false,
        });
        self.event(queue, change);
    }

    fn session(&self, change: Value) {
        let session = json!({
            "type": "now-playing", "style": "SPOTIFY", "signedIn": true, "showVideo": false, "isRemote": false,
            "remoteName": null,
        });
        self.event(session, change);
    }

    fn settle(&mut self) -> Result<()> {
        for _ in 0..4 {
            self.screen.draw()?;
            self.screen.app.advance_clock(Duration::from_millis(500));
        }
        self.screen.draw()
    }

    fn capture(&mut self, name: &str) -> Result<()> {
        self.settle()?;
        self.screen.capture(name, self.size)
    }

    fn open(&mut self) -> Result<()> {
        self.screen.update(|_, cx| player::open_panel(cx))?;
        self.screen.shown("artist-card")?;
        self.settle()
    }

    fn bounds(&mut self, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
        let id = id.into();
        let bounds = self.screen.bounds(id.clone())?;
        bounds.ok_or_else(|| anyhow::anyhow!("{id:?} is not drawn"))
    }

    fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} gone"), |s| {
            Ok(s.bounds(id.clone())?.is_none())
        })
    }

    fn sent(&mut self, route: &str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} {body}"), |_| {
            Ok(fixture.body(route).as_ref() == Some(&body))
        })
    }

    /// Down and up at a place rather than on an element.
    fn press(&mut self, at: Point<Pixels>) -> Result<()> {
        self.screen.update(|w, cx| {
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })
    }

    fn drag(&mut self, to: Point<Pixels>) -> Result<()> {
        self.screen
            .update(|w, cx| w.pointer_move(to, Some(MouseButton::Left), cx))?;
        self.screen.draw()
    }

    fn pixel(&mut self, at: Point<Pixels>) -> Result<[u8; 3]> {
        self.screen.draw()?;
        let image = self.screen.app.capture_screenshot(self.screen.view)?;
        let [r, g, b, _] = image
            .get_pixel(f32::from(at.x) as u32, f32::from(at.y) as u32)
            .0;
        Ok([r, g, b])
    }

    fn scroll(&mut self, at: Point<Pixels>, by: f32) -> Result<()> {
        scroll(&mut self.screen, at, by)
    }

    /// Scrolls what is under `at` until all of `id` shows between `top` and `bottom`.
    fn reach(
        &mut self,
        id: impl Into<ElementId>,
        at: Point<Pixels>,
        shown: Range<f32>,
    ) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} in view"), |s| {
            let Some(bounds) = s.bounds(id.clone())? else {
                return Ok(false);
            };
            let (top, bottom) = (f32::from(bounds.top()), f32::from(bounds.bottom()));
            let by = (shown.start - top).max(0.) - (bottom - shown.end).max(0.);
            if by != 0. {
                scroll(s, at, by)?;
            }
            Ok(by == 0.)
        })
    }

    /// Two fingers over `at`, moved by `by` and held still before they are lifted.
    fn swipe(&mut self, at: Point<Pixels>, by: f32) -> Result<()> {
        use TouchPhase::{Ended, Moved, Started};
        for (touch_phase, x) in [
            (Started, 0.),
            (Moved, by / 2.),
            (Moved, by / 2.),
            (Ended, 0.),
        ] {
            if matches!(touch_phase, Ended) {
                self.screen.app.advance_clock(Duration::from_millis(300));
            }
            self.screen.update(|w, cx| {
                let event = ScrollEvent {
                    position: at,
                    delta: ScrollDelta::Pixels(point(px(x), px(0.))),
                    touch_phase,
                    ..Default::default()
                };
                w.dispatch_event(PlatformInput::Scroll(event), cx);
            })?;
            self.screen.draw()?;
        }
        Ok(())
    }
}

fn scroll(screen: &mut Screen, position: Point<Pixels>, by: f32) -> Result<()> {
    screen.update(|w, cx| {
        let event = ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(by))),
            ..Default::default()
        };
        w.dispatch_event(PlatformInput::Scroll(event), cx);
    })?;
    screen.draw()
}

/// The agent's mark stands beside the buttons of every style, and opens its chat over the page.
pub fn agent_marks() -> Result<()> {
    for (style, button) in [
        ("SPOTIFY", "player-agent"),
        ("M3_EXPRESSIVE", "expressive-agent"),
        ("APPLE_MUSIC", "apple-agent"),
        ("SOUNDCLOUD", "cloud-agent"),
    ] {
        let mut stage = Stage::new(WIDE, 0..30, 4)?;
        stage.session(json!({ "style": style }));
        stage
            .screen
            .event(super::agent::chat(json!({ "mood": "done" })));
        stage.screen.update(|_, cx| player::open_panel(cx))?;
        stage.screen.shown(button)?;
        stage.capture(&format!("agent-{}", style.to_lowercase()))?;
        stage.screen.click(button)?;
        stage.settle()?;
        let open = stage.screen.update(|_, cx| nav::current(cx))?;
        ensure!(open == Route::Home, "{style}: the mark opens {open:?}");
        // About the song that plays, over the player it was opened from.
        stage.screen.shown("agent-sheet")?;
        stage.screen.shown("agent-about-song")?;
        stage.capture(&format!("agent-{}-sheet", style.to_lowercase()))?;
    }
    // In the narrowest window none of the buttons in its row lies over another, wherever the music plays.
    let mut stage = Stage::new((750, 924), 0..30, 4)?;
    stage.screen.event(super::agent::chat(json!({})));
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    for (is_remote, picture) in [(false, "agent-narrow"), (true, "agent-narrow-remote")] {
        stage.session(json!({ "isRemote": is_remote, "remoteName": is_remote.then_some("Living room speaker") }));
        stage.screen.shown("player-agent")?;
        stage.capture(picture)?;
        let mut end = px(0.);
        for id in [
            "player-info",
            "player-output",
            "player-comments",
            "player-agent",
            "player-playlist",
            "player-queue",
        ] {
            let center = stage.bounds(id)?.center().x;
            ensure!(center - px(12.) >= end, "{id} lies over the one before it");
            end = center + px(12.);
        }
    }
    Ok(())
}

/// The panel comes out of the window's edge, and the capsule stays in the middle of what is left.
fn panel() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 4)?;
    stage.screen.centered_capsule(1500.)?;

    // The capsule's controls are their own: neither one that is off nor one that works opens the panel.
    for id in ["previous", "play-pause", "like"] {
        stage.screen.click(id)?;
        stage.screen.draw()?;
    }
    let seek = stage.bounds("player-seek")?;
    stage.press(seek.center())?;
    // The song changes under a hand that is then let go over the rest of the capsule.
    stage.screen.update(|w, cx| {
        w.pointer_down(seek.center(), MouseButton::Left, cx);
    })?;
    stage.play(5, |_| {});
    stage.screen.draw()?;
    let up = seek.center() - point(px(0.), px(20.));
    stage
        .screen
        .update(|w, cx| w.pointer_up(up, MouseButton::Left, cx))?;
    stage.play(4, |_| {});
    stage.settle()?;
    ensure!(
        ["/player/play-pause", "/player/like", "/player/seek"]
            .iter()
            .all(|route| stage.fixture.count(route) == 1),
        "the capsule's own buttons were not heard"
    );
    ensure!(
        stage.screen.bounds("now-playing-panel")?.is_none(),
        "a control of the capsule opened the panel"
    );

    // Between the volume and the way out there is nothing to press but the capsule.
    let capsule = stage.bounds("player-capsule")?;
    stage.press(point(capsule.left() + px(6.), capsule.center().y))?;
    let mut widths = vec![0.];
    for frame in 0..90 {
        stage.screen.draw()?;
        let panel = stage.screen.bounds("now-playing-panel")?;
        let panel = panel.map_or(0., |panel| f32::from(panel.size.width));
        let middle = f32::from(stage.bounds("player-capsule")?.center().x);
        ensure!(
            (middle - (1500. - panel) / 2.).abs() <= 1.,
            "frame {frame}: the capsule is at {middle} beside a panel of {panel}"
        );
        widths.push(panel);
    }
    ensure!(
        widths.iter().any(|&width| width > 40. && width < 440.)
            && widths.is_sorted()
            && widths.last() == Some(&489.),
        "the panel did not grow to its width: {widths:?}"
    );
    stage.screen.shown("artist-card")?;
    stage.capture("classic-square")?;
    // Everything of the first screen ends just over the fold, the panel standing under the 64 of the bar.
    let bottom = f32::from(stage.bounds("player-queue")?.bottom());
    ensure!(
        (874. ..902.).contains(&bottom),
        "the row of buttons ends at {bottom}"
    );
    stage.screen.wait("nothing left to draw", |s| {
        s.app.advance_clock(Duration::from_millis(400));
        Ok(s.paced_draw()? == 0)
    })?;

    stage.screen.click("player-dismiss")?;
    stage.gone("now-playing-panel")?;
    stage.screen.centered_capsule(1500.)?;
    stage
        .screen
        .update(|w, cx| w.hover("artwork-control", cx))?;
    stage.screen.click("fullscreen-lyrics")?;
    stage.screen.shown("fullscreen-lyrics-close")?;
    stage.screen.click("fullscreen-lyrics-close")?;
    stage.gone("fullscreen-lyrics-close")?;
    stage.screen.shown("now-playing-panel")?;

    stage.settle()?;
    stage.screen.click("player-youtube-like")?;
    stage.sent(
        "/song/youtube-rating",
        json!({ "videoId": song(4), "rating": "LIKE" }),
    )?;
    stage.screen.wait("the rating taken", |s| {
        s.update(|_, cx| {
            let now = player::state(cx);
            let now = now.read(cx);
            !now.is_rating() && now.rating == Rating::Like
        })
    })?;
    stage.screen.click("player-like")?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the app's own like", |_| {
        Ok(fixture.count("/player/like") == 2)
    })?;

    // A video has the window to itself, and the panel is closed when it is left.
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |_, _, cx| Some(cx.new(|_| Blank).into()));
        nav::open(Route::Fullscreen, cx);
    })?;
    stage.gone("now-playing-panel")?;
    stage.gone("player-capsule")?;
    stage.screen.update(|_, cx| nav::back(cx))?;
    stage.screen.centered_capsule(1500.)?;
    ensure!(
        !stage.screen.update(|_, cx| player::is_open(cx))?,
        "the panel came back after a video"
    );
    println!("The panel opens and closes with the capsule centered beside it");
    Ok(())
}

struct Blank;
impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Classic in the shapes a song and a window can have.
fn looks() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 1)?;
    stage.play(1, |player| {
        player["title"] =
            json!("Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa rất dài");
        player["artists"] = json!([
            "HIEUTHUHAI",
            "Rhyder",
            "Dương Domic",
            "Pháp Kiều",
            "Negav",
            "Hurrykng"
        ]);
        player["isVideo"] = json!(true);
    });
    stage.open()?;
    stage.capture("classic-long-title-wide-cover")?;
    let title = stage.bounds("player-artist")?;
    let button = stage.bounds("player-youtube-like")?;
    ensure!(
        title.right() <= button.left(),
        "the artists {title:?} run under the button {button:?}"
    );

    stage
        .session(json!({ "isRemote": true, "remoteName": "Living room speaker with a long name" }));
    stage
        .screen
        .event(appearance("LIGHT", "en", "DEFAULT", true, false));
    stage.capture("classic-light-remote")?;
    let page = stage.pixel(point(px(200.), px(296.)))?;
    let panel = stage.pixel(point(px(1300.), px(910.)))?;
    ensure!(
        page.iter().all(|&channel| channel > 200) && panel.iter().all(|&channel| channel < 90),
        "in the light theme the sidebar is {page:?} and the panel {panel:?}"
    );
    let foot = stage.bounds("player-queue")?.center();
    stage.scroll(foot, -2000.)?;
    stage.capture("classic-cards")?;
    let card = stage.bounds("about-card")?;
    ensure!(
        card.top() > px(64.) && card.bottom() <= px(916.),
        "the cards do not scroll into view: {card:?}"
    );
    stage.scroll(foot, 2000.)?;

    stage.session(json!({}));
    stage
        .screen
        .event(appearance("DARK", "he", "LARGE", false, false));
    stage.capture("classic-hebrew")?;
    let panel = stage.bounds("now-playing-panel")?;
    let (heart, title) = (stage.bounds("player-like")?, stage.bounds("player-artist")?);
    let (info, queue) = (stage.bounds("player-info")?, stage.bounds("player-queue")?);
    ensure!(
        panel.left() == px(0.) && heart.right() <= title.left() && info.right() < queue.left(),
        "the panel at {panel:?} is not mirrored, or its row of buttons is"
    );

    let mut small = Stage::new((1000, 700), 0..30, 2)?;
    small.open()?;
    small.capture("classic-1000x700")?;
    let capsule = small.bounds("player-capsule")?;
    let play = small.bounds("play-pause")?;
    ensure!(
        capsule.right() <= px(1000. - 314.) && play.size.width == play.size.height,
        "the capsule is {capsule:?} beside the panel, and its button {play:?}"
    );
    println!(
        "Classic drawn for a long title, a video, a light app, right to left and a small window"
    );
    Ok(())
}

/// The covers follow the song, and only fingers on them change it.
fn turning() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..200, 60)?;
    stage.open()?;
    // The middle of the cover, as classic-square.png shows it.
    let middle = point(stage.bounds("classic-player")?.center().x, px(405.));
    // The pictures come in three kinds, each with a colour of its own on top.
    let kind = |stage: &mut Stage| -> Result<usize> {
        let color = stage.pixel(middle)?;
        Ok((0..3).max_by_key(|&channel| color[channel]).unwrap())
    };
    let sent = |stage: &Stage| {
        ["/player/next", "/player/skip-to-previous", "/queue/play"]
            .map(|route| stage.fixture.count(route))
    };
    ensure!(kind(&mut stage)? == 60 % 3, "the cover is not the song's");
    stage.swipe(middle, -180.)?;
    stage.screen.capture("classic-turning", WIDE)?;
    stage.settle()?;
    ensure!(
        sent(&stage) == [0; 3] && kind(&mut stage)? == 60 % 3,
        "a page that was turned back changed the song"
    );
    stage.swipe(middle, -300.)?;
    stage.settle()?;
    ensure!(sent(&stage) == [1, 0, 0], "sent {:?}", sent(&stage));
    stage.play(61, |_| {});
    stage.queue(61);
    stage.settle()?;
    ensure!(
        kind(&mut stage)? == 61 % 3,
        "the next cover is not the next song's"
    );
    stage.swipe(middle, 300.)?;
    stage.settle()?;
    ensure!(sent(&stage) == [1, 1, 0], "sent {:?}", sent(&stage));
    stage.play(60, |_| {});
    stage.queue(60);
    stage.settle()?;

    // A radio drops what it has played off the front: the song stays, its place moves, and nobody has turned anything.
    stage.server.fill(47..200);
    stage.queue(13);
    stage.settle()?;
    ensure!(
        kind(&mut stage)? == 60 % 3,
        "the cover changed with the trim"
    );
    // Another song from far away in the queue, of the player's own choosing.
    stage.play(121, |_| {});
    stage.queue(74);
    stage.settle()?;
    ensure!(
        kind(&mut stage)? == 121 % 3,
        "the cover did not follow the song"
    );
    stage.play(121, |player| player["repeat"] = json!("one"));
    stage.settle()?;
    stage.swipe(middle, -300.)?;
    stage.settle()?;
    ensure!(
        sent(&stage) == [1, 1, 0],
        "the pager asked for a song nobody turned to: {:?}",
        sent(&stage)
    );
    println!("The covers follow the queue and change the song only by hand");
    Ok(())
}

struct Controls {
    now: Entity<NowPlaying>,
    _time: Subscription,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(40.))
            .w(px(520.))
            .child(classic::track_row(&self.now, cx))
            .child(classic::playback(&self.now, 440., cx))
    }
}

/// The effects of a crossfade run while there is one, and only then.
fn crossfade() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 4)?;
    // The seek bar and the transport of the style are the full-screen page's.
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |route, _, cx| {
            (*route == Route::Search).then(|| {
                cx.new(|cx| {
                    let now = player::state(cx);
                    Controls {
                        _time: player::follow_time(&now, cx),
                        now,
                    }
                })
                .into()
            })
        });
        nav::open(Route::Search, cx);
    })?;
    stage.open()?;
    let still = |stage: &mut Stage| {
        stage.screen.wait("nothing left to draw", |s| {
            s.app.advance_clock(Duration::from_millis(400));
            Ok(s.paced_draw()? == 0)
        })
    };
    stage.screen.event(timeline(196_000, false));
    stage.capture("playback")?;
    still(&mut stage)?;

    stage.play(4, |player| player["isCrossfading"] = json!(true));
    stage.screen.draw()?;
    // The next song takes over in the middle of the fade, and the bar runs back to its beginning.
    stage.play(5, |player| player["isCrossfading"] = json!(true));
    stage.queue(5);
    stage.screen.event(timeline(4_000, false));
    stage.screen.draw()?;
    let slider = stage.bounds("player-slider")?;
    let lit = |stage: &mut Stage, at: f32| -> Result<bool> {
        let place = point(slider.left() + slider.size.width * at, slider.center().y);
        Ok(stage.pixel(place)?.iter().all(|&channel| channel > 180))
    };
    ensure!(
        lit(&mut stage, 0.6)?,
        "the bar of the outgoing song is gone at once"
    );
    for (frame, name) in ["crossfade-1", "crossfade-2", "crossfade-3"]
        .into_iter()
        .enumerate()
    {
        stage
            .screen
            .app
            .advance_clock(Duration::from_millis(250 + 150 * frame as u64));
        ensure!(
            stage.screen.paced_draw()? > 0,
            "the crossfade stands still in {name}"
        );
        stage.screen.capture(name, WIDE)?;
    }
    stage.settle()?;
    ensure!(
        !lit(&mut stage, 0.6)? && stage.screen.paced_draw()? > 0,
        "the bar never came back, or the light stopped before the crossfade did"
    );
    stage.play(5, |_| {});
    still(&mut stage)?;
    stage.capture("crossfade-over")?;
    println!("A crossfade is drawn while it lasts");
    Ok(())
}

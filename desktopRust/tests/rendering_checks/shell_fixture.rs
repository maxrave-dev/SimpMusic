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

use serde_json::{Value, json};
use simpmusic_desktop::{
    api::{Inbox, Message},
    models::player::Event,
};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

type Answer = Box<dyn Fn(&str, &Value) -> Option<(&'static str, Value)> + Send + Sync>;
/// Takes a request that is answered line by line, for as long as it lasts; false leaves it to the others.
pub type Stream = Arc<dyn Fn(&str, &Value, &mut TcpStream) -> bool + Send + Sync>;

#[derive(Default)]
pub struct Fixture {
    answer: Option<Answer>,
    pub stream: Mutex<Option<Stream>>,
    requests: Mutex<Vec<(String, String)>>,
    pub art: AtomicUsize,
    pub release_relax: AtomicBool,
    pub sent_relax: AtomicBool,
    pub fail_home: AtomicBool,
    pub fail_more: AtomicBool,
    pub artist_removed: AtomicBool,
    pub ack_offline: AtomicBool,
    pub play_pending: AtomicBool,
    pub cancelled_play: AtomicBool,
}
impl Fixture {
    pub fn count(&self, route: &str) -> usize {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|(path, _)| path.split('?').next() == Some(route))
            .count()
    }
    pub fn body(&self, route: &str) -> Option<Value> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(path, _)| path == route)
            .and_then(|(_, body)| serde_json::from_str(body).ok())
    }
}

const VIDEOS: [&str; 9] = [
    "4NRXx6U8ABQ",
    "9bZkp7q19f0",
    "dQw4w9WgXcQ",
    "OPf0YbXqDm0",
    "3tmd-ClpJxA",
    "60ItHLz5WEA",
    "JGwWNGJdvx8",
    "kJQP7kiw5Fk",
    "YQHsXMglC9A",
];
const SONGS: [&str; 9] = [
    "Blinding Lights",
    "Gangnam Style",
    "Never Gonna Give You Up",
    "Uptown Funk",
    "Look What You Made Me Do",
    "Faded",
    "Shape of You",
    "Despacito",
    "Hello",
];
const ARTISTS: [&str; 9] = [
    "The Weeknd",
    "PSY",
    "Rick Astley",
    "Mark Ronson · Bruno Mars",
    "Taylor Swift",
    "Alan Walker",
    "Ed Sheeran",
    "Luis Fonsi",
    "Adele",
];

pub fn artwork(port: u16, i: usize) -> String {
    // A run of its own, so a cover an earlier run left in the disk cache is never taken for this one's.
    static RUN: std::sync::LazyLock<u128> = std::sync::LazyLock::new(|| {
        std::time::UNIX_EPOCH
            .elapsed()
            .map_or(0, |time| time.as_nanos())
    });
    format!("http://127.0.0.1:{port}/art/{i}?run={}", *RUN)
}

pub fn preferences(language: &str, downloaded_only: bool) -> Event {
    appearance("DARK", language, "DEFAULT", false, downloaded_only)
}
pub fn appearance(mode: &str, language: &str, text: &str, glass: bool, offline: bool) -> Event {
    appearance_with_offset(mode, language, text, glass, offline, 0)
}
pub fn appearance_with_offset(
    mode: &str,
    language: &str,
    text: &str,
    glass: bool,
    offline: bool,
    offset: i32,
) -> Event {
    serde_json::from_value(json!({"type":"preferences","themeMode":mode,"themeColorSource":"DEFAULT","customThemeColor":"FF8ECAE6",
        "textSize":text,"systemFont":false,"titleMarquee":true,"liquidGlass":glass,"liquidGlassTint":0.5,"language":language,"downloadedOnly":offline,"lyricsOffsetMs":offset})).unwrap()
}
pub fn player_data(port: u16, visible: bool) -> Value {
    json!({"type":"player","videoId":visible.then_some(VIDEOS[0]),"title":"Mắt Nhắm Mắt Mở — Chuyện ngày chúng mình mới yêu nhau", "artists":[ARTISTS[0]],
        "artworkUrl":artwork(port,0),"isExplicit":true,"isPlaying":false,"isShuffle":true,"repeat":"all","isLiked":true,"hasNext":true,"hasPrevious":false,
        "volume":0.64,"isCrossfading":false,"isLive":false,"queueId":"PLmix1","bitrate":256000,"sampleRate":48000})
}
pub fn player(port: u16, visible: bool) -> Event {
    serde_json::from_value(player_data(port, visible)).unwrap()
}
pub fn timeline(position: i64, loading: bool) -> Event {
    serde_json::from_value(json!({"type":"timeline","positionMs":position,"durationMs":200_000,"bufferedPercent":100,"loading":loading})).unwrap()
}

fn shelf(port: u16, title: &str, kind: &str, count: usize) -> Value {
    let cards: Vec<_> = (0..count).map(|index| {
        let i = index % VIDEOS.len();
        let song = matches!(kind, "song" | "quick" | "video" | "more");
        let video = kind == "video" || kind == "quick" && index % 3 == 1;
        json!({"title":if i == 0 && song { "Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa" } else { SONGS[i] },
            "videoId":song.then_some(VIDEOS[i]),"playlistId":(kind=="mix").then(|| format!("PLmix{i}")),            "browseId":match kind { "artist" => Some(format!("UC{i}")), "podcast" => Some(format!("MPSP{i}")), _ => None },
            "description":(!song).then_some("SimpMusic"),"artists":[{"name":ARTISTS[i]},{"name":"Guest credit"}],"thumbnails":[{"url":artwork(port,i) + if video && kind == "quick" { "&wide" } else { "" },"width":if video {1280} else {544},"height":if video {720} else {544}}],
            "isExplicit":i%5==4,"isLive":false,"views":(kind=="video").then_some("175M views"),"playEndpoint":null})
    }).collect();
    json!({"title":title,"subtitle":null,"thumbnailUrl":null,"channelId":null,"itemsPerColumn":(kind=="quick").then_some(4),
        "playAll":(kind=="quick").then(|| json!({"videoId":VIDEOS[0]})),"more":(kind=="more").then(|| json!({"browseId":"FEmusic_listen_again"})),"cards":cards})
}
fn home_page(port: u16, stale: bool) -> Value {
    let mut shelves = vec![
        shelf(port, "Mixed for you", "mix", 10),
        shelf(port, "Quick picks", "quick", 20),
        shelf(port, "Listen again", "more", 8),
        shelf(port, "Your daily discover", "song", 10),
        shelf(port, "Trending music videos", "video", 7),
        shelf(port, "Artists", "artist", 4),
        shelf(port, "Podcasts", "podcast", 3),
    ];
    if stale {
        shelves.truncate(1);
    }
    json!({"accountName":if stale { "Stale" } else { "SimpMusic" },"accountThumbUrl":artwork(port,8),"background":artwork(port,4),"continuation":"next page=", "shelves":shelves})
}

pub fn mock(
    replies: Inbox<Message>,
    answer: impl Fn(&str, &Value) -> Option<(&'static str, Value)> + Send + Sync + 'static,
) -> anyhow::Result<(Arc<Fixture>, u16)> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let fixture = Arc::new(Fixture {
        answer: Some(Box::new(answer)),
        ..Default::default()
    });
    let served = fixture.clone();
    thread::spawn(move || {
        for socket in listener.incoming().map_while(Result::ok) {
            let (fixture, replies) = (served.clone(), replies.clone());
            thread::spawn(move || {
                let _ = serve(socket, &fixture, &replies, port);
            });
        }
    });
    Ok((fixture, port))
}

fn serve(
    mut socket: TcpStream,
    fixture: &Fixture,
    replies: &Inbox<Message>,
    port: u16,
) -> anyhow::Result<()> {
    let mut reader = BufReader::new(&mut socket);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or("").to_owned();
    let mut length = 0;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':')
            && key.eq_ignore_ascii_case("Content-Length")
        {
            length = value.trim().parse::<usize>()?;
        }
    }
    let mut input = vec![0; length];
    reader.read_exact(&mut input)?;
    if path.starts_with("/art/") {
        fixture.art.fetch_add(1, Ordering::Release);
        let variant = path
            .trim_start_matches("/art/")
            .split('?')
            .next()
            .unwrap_or("0")
            .parse::<u8>()?;
        let mut bytes = std::io::Cursor::new(Vec::new());
        let height = if path.ends_with("&wide") { 72 } else { 128 };
        image::RgbaImage::from_fn(128, height, |x, y| {
            let a = x as u8;
            let b = y as u8;
            let c = if (x / 13 + y / 17 + u32::from(variant)).is_multiple_of(3) {
                212
            } else {
                140
            };
            let rgb = match variant % 3 {
                0 => [c, a, b],
                1 => [b, c, a],
                _ => [a, b, c],
            };
            image::Rgba([rgb[0], rgb[1], rgb[2], 255])
        })
        .write_to(&mut bytes, image::ImageFormat::Png)?;
        return respond(&mut socket, "200 OK", "image/png", &bytes.into_inner());
    }
    let route = path.split('?').next().unwrap_or_default();
    let input = String::from_utf8(input)?;
    let sent = serde_json::from_str(&input).unwrap_or(Value::Null);
    fixture.requests.lock().unwrap().push((path.clone(), input));
    let stream = fixture.stream.lock().unwrap().clone();
    if stream.is_some_and(|stream| stream(&path, &sent, &mut socket)) {
        return Ok(());
    }
    if let Some((status, body)) = fixture
        .answer
        .as_ref()
        .and_then(|answer| answer(&path, &sent))
    {
        if status.starts_with("204 ") {
            return respond(&mut socket, status, "application/json", &[]);
        }
        return respond(
            &mut socket,
            status,
            "application/json",
            body.to_string().as_bytes(),
        );
    }
    let is_relax = path.contains("params=ggM8SgQIBxADS");
    if is_relax {
        let until = Instant::now() + Duration::from_secs(12);
        while !fixture.release_relax.load(Ordering::Acquire) && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
        }
    }
    let (status, body) = match route {
        "/home" if fixture.fail_home.load(Ordering::Acquire) => (
            "503 Service Unavailable",
            json!({"error":"Fixture refused Home"}),
        ),
        "/home" => {
            let mut page = home_page(port, is_relax);
            if path.contains("song=%") && !is_relax {
                page["shelves"][1]["title"] = json!("בחירות מהירות");
            }
            ("200 OK", page)
        }
        "/home/more" if fixture.fail_more.load(Ordering::Acquire) => (
            "503 Service Unavailable",
            json!({"error":"Fixture refused the next page"}),
        ),
        "/home/more" => (
            "200 OK",
            json!({"shelves":[shelf(port,"More music","song",9)]}),
        ),
        "/home/new-releases" => (
            "200 OK",
            json!({"shelves":[shelf(port,"New release","song",8)]}),
        ),
        "/library" => {
            let kinds = ["PLAYLIST", "ARTIST", "ALBUM", "PODCAST"];
            let titles = [
                "Late-night mix",
                "The Weeknd",
                "After Hours",
                "Music deep dives",
                "Road trip",
                "Taylor Swift",
                "Divide",
                "One Song",
                "Weekend mix",
            ];
            let items: Vec<_> = (0..9).filter(|i| i % 4 != 1 || !fixture.artist_removed.load(Ordering::Acquire)).map(|i| json!({"key":format!("item{i}"),"kind":kinds[i % 4],"title":titles[i],"subtitle":ARTISTS[i],"trackCount":(i%4==0).then_some(42),"thumbnail":(!matches!(i,2 | 4)).then(|| artwork(port,i)),"addedAt":format!("2026-02-12T12:{:02}:00", 19-i),"openId":i.to_string(),"queueId":(i==0).then_some("VLPLmix1"),"isLocal":i==4})).collect();
            (
                "200 OK",
                json!({"favorite":74,"downloaded":51,"mostPlayed":50,"items":items,"collapsed":false,"showAnalytics":true,"showMixForYou":true}),
            )
        }
        "/downloaded-only" => {
            let until = Instant::now() + Duration::from_secs(8);
            while !fixture.ack_offline.load(Ordering::Acquire) && Instant::now() < until {
                thread::sleep(Duration::from_millis(8));
            }
            ("200 OK", json!({"ok":true}))
        }
        "/play/endpoint" => {
            fixture.play_pending.store(true, Ordering::Release);
            ("200 OK", json!({"ok":true}))
        }
        "/player/close" => {
            fixture.cancelled_play.store(
                fixture.play_pending.swap(false, Ordering::AcqRel),
                Ordering::Release,
            );
            replies.send(Message::Event(player(port, false)));
            ("200 OK", json!({"ok":true}))
        }
        _ => ("200 OK", json!({"ok":true})),
    };
    respond(
        &mut socket,
        status,
        "application/json",
        body.to_string().as_bytes(),
    )?;
    if is_relax {
        fixture.sent_relax.store(true, Ordering::Release);
    }
    Ok(())
}

pub fn respond(
    socket: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> anyhow::Result<()> {
    write!(
        socket,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )?;
    socket.write_all(body)?;
    Ok(())
}

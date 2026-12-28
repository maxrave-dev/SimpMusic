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

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, player},
};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt, *};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages::{self, search::SearchPage},
};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const WIDE: (u32, u32) = (1500, 924);
const TITLES: [&str; 6] = [
    "Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa ở Sài Gòn mà chẳng ai muốn về nhà sớm, phiên bản thu trực tiếp",
    "打上花火（劇場版オリジナルサウンドトラックより、この夏のために新しく録音された特別なロングバージョン・歌詞付き）",
    "Blinding Lights",
    "Mắt Nhắm Mắt Mở",
    "夜に駆ける",
    "Shape of You",
];
const ARTISTS: [&str; 6] = [
    "HIEUTHUHAI",
    "DAOKO × 米津玄師",
    "The Weeknd",
    "Hoàng Thùy Linh",
    "YOASOBI",
    "Ed Sheeran",
];

const MOODS: [&str; 4] = [
    "Relax",
    "Tập trung làm việc",
    "ドライブ中に聴きたい曲",
    "Energize",
];
const GENRES: [&str; 4] = [
    "J-Pop",
    "Nhạc trữ tình quê hương",
    "Rock",
    "Indie & alternative",
];

/// What the mock server is told to do, and what it has seen.
#[derive(Default)]
pub(super) struct Told {
    port: AtomicU16,
    history: Mutex<Vec<String>>,
    /// How often each mood's cover was asked for.
    covers: Mutex<HashMap<String, usize>>,
    /// Answers about "slow" wait for this.
    release: AtomicBool,
    released: AtomicUsize,
    /// The next page of any kind fails, or has nothing on it.
    fails: AtomicBool,
    empty: AtomicBool,
}

fn asks(path: &str, query: &str) -> bool {
    path.contains(&format!("q={query}"))
}

fn picture(port: u16, i: usize) -> Value {
    json!([{"url":artwork(port,i),"width":544,"height":544}])
}

fn track(port: u16, i: usize) -> Value {
    json!({"videoId":format!("video{i}"),"title":TITLES[i % 6],"artists":[{"id":format!("UC{i}"),"name":ARTISTS[i % 6]}],
        "thumbnails":picture(port,i),"isAvailable":true,"isExplicit":i % 6 == 2,"duration":"3:20","durationSeconds":200,
        "resultType":(i % 6 == 5).then_some("LIVE")})
}

fn found(port: u16, kind: &str, i: usize) -> Value {
    let (title, who, art) = (TITLES[i % 6], ARTISTS[i % 6], artwork(port, i));
    match kind {
        "songs" => json!({"type":"song","track":track(port,i)}),
        "videos" => json!({"type":"video","track":track(port,i + 1)}),
        "albums" => {
            json!({"type":"album","id":format!("MPRE{i}"),"title":title,"artists":[who],"year":"2026","artwork":art})
        }
        "artists" => json!({"type":"artist","id":format!("UC{i}"),"name":who,"artwork":art}),
        "podcasts" => {
            json!({"type":"podcast","id":format!("MPSP{i}"),"title":title,"author":who,"artwork":art,"radio":false})
        }
        _ => {
            json!({"type":"playlist","id":format!("PL{i}"),"title":title,"author":who,"artwork":art,"radio":i == 1})
        }
    }
}

/// A card of Home or of a page of shelves: squares and videos mixed, and a playlist now and then.
fn card(port: u16, i: usize) -> Value {
    let video = i % 5 == 1 || i % 5 == 2;
    let playlist = i % 5 == 4;
    json!({"title":TITLES[i % 6],"videoId":(!playlist).then(|| format!("video{i}")),"playlistId":playlist.then(|| format!("PL{i}")),
        "description":playlist.then_some("Playlist • SimpMusic • 9.8K views"),"artists":[{"id":"UC1","name":ARTISTS[i % 6]}],
        "thumbnails":[{"url":artwork(port,i),"width":if video {1280} else {544},"height":if video {720} else {544}}],
        "isLive":i == 6,"isExplicit":i == 3,"views":video.then_some("175M views"),
        "album":(!video && !playlist).then(|| json!({"id":"MPRE1","name":"After Hours"}))})
}

fn answer(told: &Told, path: &str, sent: &Value) -> Option<(&'static str, Value)> {
    let port = told.port.load(Ordering::Acquire);
    let failed = || ("503 Service Unavailable", json!({"error":"Refused"}));
    let slow = asks(path, "slow");
    if slow {
        let until = Instant::now() + Duration::from_secs(8);
        while !told.release.load(Ordering::Acquire) && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
        }
        told.released.fetch_add(1, Ordering::Release);
    }
    let route = path.split('?').next()?;
    let body = match route {
        "/search/history" if sent.is_null() => json!(*told.history.lock().unwrap()),
        "/search/history" => {
            let query = sent["query"].as_str()?.to_owned();
            let mut history = told.history.lock().unwrap();
            history.retain(|earlier| *earlier != query);
            history.insert(0, query);
            json!({"ok":true})
        }
        "/search/history/clear" => {
            told.history.lock().unwrap().clear();
            json!({"ok":true})
        }
        "/search/categories/kept" => Value::Null,
        "/search/categories" => json!({"sections":[
            {"title":"Moods & moments","items":(0..10).map(|i| json!({"title":MOODS[i % 4],"params":format!("mood{i}"),"stripeColor":4284955319_i64})).collect::<Vec<_>>()},
            {"title":"Genres","items":(0..22).map(|i| json!({"title":GENRES[i % 4],"params":format!("genre{i}"),"stripeColor":4294198070_i64})).collect::<Vec<_>>()},
        ]}),
        "/search/category-cover" => {
            let params = path.split("params=").nth(1)?.to_owned();
            let index = params.bytes().map(usize::from).sum::<usize>() % 9;
            *told.covers.lock().unwrap().entry(params).or_default() += 1;
            json!({"url":artwork(port,index)})
        }
        "/search/suggestions" if slow => json!({"queries":[],"items":[]}),
        "/search/suggestions" => {
            json!({"queries":["mắt nhắm mắt mở","mắt nhắm mắt mở hieuthuhai live session tại sân vận động quốc gia mỹ đình", "打上花火 歌詞"],
            "items":[found(port,"songs",0),found(port,"artists",1),found(port,"albums",3),found(port,"playlists",4)]})
        }
        "/search/open-link" => json!({"ok":true}),
        "/playlist/linked" if path.ends_with("?id=OLAK5uy_abc") => {
            json!({"kind":"ALBUM","id":"MPREb_abc"})
        }
        "/playlist/linked" if path.ends_with("?id=PLabc") => {
            json!({"kind":"PODCAST","id":"MPSPPLabc"})
        }
        "/playlist/linked" if path.ends_with("?id=RDAMVMabc") => {
            json!({"kind":"PLAYLIST","id":"RDAMVMabc"})
        }
        "/playlist/linked" if path.ends_with("?id=PLdef") => {
            json!({"kind":"PLAYLIST","id":"VLPLdef"})
        }
        "/browse/mixes" if told.fails.load(Ordering::Acquire) => return Some(failed()),
        "/browse/mixes" => json!(
            (0..if told.empty.load(Ordering::Acquire) {
                0
            } else {
                11
            })
                .map(|i| found(port, "playlists", i))
                .collect::<Vec<_>>()
        ),
        "/browse/mood" => {
            json!({"title":"Tập trung làm việc","shelves":(0..4).map(|shelf| json!({"title":MOODS[shelf],
            "cards":(0..9).map(|i| json!({"id":format!("PL{i}"),"title":TITLES[(i + shelf) % 6],"subtitle":ARTISTS[i % 6],"artwork":artwork(port,i),
                "track":(shelf == 2).then(|| track(port,i))})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
        }
        "/home" => {
            json!({"accountName":"SimpMusic","accountThumbUrl":null,"background":null,"continuation":null,"shelves":[
                {"title":ARTISTS[4],"subtitle":"MORE FROM","thumbnailUrl":artwork(port,4),"channelId":"UC4","itemsPerColumn":null,"playAll":null,
                    "more":{"browseId":"VLPL9","params":null,"pageType":"MUSIC_PAGE_TYPE_PLAYLIST"},"cards":(3..9).map(|i| card(port,i)).collect::<Vec<_>>()},
                {"title":"Listen again","subtitle":null,"thumbnailUrl":null,"channelId":null,"itemsPerColumn":null,"playAll":null,
                    "more":{"browseId":"FEmusic_listen_again","params":"p%3D"},"cards":(0..9).map(|i| card(port,i)).collect::<Vec<_>>()},
            ]})
        }
        "/browse/page" => {
            json!({"title":null,"contents":(0..17).map(|i| card(port, i)).collect::<Vec<_>>(),"moods":[]})
        }
        "/browse/albums" => {
            json!({"title":"Albums","albums":(0..19).map(|i| found(port,"albums",i)).collect::<Vec<_>>()})
        }
        _ => {
            let kind = route.strip_prefix("/search/")?;
            if asks(path, "fail") && kind == "videos" {
                return Some(failed());
            }
            let count = match () {
                () if slow || asks(path, "none") => 0,
                () if asks(path, "fast") => 2,
                () => 6,
            };
            json!((0..count).map(|i| found(port, kind, i)).collect::<Vec<_>>())
        }
    };
    Some(("200 OK", body))
}

/// A page of another slice, which only has to have been opened.
struct Elsewhere;
impl Render for Elsewhere {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Pages this slice leads to, and the Search page where the check can reach it.
fn stand_in(kept: Rc<RefCell<Option<Entity<SearchPage>>>>, cx: &mut App) {
    pages::register_capture(cx, move |route, window, cx| match route {
        Route::Search => {
            let page = cx.new(|cx| SearchPage::new(window, cx));
            *kept.borrow_mut() = Some(page.clone());
            Some(page.into())
        }
        Route::Artist(_) | Route::Album(_) | Route::Podcast(_) | Route::Playlist { .. } => {
            Some(cx.new(|_| Elsewhere).into())
        }
        _ => None,
    });
}

pub(super) fn open(size: (u32, u32)) -> Result<(Screen, Arc<Fixture>, Arc<Told>)> {
    let told = Arc::new(Told::default());
    *told.history.lock().unwrap() = [
        "hoàng thùy linh see tình",
        "米津玄師",
        "a very long search somebody made once for the whole title of a song they could not remember",
    ]
    .map(String::from)
    .into();
    let (mut screen, fixture, port) = Screen::serving("search", size, {
        let told = told.clone();
        move |path, sent| answer(&told, path, sent)
    })?;
    told.port.store(port, Ordering::Release);
    // Only an active window tells a field that it has been given the focus.
    screen.update(|w, cx| {
        w.activate_window();
        stand_in(Rc::default(), cx);
    })?;
    Ok((screen, fixture, told))
}

impl Screen {
    /// A picture once covers have come and nothing moves any more.
    fn still(&mut self, name: &str, size: (u32, u32)) -> Result<()> {
        for _ in 0..30 {
            self.draw()?;
            thread::sleep(Duration::from_millis(8));
        }
        self.app.advance_clock(Duration::from_millis(900));
        self.draw()?;
        self.capture(name, size)
    }
    /// Nothing moves on this page, so nothing may ask for a frame.
    fn idle(&mut self, page: &str) -> Result<()> {
        self.paced_draw()?;
        let frames = self.paced_draw()?;
        ensure!(frames == 0, "{page} asked for {frames} frames at rest");
        Ok(())
    }
    pub fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.wait(&format!("{id:?} to go"), |s| {
            Ok(s.bounds(id.clone())?.is_none())
        })
    }
    fn open(&mut self, route: Route) -> Result<()> {
        self.update(|_, cx| nav::open(route, cx))
    }
    /// A page takes no clicks until it stands still.
    fn settled(&mut self) -> Result<()> {
        self.draw()?;
        self.app.advance_clock(Duration::from_millis(900));
        self.draw()
    }
    fn current(&mut self) -> Result<Route> {
        self.update(|_, cx| nav::current(cx))
    }
    /// Writes `text` in place of what the field holds.
    fn write(&mut self, text: &str) -> Result<()> {
        if self.bounds("search-clear")?.is_some() {
            self.click("search-clear")?;
            self.gone("search-clear")?;
        }
        self.click("search-field")?;
        self.update(|w, cx| w.input(text, cx))?;
        self.shown("search-clear")
    }
    fn search(&mut self, text: &str) -> Result<()> {
        self.write(text)?;
        self.update(|w, cx| w.press("enter", cx))
    }
    fn back_to_search(&mut self) -> Result<()> {
        self.update(|_, cx| nav::back(cx))?;
        self.settled()
    }
}

pub fn run() -> Result<()> {
    writing()?;
    results()?;
    grids()?;
    for (size, mode, language, text, name) in [
        ((1000, 700), "DARK", "en", "DEFAULT", "narrow"),
        (WIDE, "LIGHT", "en", "DEFAULT", "light"),
        (WIDE, "DARK", "he", "LARGE", "hebrew-110"),
    ] {
        let (mut screen, ..) = open(size)?;
        screen.event(appearance(mode, language, text, false, false));
        every_page(&mut screen, name, size)?;
    }
    Ok(())
}

fn every_page(screen: &mut Screen, name: &str, size: (u32, u32)) -> Result<()> {
    screen.click("search-browse")?;
    screen.shown(mood(0, 0))?;
    screen.still(&format!("{name}-empty"), size)?;
    screen.click("search-field")?;
    screen.shown(("search-earlier", 0_usize))?;
    screen.still(&format!("{name}-history"), size)?;
    screen.update(|w, cx| w.input("mat", cx))?;
    screen.shown(("search-suggestion", 0_usize))?;
    screen.still(&format!("{name}-suggestions"), size)?;
    screen.update(|w, cx| w.press("enter", cx))?;
    screen.shown(("search-result", 0_usize))?;
    screen.still(&format!("{name}-results"), size)?;
    for (route, page, file) in [
        (Route::MixForYou, "mix-page", "mixes"),
        (Route::Mood("m".into()), "mood-page", "mood"),
        (browse(), "browse-page", "browse"),
        (albums(), "albums-page", "more-albums"),
    ] {
        screen.open(route)?;
        screen.shown(page)?;
        screen.still(&format!("{name}-{file}"), size)?;
    }
    Ok(())
}

fn mood(section: usize, index: usize) -> ElementId {
    (ElementId::from(("search-mood", section)), index.to_string()).into()
}

pub(super) fn browse() -> Route {
    Route::Browse {
        id: "FEmusic_listen_again".into(),
        params: Some("p%3D".into()),
        title: Some("Listen again".into()),
    }
}

pub(super) fn albums() -> Route {
    Route::MoreAlbums {
        id: "MPAD1".into(),
        singles: false,
    }
}

/// The page before anything is found: moods and genres, the history, suggestions, and a pasted link.
fn writing() -> Result<()> {
    let (mut screen, fixture, told) = open(WIDE)?;
    // Pressed on another page the field opens the search with everything there is to browse, and can be written in.
    screen.click("search-field")?;
    screen.shown("simpmusic-chart")?;
    screen.shown(mood(0, 0))?;
    screen.wait("covers of the moods in sight", |_| {
        Ok(told.covers.lock().unwrap().len() >= 12)
    })?;
    screen.still("empty", WIDE)?;
    screen.idle("the empty page")?;
    let asked = |told: &Told| {
        let covers = told.covers.lock().unwrap();
        (covers.len(), covers.values().copied().max())
    };
    ensure!(
        asked(&told).0 < 32,
        "covers out of sight were asked for: {:?}",
        asked(&told)
    );
    for (lines, what) in [(-60., "every cover"), (60., "the top again")] {
        screen.update(|w, cx| w.scroll("search-page", ScrollDelta::Lines(point(0., lines)), cx))?;
        screen.wait(what, |_| {
            Ok(lines > 0. || told.covers.lock().unwrap().len() > 20)
        })?;
        screen.still(
            if lines < 0. {
                "empty-scrolled"
            } else {
                "empty-again"
            },
            WIDE,
        )?;
    }
    ensure!(
        asked(&told).1 == Some(1),
        "a cover was asked for twice: {:?}",
        told.covers.lock().unwrap()
    );
    screen.click(mood(0, 1))?;
    ensure!(screen.current()? == Route::Mood("mood1".into()));
    screen.back_to_search()?;

    // The history, newest first, and the arrow that writes one of it into the field.
    screen.click("search-field")?;
    screen.shown(("search-earlier", 2_usize))?;
    screen.still("history", WIDE)?;
    let suggestions = fixture.count("/search/suggestions");
    screen.click((ElementId::from(("search-earlier", 1_usize)), "write"))?;
    screen.shown(("search-suggestion", 0_usize))?;
    ensure!(
        fixture.count("/search/suggestions") == suggestions + 1
            && fixture.count("/search/songs") == 0,
        "the arrow writes, and searches for nothing"
    );
    // Back leaves the writing, and shows what the last search left.
    screen.click("search-back")?;
    screen.shown("search-nothing")?;
    screen.gone("search-back")?;

    // Suggestions for the newest text only. A change is asked about at once, before the clock moves at all.
    screen.write("slo")?;
    let asked = fixture.count("/search/suggestions");
    screen.update(|w, cx| w.input("w", cx))?;
    let until = Instant::now() + Duration::from_secs(8);
    while fixture.count("/search/suggestions") == asked {
        ensure!(Instant::now() < until, "a change waited to be asked about");
        thread::sleep(Duration::from_millis(5));
    }
    screen.write("mat")?;
    screen.shown(("search-suggestion", 2_usize))?;
    let waiting = told.released.load(Ordering::Acquire);
    told.release.store(true, Ordering::Release);
    screen.wait("the older answer", |_| {
        Ok(told.released.load(Ordering::Acquire) > waiting)
    })?;
    screen.still("suggestions", WIDE)?;
    screen.shown(("search-suggestion", 2_usize))?;
    for (index, route) in [
        (1_usize, Route::Artist("UC1".into())),
        (2, Route::Album("MPRE3".into())),
        (
            3,
            Route::Playlist {
                id: "PL4".into(),
                yours: false,
            },
        ),
    ] {
        screen.click(("search-offer", index))?;
        ensure!(
            screen.current()? == route,
            "suggestion {index} opened {:?}",
            screen.current()?
        );
        screen.back_to_search()?;
    }
    screen.click(("search-offer", 0_usize))?;
    screen.wait("the suggested song's radio", |_| {
        Ok(fixture
            .body("/play/track")
            .is_some_and(|sent| sent["name"] == "\"mat\" in Search"))
    })?;

    // Links open what they are to, instead of being searched for.
    for (text, route) in [
        (
            "https://music.youtube.com/playlist?list=OLAK5uy_abc",
            Route::Album("MPREb_abc".into()),
        ),
        (
            "https://music.youtube.com/playlist?list=PLabc",
            Route::Podcast("MPSPPLabc".into()),
        ),
        (
            "https://music.youtube.com/playlist?list=PLdef",
            Route::Playlist {
                id: "VLPLdef".into(),
                yours: false,
            },
        ),
        (
            "https://music.youtube.com/playlist?list=RDAMVMabc",
            Route::Playlist {
                id: "RDAMVMabc".into(),
                yours: false,
            },
        ),
        (
            "https://music.youtube.com/channel/UCabc",
            Route::Artist("UCabc".into()),
        ),
    ] {
        screen.search(text)?;
        // Whose list it is, is asked of the server first.
        screen.wait(text, |screen| Ok(screen.current()? == route))?;
        screen.back_to_search()?;
    }
    screen.search("https://music.youtube.com/watch?v=4NRXx6U8ABQ")?;
    screen.wait("the linked song", |_| {
        Ok(fixture
            .body("/search/open-link")
            .is_some_and(|sent| sent == json!({"videoId":"4NRXx6U8ABQ","name":"Shared"})))
    })?;
    ensure!(
        fixture.count("/search/songs") == 0 && told.history.lock().unwrap().len() == 3,
        "a link was searched for or remembered"
    );

    // Forgetting all of it leaves the moods.
    screen.click("search-clear")?;
    screen.click("search-field")?;
    screen.click("clear-search-history")?;
    screen.shown("simpmusic-chart")?;
    screen.wait("an empty history", |_| {
        Ok(told.history.lock().unwrap().is_empty())
    })?;
    screen.app.advance_clock(Duration::from_millis(1100));
    screen.click("search-field")?;
    screen.gone("simpmusic-chart")?;
    screen.gone(("search-earlier", 0_usize))?;
    screen.still("history-empty", WIDE)
}

fn results() -> Result<()> {
    let (mut screen, fixture, told) = open(WIDE)?;
    let kept: Rc<RefCell<Option<Entity<SearchPage>>>> = Rc::default();
    screen.update(|_, cx| stand_in(kept.clone(), cx))?;
    screen.click("search-browse")?;
    screen.settled()?;
    // An answer to the older search changes nothing any more.
    screen.search("slow")?;
    screen.shown("search-loading")?;
    screen.still("loading", WIDE)?;
    screen.search("fast")?;
    screen.shown(("search-result", 0_usize))?;
    told.release.store(true, Ordering::Release);
    screen.wait("every older answer", |_| {
        Ok(told.released.load(Ordering::Acquire) >= 7)
    })?;
    for _ in 0..40 {
        screen.draw()?;
    }
    screen.shown(("search-result", 0_usize))?;
    screen.gone("search-nothing")?;
    ensure!(
        told.history.lock().unwrap()[..2] == ["fast", "slow"],
        "the newest search leads the history"
    );

    screen.search("mat")?;
    screen.gone("search-loading")?;
    screen.event(player(told.port.load(Ordering::Acquire), true));
    screen.still("all", WIDE)?;
    // Writing on hides what was found, and going back shows it again.
    screen.click("search-field")?;
    screen.update(|w, cx| w.input("s", cx))?;
    screen.shown(("search-suggestion", 0_usize))?;
    screen.gone(("search-result", 0_usize))?;
    screen.gone(("search-kind", 0_usize))?;
    screen.click("search-back")?;
    screen.shown(("search-result", 0_usize))?;
    screen.shown(("search-kind", 0_usize))?;
    screen.search("mat")?;
    screen.shown(("search-result", 0_usize))?;
    let searches = |fixture: &Fixture| {
        [
            "songs",
            "videos",
            "albums",
            "artists",
            "playlists",
            "featured-playlists",
            "podcasts",
        ]
        .map(|kind| fixture.count(&format!("/search/{kind}")))
    };
    let before = searches(&fixture);
    // The kinds have come out from under the bar by then.
    screen.still("all", WIDE)?;
    let list = |id: &str| Route::Playlist {
        id: id.into(),
        yours: false,
    };
    for (index, name, route) in [
        (1_usize, "songs", None),
        (2, "videos", None),
        (3, "albums", Some(Route::Album("MPRE0".into()))),
        (4, "artists", Some(Route::Artist("UC0".into()))),
        (5, "playlists", Some(list("PL0"))),
        (6, "featured-playlists", Some(list("PL0"))),
        (7, "podcasts", Some(Route::Podcast("MPSP0".into()))),
    ] {
        screen.click(("search-kind", index))?;
        screen.shown(("search-result", 0_usize))?;
        screen.still(name, WIDE)?;
        let plays = fixture.count("/play/track");
        screen.click(("search-result", 0_usize))?;
        if let Some(route) = route {
            ensure!(
                screen.current()? == route,
                "{name} opened {:?}",
                screen.current()?
            );
            screen.back_to_search()?;
            screen.shown(("search-result", 0_usize))?;
        } else {
            screen.wait("the song's radio", |_| {
                Ok(fixture.count("/play/track") == plays + 1)
            })?;
            let sent = fixture.body("/play/track").unwrap();
            ensure!(
                sent["track"]["videoId"] == format!("video{}", index - 1)
                    && sent["name"] == "\"mat\" in Search",
                "{name} played {sent}"
            );
        }
    }
    ensure!(
        searches(&fixture) == before,
        "picking a kind asked for something"
    );

    // One kind alone is searched for, and can fail; trying again asks for everything.
    screen.click(("search-kind", 2_usize))?;
    screen.search("fail")?;
    screen.shown("search-failed")?;
    screen.still("failed", WIDE)?;
    let mut expected = before;
    expected[1] += 1;
    ensure!(
        searches(&fixture) == expected,
        "one kind asked for {:?}",
        searches(&fixture)
    );
    screen.click("retry-search")?;
    screen.shown(("search-result", 0_usize))?;
    ensure!(
        searches(&fixture) == expected.map(|count| count + 1),
        "trying again asked for {:?}",
        searches(&fixture)
    );
    screen.search("none")?;
    screen.shown("search-nothing")?;
    screen.still("nothing", WIDE)?;

    // Songs picked together, under the bar that says how many.
    screen.search("mat")?;
    screen.shown(("search-result", 0_usize))?;
    let page = kept.borrow().clone().expect("the page");
    let picked = page.read_with(&screen.app, |page, _| page.selection.clone());
    let track = serde_json::from_value(track(told.port.load(Ordering::Acquire), 0))?;
    screen.update(|_, cx| picked.update(cx, |picked, cx| picked.start(&track, cx)))?;
    screen.shown("exit-selection")?;
    screen.still("selecting", WIDE)?;
    screen.click("select-all")?;
    // Six songs, and six videos of which five are the same recordings.
    ensure!(picked.read_with(&screen.app, |picked, _| picked.tracks().len()) == 7);
    screen.click("exit-selection")?;
    screen.gone("exit-selection")?;
    ensure!(!picked.read_with(&screen.app, |picked, _| picked.is_active()));
    Ok(())
}

/// The pages of cards, and Home's way to them.
fn grids() -> Result<()> {
    let (mut screen, fixture, told) = open(WIDE)?;
    screen.shown(("shelf", 1_usize))?;
    let list = |id: &str| Route::Playlist {
        id: id.into(),
        yours: false,
    };
    // A shelf's title is the artist's where it has one, and its "More" goes where YouTube says.
    for (shelf, press, route) in [
        (0_usize, "shelf-title", Route::Artist("UC4".into())),
        (0, "more", list("VLPL9")),
        (1, "shelf-title", browse()),
    ] {
        screen.update(|w, cx| w.within(("shelf", shelf)).click(press, cx))?;
        ensure!(
            screen.current()? == route,
            "{press} of shelf {shelf} opened {:?}",
            screen.current()?
        );
        screen.update(|_, cx| nav::back(cx))?;
        screen.settled()?;
    }
    screen.update(|w, cx| {
        w.within(("shelf", 0_usize))
            .click(("home-card", 1_usize), cx)
    })?;
    ensure!(
        screen.current()? == list("PL4"),
        "a playlist's card opened {:?}",
        screen.current()?
    );
    screen.update(|_, cx| nav::back(cx))?;
    screen.settled()?;
    screen.update(|w, cx| w.within(("shelf", 1_usize)).click("more", cx))?;
    ensure!(screen.current()? == browse());
    screen.shown(("browse-card", 0_usize))?;
    screen.still("browse", WIDE)?;
    screen.update(|w, cx| w.scroll("browse-page", ScrollDelta::Lines(point(0., -8.)), cx))?;
    screen.still("browse-scrolled", WIDE)?;
    screen.click("back")?;
    ensure!(screen.current()? == Route::Home);

    // Nobody signed in, a refusal, and then mixes.
    told.empty.store(true, Ordering::Release);
    screen.click("nav-mix")?;
    screen.gone("mix-loading")?;
    screen.still("mixes-none", WIDE)?;
    told.fails.store(true, Ordering::Release);
    screen.click("nav-home")?;
    screen.wait("Home", |s| Ok(s.bounds("mix-page")?.is_none()))?;
    screen.click("nav-mix")?;
    screen.shown("toast")?;
    screen.still("mixes-failed", WIDE)?;
    told.fails.store(false, Ordering::Release);
    told.empty.store(false, Ordering::Release);
    screen.click("nav-home")?;
    screen.wait("Home", |s| Ok(s.bounds("mix-page")?.is_none()))?;
    screen.click("nav-mix")?;
    screen.shown(("mix-card", 0_usize))?;
    screen.still("mixes", WIDE)?;
    screen.idle("Mix for you")?;
    ensure!(
        fixture.count("/browse/mixes") == 3,
        "mixes are asked for until there are some: {}",
        fixture.count("/browse/mixes")
    );
    screen.click(("mix-card", 1_usize))?;
    ensure!(
        screen.current()?
            == Route::Playlist {
                id: "PL1".into(),
                yours: true
            }
    );
    screen.update(|_, cx| nav::back(cx))?;
    screen.shown(("mix-card", 0_usize))?;

    screen.open(Route::Mood("m".into()))?;
    screen.wait("the shelves of a mood", |s| {
        s.update(|w, _| {
            w.within(("mood-shelf", 2_usize))
                .try_find(("mood-card", 0_usize))
                .is_some()
        })
    })?;
    screen.still("mood", WIDE)?;
    screen.idle("a mood")?;
    // A song on such a shelf plays; everything else opens.
    for (shelf, route) in [
        (2_usize, Route::Mood("m".into())),
        (
            0,
            Route::Playlist {
                id: "PL0".into(),
                yours: false,
            },
        ),
    ] {
        screen.update(|w, cx| {
            w.within(("mood-shelf", shelf))
                .click(("mood-card", 0_usize), cx)
        })?;
        ensure!(
            screen.current()? == route,
            "shelf {shelf} opened {:?}",
            screen.current()?
        );
    }
    screen.wait("the song's radio", |_| {
        Ok(fixture.body("/play/track").is_some_and(|sent| {
            let title = sent["track"]["title"].as_str().unwrap_or_default();
            sent["track"]["videoId"] == "video0" && sent["name"] == format!("\"{title}\" Radio")
        }))
    })?;
    screen.open(albums())?;
    screen.shown(("album-card", 0_usize))?;
    screen.still("more-albums", WIDE)?;
    screen.idle("more albums")?;
    screen.click(("album-card", 3_usize))?;
    ensure!(screen.current()? == Route::Album("MPRE3".into()));
    Ok(())
}

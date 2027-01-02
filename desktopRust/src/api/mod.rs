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

//! The one place that knows the server's addresses: a file for each of its features, and in it a function for each
//! request.

pub mod accounts;
pub mod agent;
pub mod album;
pub mod analytics;
pub mod artist;
pub mod browse;
pub mod collection;
#[cfg(test)]
mod contract;
pub mod duties;
pub mod home;
pub mod library;
pub mod local_playlist;
pub mod lyrics;
pub mod menu;
pub mod notifications;
pub mod playback;
pub mod player;
pub mod playlist;
pub mod podcast;
pub mod radio_builder;
pub mod room;
pub mod search;
pub mod services;
pub mod settings;
pub mod songs;
pub mod speed_dial;
pub mod sync;
pub mod taste;
pub mod video;

use crate::last_start;
use crate::models::{
    home::{Endpoint, HomePage},
    library::Library,
    player::Event,
};
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{json, value::RawValue};
use std::{
    collections::VecDeque,
    future::{Future, poll_fn},
    io::{BufRead, BufReader},
    pin::Pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    task::{Context, Poll, Waker},
    thread,
    time::{Duration, Instant},
};
use ureq::{Agent, Body, http::Response};

/// What the user did last, and when. It goes with everything that starts music, so the log says what started it.
static DID: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub(crate) fn did(what: String) {
    *DID.lock().unwrap() = Some((Instant::now(), what));
}

type Pending<T> = (VecDeque<T>, Option<Waker>);
pub struct Inbox<T>(Arc<Mutex<Pending<T>>>);
impl<T> Default for Inbox<T> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new((VecDeque::new(), None))))
    }
}
impl<T> Clone for Inbox<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Inbox<T> {
    pub fn send(&self, message: T) {
        let waker = {
            let mut inner = self.0.lock().unwrap();
            inner.0.push_back(message);
            inner.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
    pub async fn next(&self) -> T {
        poll_fn(|cx| self.poll_next(cx)).await
    }
    /// What is there already.
    #[cfg(feature = "hot")]
    pub fn take(&self) -> Option<T> {
        self.0.lock().unwrap().0.pop_front()
    }
    fn poll_next(&self, cx: &mut Context) -> Poll<T> {
        let mut inner = self.0.lock().unwrap();
        if let Some(message) = inner.0.pop_front() {
            return Poll::Ready(message);
        }
        inner.1 = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// A request that is on its way already. Dropped, it still gets there, and its answer is lost.
#[must_use = "the answer is lost with it"]
pub struct Request<T>(Inbox<Result<T>>);
impl<T> Future for Request<T> {
    type Output = Result<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        self.0.poll_next(cx)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    First,
    More,
    Releases,
}

/// What a panic, or the server's last exception, leaves behind.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Which thread it was, where that is known.
    pub thread: Option<String>,
    pub trace: String,
}

#[derive(Clone, Copy)]
pub enum ServerExit {
    Spawn,
    Exited,
    Duplicate,
    Timeout,
    Early,
}

#[derive(Debug)]
pub enum RequestFailure {
    Unreadable,
    Incomplete,
    Unreachable,
    Status(u16),
}

impl std::fmt::Display for RequestFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for RequestFailure {}

pub enum Message {
    OpenUrls(Vec<String>),
    /// SimpMusic was started again: its window comes to the front.
    Restore,
    Ready(Client),
    Stopped(ServerExit),
    /// What the server that stopped has left to say.
    Crashed(Report),
    Library(u64, Result<Library>),
    Event(Event),
    Collapsed(u64, bool, Result<()>),
    DownloadedOnly(bool),
    CommandError(&'static str, anyhow::Error),
}

struct HomeLabels([&'static str; 4]);

impl HomeLabels {
    fn current() -> Self {
        Self([
            crate::t!(view_count),
            crate::t!(song),
            crate::t!(new_release),
            crate::t!(music_video),
        ])
    }
}

enum Command {
    Play(&'static str, Box<dyn FnOnce() -> Result<String> + Send>),
    DownloadedOnly(bool),
    Endpoint(Endpoint, String),
    Player(&'static str),
    Seek(f32, Option<String>),
    Volume(f32),
    Collapsed(u64, bool),
}

#[derive(Clone)]
pub struct Client {
    http: Http,
    replies: Inbox<Message>,
    command: mpsc::Sender<Command>,
}

impl Client {
    pub fn connect(
        port: u16,
        token: String,
        alive: Arc<AtomicBool>,
        inbox: Inbox<Message>,
    ) -> Self {
        let http = Http::new(port, &token, Some(Duration::from_secs(40)));
        let (command, commands) = mpsc::channel();
        let client = Self {
            http: http.clone(),
            replies: inbox.clone(),
            command,
        };
        let actions = http.clone();
        let replies = inbox.clone();
        thread::spawn(move || {
            for action in commands {
                let (path, result) = match action {
                    Command::Play(path, encode) => (
                        path,
                        encode().and_then(|body| actions.post(path, Some(&body))),
                    ),
                    Command::Endpoint(endpoint, name) => (
                        "endpoint",
                        actions.post(
                            "/play/endpoint",
                            Some(&json!({"endpoint":endpoint,"name":name}).to_string()),
                        ),
                    ),
                    Command::Player(path) => (path, actions.post(&format!("/player/{path}"), None)),
                    Command::DownloadedOnly(enabled) => {
                        let result = actions.post(
                            "/downloaded-only",
                            Some(&json!({"enabled":enabled}).to_string()),
                        );
                        match result {
                            Ok(()) => replies.send(Message::DownloadedOnly(enabled)),
                            Err(error) => {
                                replies.send(Message::CommandError("downloaded-only", error))
                            }
                        }
                        continue;
                    }
                    Command::Seek(percent, video) => (
                        "seek",
                        actions.post(
                            "/player/seek",
                            Some(&json!({"percent":percent,"videoId":video}).to_string()),
                        ),
                    ),
                    Command::Volume(volume) => (
                        "volume",
                        actions.post(
                            "/player/volume",
                            Some(&json!({"volume":volume}).to_string()),
                        ),
                    ),
                    Command::Collapsed(generation, collapsed) => {
                        let result = actions.post(
                            "/library/collapsed",
                            Some(&json!({"collapsed":collapsed}).to_string()),
                        );
                        replies.send(Message::Collapsed(generation, collapsed, result));
                        continue;
                    }
                };
                if let Err(error) = result {
                    replies.send(Message::CommandError(path, error));
                }
            }
        });
        thread::spawn(move || {
            let http = Http {
                agent: local_agent(None),
                ..http
            };
            while alive.load(Ordering::Acquire) {
                if let Ok(response) = http
                    .request("/events", None)
                    .call()
                    .map_err(unreachable)
                    .and_then(checked)
                {
                    for line in BufReader::new(response.into_body().into_reader())
                        .lines()
                        .map_while(Result::ok)
                    {
                        if let Ok(event) = serde_json::from_str::<Event>(&line) {
                            if matches!(event, Event::Preferences(_)) {
                                last_start::keep(last_start::PREFERENCES, &line);
                            }
                            inbox.send(Message::Event(event));
                        }
                        if !alive.load(Ordering::Acquire) {
                            return;
                        }
                    }
                }
                if alive.load(Ordering::Acquire) {
                    thread::sleep(Duration::from_secs(1));
                }
            }
        });
        client
    }

    // One thread a request: a slow page nobody waits for any more must not hold up the next one.
    fn read(&self, request: impl FnOnce(&Http) -> Message + Send + 'static) {
        let (http, replies) = (self.http.clone(), self.replies.clone());
        thread::spawn(move || replies.send(request(&http)));
    }

    pub fn home(&self, page: Page, arg: Option<String>) -> Request<HomePage> {
        let (route, key) = match page {
            Page::First => ("/home", "params"),
            Page::More => ("/home/more", "continuation"),
            Page::Releases => ("/home/new-releases", ""),
        };
        let labels = HomeLabels::current();
        let http = self.http.clone();
        in_thread(move || {
            let query = arg.as_deref().map(|value| (key, value));
            http.get_home(route, query, labels)
        })
    }
    pub fn library(&self, generation: u64) {
        self.read(move |http| {
            let library = http
                .get::<Box<RawValue>>("/library", None)
                .and_then(|answer| {
                    let library = serde_json::from_str(answer.get())?;
                    last_start::keep(last_start::LIBRARY, answer.get());
                    Ok(library)
                });
            Message::Library(generation, library)
        });
    }
    fn get<T: DeserializeOwned + Send + 'static>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Request<T> {
        let request = self.http.read(path, query);
        in_thread(move || decode_response(checked(request.call().map_err(unreachable)?)?))
    }

    /// The same client for an answer that may take minutes; the others give up after 40 seconds.
    pub fn patient(&self) -> Self {
        let mut client = self.clone();
        client.http.agent = local_agent(None);
        client
    }

    /// Values that come one a line while the server works. Once what this returns is dropped, the next line
    /// ends the request.
    fn lines<T: DeserializeOwned + Send + 'static>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Lines<T> {
        let request = self.patient().http.read(path, query);
        let inbox = Inbox::default();
        let reply = Arc::downgrade(&inbox.0);
        thread::spawn(move || {
            let send = |value| {
                let reply = reply.upgrade();
                reply.map(|reply| Inbox(reply).send(value)).is_some()
            };
            if let Ok(response) = request.call().map_err(unreachable).and_then(checked) {
                for line in BufReader::new(response.into_body().into_reader())
                    .lines()
                    .map_while(Result::ok)
                {
                    if let Ok(value) = serde_json::from_str(&line)
                        && !send(Some(value))
                    {
                        return;
                    }
                }
            }
            send(None);
        });
        Lines(inbox)
    }

    fn post<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Request<()> {
        let (http, path, body) = (
            self.http.clone(),
            path.to_owned(),
            serde_json::to_string(body),
        );
        in_thread(move || http.post(&path, Some(&body?)))
    }

    fn post_empty(&self, path: &'static str) -> Request<()> {
        let http = self.http.clone();
        in_thread(move || http.post(path, None))
    }

    /// Waits for the answer in this very thread, for a process about to end.
    fn post_now<B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
        patience: Duration,
    ) -> Result<()> {
        let http = Http {
            agent: local_agent(Some(patience)),
            ..self.http.clone()
        };
        http.post(path, Some(&serde_json::to_string(body)?))
    }

    fn post_for<B: Serialize + ?Sized, T: DeserializeOwned + Send + 'static>(
        &self,
        path: &str,
        body: &B,
    ) -> Request<T> {
        let (http, path, body) = (
            self.http.clone(),
            path.to_owned(),
            serde_json::to_string(body),
        );
        in_thread(move || decode_response(http.post_response(&path, Some(&body?))?))
    }

    fn play<B: Serialize + Send + 'static>(&self, path: &'static str, body: B) {
        let _ = self.command.send(Command::Play(
            path,
            Box::new(move || Ok(serde_json::to_string(&body)?)),
        ));
    }

    /// The radio of a song on a card, in a queue called `name`.
    pub fn song(&self, card: &RawValue, name: String) {
        #[derive(Serialize)]
        struct PlaySong {
            card: Box<RawValue>,
            name: String,
        }
        let card = card.to_owned();
        self.play("/play/song", PlaySong { card, name });
    }
    pub fn endpoint(&self, endpoint: Endpoint, name: String) {
        let _ = self.command.send(Command::Endpoint(endpoint, name));
    }
    pub fn player(&self, name: &'static str) {
        let _ = self.command.send(Command::Player(name));
    }
    pub fn close_player(&self) {
        self.player("close");
    }
    /// A cover as the server gets it, through the user's proxy and Secure DNS.
    pub fn cover(&self, url: &str) -> std::result::Result<Response<Body>, ureq::Error> {
        let response = self.http.request("/cover", Some(("url", url))).call()?;
        match response.status() {
            status if status.is_success() => Ok(response),
            status => Err(ureq::Error::StatusCode(status.as_u16())),
        }
    }
    pub fn set_downloaded_only(&self, enabled: bool) {
        let _ = self.command.send(Command::DownloadedOnly(enabled));
    }
    pub fn seek(&self, percent: f32, video: Option<String>) {
        let _ = self.command.send(Command::Seek(percent, video));
    }
    pub fn volume(&self, volume: f32) {
        let _ = self.command.send(Command::Volume(volume));
    }
    pub fn collapsed(&self, generation: u64, collapsed: bool) {
        let _ = self.command.send(Command::Collapsed(generation, collapsed));
    }
}

pub struct Lines<T>(Inbox<Option<T>>);
impl<T> Lines<T> {
    /// None once the server is done.
    pub async fn next(&self) -> Option<T> {
        self.0.next().await
    }
}

fn in_thread<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Request<T> {
    let inbox = Inbox::default();
    let reply = Arc::downgrade(&inbox.0);
    thread::spawn(move || {
        let answer = work();
        if let Some(reply) = reply.upgrade() {
            Inbox(reply).send(answer);
        }
    });
    Request(inbox)
}

/// Room for a list of every song somebody has, which the 10 MB of ureq's own are not.
const ANSWER_LIMIT: u64 = 64 * 1024 * 1024;

fn decode_response<T: DeserializeOwned>(mut response: Response<Body>) -> Result<T> {
    response
        .body_mut()
        .with_config()
        .limit(ANSWER_LIMIT)
        .read_json()
        .map_err(|_| RequestFailure::Unreadable.into())
}

fn local_agent(timeout: Option<Duration>) -> Agent {
    let config = Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(timeout)
        .timeout_connect(Some(Duration::from_secs(4)));
    // The tests run beside each other and would throw away one another's answers.
    #[cfg(all(feature = "hot", not(test)))]
    let config = config.middleware(crate::hot::answers);
    config.build().into()
}

#[derive(Clone)]
struct Http {
    base: String,
    auth: String,
    agent: Agent,
}

/// Uses a server that only runs to be remembered (server.rs, `prepare`), the way an app does when it opens and plays a
/// song. False when it could not play one, as without a network.
pub(crate) fn exercise(port: u16, token: &str) -> bool {
    let http = Http::new(port, token, Some(Duration::from_secs(15)));
    let events = Http::new(port, token, None);
    let heard = Arc::new(AtomicBool::new(false));
    let hears = heard.clone();
    thread::spawn(move || {
        let answer = events.request("/events", None).call().ok()?;
        for line in BufReader::new(answer.into_body().into_reader())
            .lines()
            .map_while(Result::ok)
        {
            if let Ok(Event::Timeline(at)) = serde_json::from_str(&line)
                // Only a song mpv has opened stops loading. Where it is says nothing: without a speaker it stays at 0.
                && !at.loading
            {
                hears.store(true, Ordering::Release);
            }
        }
        Some(())
    });
    let get = |route: &str, query| http.get::<serde_json::Value>(route, query).ok();
    for route in [
        "/library",
        "/library/state",
        "/library/overview",
        "/lyrics/preferences",
        "/home/launch",
        "/home",
        "/home/whats-new",
        "/home/promos",
    ] {
        get(route, None);
    }
    let _ = http.post("/player/volume", Some(r#"{"volume":0}"#));
    let songs = get("/search/songs", Some(("q", "shape of you")));
    let track = songs
        .as_ref()
        .and_then(|songs| songs.as_array()?.iter().find_map(|song| song.get("track")));
    let Some(track) = track else {
        return false;
    };
    let _ = http.post("/play/track", Some(&json!({ "track": track }).to_string()));
    if let Some(artist) = track["artists"][0]["id"].as_str() {
        get("/artist", Some(("id", artist)));
    }
    thread::sleep(Duration::from_secs(5));
    get("/queue", None);
    let _ = http.post("/player/next", None);
    thread::sleep(Duration::from_secs(3));
    heard.load(Ordering::Acquire)
}

impl Http {
    fn new(port: u16, token: &str, timeout: Option<Duration>) -> Self {
        Self {
            base: format!("http://127.0.0.1:{port}"),
            auth: format!("Bearer {token}"),
            agent: local_agent(timeout),
        }
    }

    fn request(
        &self,
        route: &str,
        query: Option<(&str, &str)>,
    ) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
        let request = self
            .agent
            .get(format!("{}{route}", self.base))
            .header("Authorization", &self.auth);
        match query {
            Some((key, value)) => request.query(key, value),
            None => request,
        }
    }

    fn read(
        &self,
        route: &str,
        query: &[(&str, &str)],
    ) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
        query
            .iter()
            .fold(self.request(route, None), |request, (key, value)| {
                request.query(*key, *value)
            })
    }

    fn get<T: serde::de::DeserializeOwned>(
        &self,
        route: &str,
        query: Option<(&str, &str)>,
    ) -> Result<T> {
        decode_response(checked(
            self.request(route, query).call().map_err(unreachable)?,
        )?)
    }

    fn get_home(
        &self,
        route: &str,
        query: Option<(&str, &str)>,
        labels: HomeLabels,
    ) -> Result<HomePage> {
        let request = ["viewCount", "song", "newRelease", "musicVideo"]
            .into_iter()
            .zip(labels.0)
            .fold(self.request(route, query), |request, (key, value)| {
                request.query(key, value)
            });
        decode_response(checked(request.call().map_err(unreachable)?)?)
    }

    fn post_response(&self, route: &str, body: Option<&str>) -> Result<Response<Body>> {
        let request = self
            .agent
            .post(format!("{}{route}", self.base))
            .header("Authorization", &self.auth);
        let last = DID.lock().unwrap().clone();
        let request = match last.filter(|_| route.starts_with("/play/")) {
            Some((at, what)) => request.header(
                "X-Did",
                format!("{what}, {} ms before", at.elapsed().as_millis()),
            ),
            None => request,
        };
        let response = match body {
            Some(body) => request
                .header("Content-Type", "application/json")
                .send(body),
            None => request.send_empty(),
        }
        .map_err(unreachable)?;
        checked(response)
    }

    fn post(&self, route: &str, body: Option<&str>) -> Result<()> {
        std::io::copy(
            &mut self.post_response(route, body)?.into_body().into_reader(),
            &mut std::io::sink(),
        )
        .map_err(|_| RequestFailure::Incomplete)?;
        Ok(())
    }
}

fn unreachable(_: ureq::Error) -> anyhow::Error {
    RequestFailure::Unreachable.into()
}

fn checked(mut response: Response<Body>) -> Result<Response<Body>> {
    if response.status().is_success() {
        return Ok(response);
    }
    #[derive(Deserialize)]
    struct ErrorBody {
        error: String,
    }
    let status = response.status();
    Err(
        match response
            .body_mut()
            .with_config()
            .limit(32 * 1024)
            .read_json::<ErrorBody>()
        {
            Ok(body) => anyhow!("{}", body.error),
            Err(_) => RequestFailure::Status(status.as_u16()).into(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{Client, Inbox, Request};
    use serde_json::{Value, json};
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::{Shutdown, TcpListener, TcpStream},
        sync::{Arc, atomic::AtomicBool},
        thread,
        time::Duration,
    };

    fn request(listener: &TcpListener) -> (TcpStream, String, Vec<u8>) {
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut reader = BufReader::new(stream);
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line.trim().is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("Content-Length")
            {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        (reader.into_inner(), first, body)
    }

    fn reply(mut stream: TcpStream, status: &str, body: &str) {
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.shutdown(Shutdown::Write);
    }

    /// What `ask` asks the server for: its path and query.
    pub(super) fn asked<T>(ask: impl FnOnce(&Client) -> Request<T>) -> String {
        told(ask).0
    }

    /// What `tell` sends the server: the path with its query, and the body.
    pub(super) fn told<T>(tell: impl FnOnce(&Client) -> T) -> (String, Value) {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (hears, heard) = std::sync::mpsc::channel();
        // It hangs up once it has heard, so that nobody waits for an answer.
        thread::spawn(move || {
            let (_, line, body) = request(&listener);
            let _ = hears.send((line, body));
        });
        let client = Client::connect(
            port,
            "fixture".into(),
            Arc::new(AtomicBool::new(false)),
            Inbox::default(),
        );
        drop(tell(&client));
        let sent = heard.recv_timeout(Duration::from_secs(10));
        let (line, body) = sent.expect("nothing was sent");
        let path = line.split(' ').nth(1).unwrap().to_owned();
        (path, serde_json::from_slice(&body).unwrap_or_default())
    }

    #[test]
    fn requests_start_without_polling_and_preserve_query_and_server_errors() {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let client = Client::connect(
            listener.local_addr().unwrap().port(),
            "fixture".into(),
            Arc::new(AtomicBool::new(false)),
            Inbox::default(),
        );
        let (seen, waiting) = std::sync::mpsc::channel();
        let server = thread::spawn(move || {
            let (slow, line, _) = request(&listener);
            assert_eq!(line.trim(), "GET /slow HTTP/1.1");
            seen.send(()).unwrap();
            let (stream, line, _) = request(&listener);
            let target = line.split_whitespace().nth(1).unwrap();
            assert!(
                matches!(
                    target,
                    "/value?q=a%26b%2Bc%3D%25%C3%A9+z" | "/value?q=a%26b%2Bc%3D%25%C3%A9%20z"
                ),
                "{target}"
            );
            reply(stream, "200 OK", r#"{"count":3}"#);
            reply(slow, "200 OK", "{}");
            let (stream, line, body) = request(&listener);
            assert_eq!(line.trim(), "POST /empty HTTP/1.1");
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"value":9})
            );
            reply(stream, "204 No Content", "");
            let (stream, line, _) = request(&listener);
            assert_eq!(line.trim(), "POST /rejected HTTP/1.1");
            reply(
                stream,
                "422 Unprocessable Content",
                r#"{"error":"Playlist has no playable tracks"}"#,
            );
            let (stream, line, _) = request(&listener);
            assert_eq!(line.trim(), "POST /response HTTP/1.1");
            reply(stream, "200 OK", "37");
        });
        let slow = client.get::<Value>("/slow", &[]);
        waiting.recv_timeout(Duration::from_secs(3)).unwrap();
        drop(slow);
        wait(async {
            assert_eq!(
                client
                    .get::<Value>("/value", &[("q", "a&b+c=%é z")])
                    .await
                    .unwrap(),
                json!({"count":3})
            );
            client.post("/empty", &json!({"value":9})).await.unwrap();
            assert_eq!(
                client
                    .post_for::<_, Value>("/rejected", &())
                    .await
                    .unwrap_err()
                    .to_string(),
                "Playlist has no playable tracks"
            );
            assert_eq!(
                client.post_for::<_, u32>("/response", &()).await.unwrap(),
                37
            );
        });
        server.join().unwrap();
    }

    #[test]
    fn lines_come_as_they_are_written_and_stop_when_nobody_reads_them() {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let client = Client::connect(
            listener.local_addr().unwrap().port(),
            "fixture".into(),
            Arc::new(AtomicBool::new(false)),
            Inbox::default(),
        );
        let (go_on, waiting) = std::sync::mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let open = "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\n\r\n";
            let (mut stream, line, _) = request(&listener);
            assert_eq!(line.trim(), "GET /count?from=3 HTTP/1.1");
            writeln!(stream, "{open}3").unwrap();
            // The first is read while the rest is still to come.
            waiting.recv_timeout(Duration::from_secs(3)).unwrap();
            write!(stream, "2\n1\n").unwrap();
            drop(stream);
            let (mut stream, _, _) = request(&listener);
            writeln!(stream, "{open}9").unwrap();
            waiting.recv_timeout(Duration::from_secs(3)).unwrap();
            // Refused sooner or later, once the reader has hung up.
            (0..200).any(|_| {
                thread::sleep(Duration::from_millis(5));
                writeln!(stream, "8").is_err()
            })
        });
        let count = client.lines::<u32>("/count", &[("from", "3")]);
        assert_eq!(wait(count.next()), Some(3));
        go_on.send(()).unwrap();
        assert_eq!(wait(count.next()), Some(2));
        assert_eq!(wait(count.next()), Some(1));
        assert_eq!(wait(count.next()), None);
        let count = client.lines::<u32>("/count", &[]);
        assert_eq!(wait(count.next()), Some(9));
        drop(count);
        go_on.send(()).unwrap();
        assert!(
            server.join().unwrap(),
            "nobody reads the lines, and they still go out"
        );
    }

    fn wait<T>(future: impl std::future::Future<Output = T>) -> T {
        struct Parker(thread::Thread);
        impl std::task::Wake for Parker {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = std::task::Waker::from(Arc::new(Parker(thread::current())));
        let mut cx = std::task::Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return value;
            }
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(!remaining.is_zero(), "request did not finish");
            thread::park_timeout(remaining);
        }
    }
}

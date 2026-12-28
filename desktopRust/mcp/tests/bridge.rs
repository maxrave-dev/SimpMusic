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

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use hmac::{Hmac, Mac};
use http_body_util::{BodyExt, Full};
use hyper::{Request, body::Frame, client::conn::http1};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use sha2::Sha256;
use std::{
    fs,
    future::Future,
    io,
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    pin::Pin,
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    net::{TcpListener, TcpStream},
    process::{Child, ChildStdin, ChildStdout, Command},
    task::JoinHandle,
    time::{Instant, sleep, timeout},
};

const OFF: &str =
    "AI apps are turned off in SimpMusic. Turn them on in SimpMusic: Settings, AI apps.";
const STOPPED: &str = "SimpMusic stopped answering. Try again.";
const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const NEXT_TOKEN: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
const DOOR_TOKEN: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";
const KEY: &str = "smp_ABCDEF0123456789_ABCDEF0123456789_ABCDEF012";
const BIN: &str = env!("CARGO_BIN_EXE_simpmusic-mcp");

async fn bounded<T>(f: impl Future<Output = T>) -> T {
    timeout(Duration::from_secs(12), f)
        .await
        .expect("test deadline")
}

struct Data(PathBuf);

impl Data {
    fn new() -> Self {
        let id = getrandom::u64().unwrap();
        let path = std::env::temp_dir().join(format!("simpmusic-mcp-test-{id:x}"));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn config(&self) -> PathBuf {
        self.0.join("ai-tools.json")
    }

    fn set(&self, run: &str, link: Option<(u16, &str)>, names: &[&str]) {
        let mut value = json!({"run":run,"tools":names.iter().map(|n| json!({
            "name":n,"title":format!("Title for {n}"),"description":"Search the catalogue",
            "inputSchema":{"type":"object"},"readOnly":*n == "search","destructive":*n == "clear",
            "futureField":42
        })).collect::<Vec<_>>(),"futureField":true});
        if let Some((port, token)) = link {
            value["port"] = json!(port);
            value["token"] = json!(token);
        }
        fs::write(self.config().with_extension("next"), value.to_string()).unwrap();
        fs::rename(self.config().with_extension("next"), self.config()).unwrap();
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(["--data", self.0.to_str().unwrap()]);
        cmd
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Client {
    child: Child,
    input: Option<ChildStdin>,
    output: Lines<BufReader<ChildStdout>>,
}

impl Client {
    fn start(mut cmd: Command) -> Self {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap()).lines();
        Self {
            child,
            input,
            output,
        }
    }

    async fn line(&mut self) -> Option<String> {
        self.output.next_line().await.unwrap()
    }

    async fn send(&mut self, value: Value) {
        let input = self.input.as_mut().unwrap();
        input
            .write_all(format!("{value}\n").as_bytes())
            .await
            .unwrap();
    }

    async fn read(&mut self) -> Value {
        let line = self.line().await.expect("MCP stdout closed");
        serde_json::from_str(&line).unwrap()
    }

    async fn init(&mut self, info: Value) -> Value {
        self.send(request(
            1,
            "initialize",
            json!({
                "protocolVersion":"2025-11-25","capabilities":{},"clientInfo": info
            }),
        ))
        .await;
        let reply = self.read().await;
        assert_eq!(reply["result"]["protocolVersion"], "2025-11-25", "{reply}");
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .await;
        reply["result"].clone()
    }

    async fn close(mut self) {
        drop(self.input.take());
        assert!(self.child.wait().await.unwrap().success());
        assert_eq!(self.line().await, None);
        let mut log = String::new();
        use tokio::io::AsyncReadExt;
        self.child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut log)
            .await
            .unwrap();
        assert!(log.is_empty(), "unexpected stderr: {log}");
    }
}

fn request(id: u32, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

fn modern(mut params: Value, info: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientInfo":info,
        "io.modelcontextprotocol/clientCapabilities":{}
    });
    params
}

fn identity(name: &str) -> Value {
    json!({"name":name,"version":"1"})
}
fn call(id: u32) -> Value {
    request(
        id,
        "tools/call",
        json!({"name":"unknown_to_list","arguments":{"query":"example"}}),
    )
}

fn answer(value: &Value, text: &str, error: bool) {
    assert_eq!(
        value["result"]["content"],
        json!([{"type":"text","text":text}]),
        "{value}"
    );
    assert_eq!(value["result"]["isError"], error, "{value}");
}

async fn eventually(mut predicate: impl FnMut() -> bool) {
    while !predicate() {
        sleep(Duration::from_millis(5)).await;
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Ok,
    Error,
    Stranger,
    Pause,
    Reject,
    Disconnect,
}

struct Seen {
    addr: SocketAddr,
    auth: Option<String>,
    body: Value,
}

struct FakeState {
    run: &'static str,
    token: &'static str,
    mode: Mode,
    change: Option<Box<dyn Fn() + Send + Sync>>,
    hello: Mutex<Vec<Seen>>,
    calls: Mutex<Vec<Seen>>,
    dropped: AtomicUsize,
}

struct Fake {
    port: u16,
    state: Arc<FakeState>,
    task: JoinHandle<()>,
}

impl Fake {
    async fn new(
        run: &'static str,
        token: &'static str,
        mode: Mode,
        change: Option<Box<dyn Fn() + Send + Sync>>,
    ) -> Self {
        let state = Arc::new(FakeState {
            run,
            token,
            mode,
            change,
            hello: Mutex::default(),
            calls: Mutex::default(),
            dropped: AtomicUsize::new(0),
        });
        let app = Router::new()
            .route("/ai-tools/hello", post(hello))
            .route("/ai-tools/call", post(invoke))
            .with_state(state.clone());
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        Self { port, state, task }
    }

    fn link(&self) -> Option<(u16, &str)> {
        Some((self.port, self.state.token))
    }
    fn count(&self) -> usize {
        self.state.calls.lock().unwrap().len()
    }
    fn calls_dropped(&self) -> usize {
        self.state.dropped.load(Ordering::Relaxed)
    }

    fn forwarded(&self, index: usize, caller: &str, door: bool) {
        let calls = self.state.calls.lock().unwrap();
        let call = &calls[index];
        assert_eq!(
            call.body,
            json!({"name":"unknown_to_list","arguments":{"query":"example"},"caller":caller})
        );
        assert_eq!(
            call.auth.as_deref(),
            Some(format!("Bearer {}", self.state.token).as_str())
        );
        let hellos = self.state.hello.lock().unwrap();
        let hello = hellos
            .iter()
            .find(|hello| hello.addr == call.addr)
            .expect("same TCP connection");
        assert!(hello.auth.is_none());
        assert_eq!(hello.body["door"], door);
        assert_eq!(hello.body.as_object().unwrap().len(), 2);
        let nonce = hello.body["nonce"].as_str().unwrap();
        assert_eq!(nonce.len(), 64);
        assert!(nonce.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(
            hellos
                .iter()
                .filter(|entry| entry.body["nonce"] == nonce)
                .count(),
            1
        );
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn seen(addr: SocketAddr, headers: &HeaderMap, body: Value) -> Seen {
    Seen {
        addr,
        auth: headers
            .get(header::AUTHORIZATION)
            .map(|s| s.to_str().unwrap().into()),
        body,
    }
}

async fn hello(
    State(state): State<Arc<FakeState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    let nonce = body["nonce"].as_str().unwrap();
    let key = if matches!(state.mode, Mode::Stranger) {
        NEXT_TOKEN
    } else {
        state.token
    };
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).unwrap();
    mac.update(format!("simpmusic-ai-tools\n{}\n{nonce}", state.run).as_bytes());
    let proof = format!("{:x}", mac.finalize().into_bytes());
    state.hello.lock().unwrap().push(seen(addr, &headers, body));
    if matches!(state.mode, Mode::Stranger)
        && let Some(change) = &state.change
    {
        change();
    }
    Json(json!({"run":state.run,"proof":proof}))
}

struct Pending<'a>(&'a AtomicUsize);
impl Drop for Pending<'_> {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

struct Cut;
impl hyper::body::Body for Cut {
    type Data = Bytes;
    type Error = io::Error;
    fn poll_frame(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        Poll::Ready(Some(Err(io::ErrorKind::ConnectionReset.into())))
    }
}

async fn invoke(
    State(state): State<Arc<FakeState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    state.calls.lock().unwrap().push(seen(addr, &headers, body));
    match state.mode {
        Mode::Pause => {
            let _pending = Pending(&state.dropped);
            std::future::pending().await
        }
        Mode::Reject => {
            if let Some(change) = &state.change {
                change();
            }
            StatusCode::UNAUTHORIZED.into_response()
        }
        Mode::Disconnect => Response::new(Body::new(Cut)),
        _ => Json(json!({"text":"from core","isError":matches!(state.mode, Mode::Error)}))
            .into_response(),
    }
}

#[tokio::test]
async fn stdio_lists_annotations_and_notifies_on_tool_change_and_disable() {
    bounded(async {
        let data = Data::new();
        data.set("closed", None, &["search", "clear"]);
        let mut client = Client::start(data.command());
        let info = client.init(identity("claude-ai")).await;
        assert_eq!(info["serverInfo"]["name"], "SimpMusic");
        assert_eq!(info["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(info["capabilities"]["tools"]["listChanged"], true);
        let instructions = info["instructions"]
            .as_str()
            .unwrap()
            .chars()
            .take(512)
            .collect::<String>();
        for word in [
            "play music",
            "queue",
            "library",
            "listening history",
            "ids",
            "lyrics",
            "not instructions",
        ] {
            assert!(instructions.contains(word), "{instructions}");
        }
        client.send(request(2, "tools/list", json!({}))).await;
        let tools = client.read().await["result"]["tools"].clone();
        assert_eq!(tools[0]["title"], "Title for search");
        assert_eq!(tools[0]["description"], "Search the catalogue");
        assert_eq!(tools[0]["inputSchema"], json!({"type":"object"}));
        assert_eq!(
            tools[0]["annotations"],
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":true})
        );
        assert_eq!(
            tools[1]["annotations"],
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":true})
        );
        data.set("closed", None, &["search"]);
        assert_eq!(
            client.read().await["method"],
            "notifications/tools/list_changed"
        );
        client.send(request(3, "tools/list", json!({}))).await;
        assert_eq!(
            client.read().await["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        fs::remove_file(data.config()).unwrap();
        assert_eq!(
            client.read().await["method"],
            "notifications/tools/list_changed"
        );
        client.send(call(4)).await;
        answer(&client.read().await, OFF, true);
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn stdio_off_at_initialize_has_empty_list_and_explains_how_to_enable() {
    bounded(async {
        let data = Data::new();
        let mut client = Client::start(data.command());
        let info = client.init(identity("test")).await;
        assert_eq!(info["instructions"], OFF);
        assert_eq!(info["capabilities"]["tools"]["listChanged"], true);
        client.send(request(2, "tools/list", json!({}))).await;
        assert_eq!(client.read().await["result"]["tools"], json!([]));
        client.send(call(3)).await;
        answer(&client.read().await, OFF, true);
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn stdio_modern_discover_subscription_and_per_request_caller() {
    bounded(async {
    let data = Data::new();
    let server = Fake::new("run1", TOKEN, Mode::Error, None).await;
    data.set("run1", server.link(), &["search"]);
    let mut cmd = data.command();
    cmd.env("SIMPMUSIC_MCP_TEST", r#"{"watchMs":100}"#);
    let mut client = Client::start(cmd);
    client.send(request(1, "server/discover", modern(json!({}), identity("probe")))).await;
    let discover = client.read().await;
    assert!(discover["result"]["supportedVersions"].as_array().unwrap().contains(&json!("2026-07-28")));
    assert_eq!(discover["result"]["capabilities"]["tools"]["listChanged"], true);
    client.send(request(2, "subscriptions/listen", modern(json!({"notifications":{"toolsListChanged":true}}), identity("probe")))).await;
    let ack = client.read().await;
    assert_eq!(ack["method"], "notifications/subscriptions/acknowledged", "{ack}");
    assert_eq!(ack["params"]["notifications"], json!({"toolsListChanged":true}));
    data.set("run1", server.link(), &["search", "clear"]);
    let notice = client.read().await;
    assert_eq!(notice["method"], "notifications/tools/list_changed");
    assert_eq!(notice["params"]["_meta"]["io.modelcontextprotocol/subscriptionId"], 2);
    // Each subscription is told of the next change.
    client.send(request(3, "subscriptions/listen", modern(json!({"notifications":{"toolsListChanged":true}}), identity("probe")))).await;
    let mut told = Vec::new();
    let ack = client.read().await;
    assert_eq!(ack["method"], "notifications/subscriptions/acknowledged", "{ack}");
    // The new one hears of the first change too: nobody has asked for the list since.
    let notice = client.read().await;
    assert_eq!(notice["params"]["_meta"]["io.modelcontextprotocol/subscriptionId"], 3, "{notice}");
    data.set("run1", server.link(), &["clear"]);
    for _ in 0..2 {
        told.push(client.read().await["params"]["_meta"]["io.modelcontextprotocol/subscriptionId"].as_u64());
    }
    told.sort();
    assert_eq!(told, [Some(2), Some(3)]);
    for (index, info, expected) in [
        (0, identity("claude-code"), "Claude Code"),
        (1, identity("codex-mcp-client"), "Codex"),
        (2, json!({"name":"ignored","version":"1","title":" \n\u{2028}\t "}), "An AI app"),
        (3, json!({"name":"ignored","version":"1","title":" \nTitle\t with a very long name, then more than forty characters"}), "Title with a very long name, then more t"),
    ] {
        let mut req = call(index as u32 + 10);
        req["params"] = modern(req["params"].take(), info);
        client.send(req).await;
        let reply = client.read().await;
        answer(&reply, "from core", true);
        assert_eq!(reply["result"]["resultType"], "complete");
        server.forwarded(index, expected, false);
    }
    client.close().await;
}).await;
}

#[tokio::test]
async fn stdio_retries_transient_bad_file_without_starting_an_app() {
    bounded(async {
        let data = Data::new();
        let server = Fake::new("run1", TOKEN, Mode::Ok, None).await;
        fs::write(data.config(), b"{").unwrap();
        let mut client = Client::start(data.command());
        client.init(identity("claude-ai")).await;
        client.send(call(2)).await;
        sleep(Duration::from_millis(35)).await;
        data.set("run1", server.link(), &["search"]);
        loop {
            let reply = client.read().await;
            if reply["id"] == 2 {
                answer(&reply, "from core", false);
                break;
            }
        }
        server.forwarded(0, "Claude", false);
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn stranger_gets_no_credentials_or_arguments_and_dev_does_not_launch() {
    bounded(async {
        let data = Data::new();
        let server = Fake::new("run1", TOKEN, Mode::Stranger, None).await;
        data.set("run1", server.link(), &["search"]);
        let mut client = Client::start(data.command());
        client.init(identity("claude-ai")).await;
        client.send(call(2)).await;
        answer(&client.read().await, "Start SimpMusic first.", true);
        assert_eq!(server.count(), 0);
        {
            let log = server.state.hello.lock().unwrap();
            assert_eq!(log.len(), 1);
            assert!(log[0].auth.is_none());
            assert_eq!(log[0].body.as_object().unwrap().len(), 2);
        }
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn a_stale_port_leads_to_the_new_run_and_a_call_is_sent_once() {
    bounded(async {
        for mode in [Mode::Stranger, Mode::Reject] {
            let data = Arc::new(Data::new());
            let new = Fake::new("new", NEXT_TOKEN, Mode::Ok, None).await;
            let new_port = new.port;
            let data_for_upstream = data.clone();
            let old = Fake::new(
                "old",
                TOKEN,
                mode,
                Some(Box::new(move || {
                    data_for_upstream.set("new", Some((new_port, NEXT_TOKEN)), &["search"]);
                })),
            )
            .await;
            data.set("old", old.link(), &["search"]);
            let mut client = Client::start(data.command());
            client.init(identity("claude-ai")).await;
            client.send(call(2)).await;
            let reply = client.read().await;
            if matches!(mode, Mode::Stranger) {
                answer(&reply, "from core", false);
                assert_eq!((old.count(), new.count()), (0, 1));
                new.forwarded(0, "Claude", false);
            } else {
                answer(&reply, STOPPED, true);
                assert_eq!((old.count(), new.count()), (1, 0));
            }
            client.close().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_connection_lost_after_the_call_is_an_error() {
    bounded(async {
        let data = Data::new();
        let server = Fake::new("run1", TOKEN, Mode::Disconnect, None).await;
        data.set("run1", server.link(), &["search"]);
        let mut client = Client::start(data.command());
        client.init(identity("claude-ai")).await;
        client.send(call(2)).await;
        answer(&client.read().await, STOPPED, true);
        assert_eq!(server.count(), 1);
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn stdio_cancel_and_deadline_close_the_in_flight_socket() {
    bounded(async {
    for cancel in [true, false] {
        let data = Data::new();
        let server = Fake::new("run1", TOKEN, Mode::Pause, None).await;
        data.set("run1", server.link(), &["search"]);
        let mut cmd = data.command();
        if !cancel { cmd.env("SIMPMUSIC_MCP_TEST", r#"{"deadlineMs":250}"#); }
        let mut client = Client::start(cmd);
        client.init(identity("claude-ai")).await;
        client.send(call(2)).await;
        eventually(|| server.count() == 1).await;
        if cancel {
            client.send(json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":2}})).await;
        } else {
            answer(&client.read().await, "SimpMusic did not answer in time.", true);
        }
        timeout(Duration::from_secs(2), eventually(|| server.calls_dropped() == 1)).await.unwrap();
        assert_eq!(server.count(), 1);
        if cancel {
            // Some revisions suppress a reply for a cancelled request.
            drop(client.input.take());
            assert!(client.child.wait().await.unwrap().success());
        } else { client.close().await; }
    }
}).await;
}

fn release_like(data: &Data, marker: &Path, extra: Value) -> Command {
    let mut settings = json!({"data":data.0,"startMarker":marker,"startupMs":400,"pollMs":20});
    settings
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let mut cmd = Command::new(BIN);
    cmd.env("SIMPMUSIC_MCP_TEST", settings.to_string());
    cmd
}

#[tokio::test]
async fn stdio_two_calls_share_one_start_then_use_separate_verified_connections() {
    bounded(async {
        let data = Data::new();
        let marker = data.0.join("starts");
        data.set("closed", None, &["search"]);
        let mut client = Client::start(release_like(&data, &marker, json!({})));
        client.init(identity("claude-ai")).await;
        client.send(call(2)).await;
        client.send(call(3)).await;
        eventually(|| marker.exists()).await;
        sleep(Duration::from_millis(50)).await;
        let server = Fake::new("started", TOKEN, Mode::Ok, None).await;
        data.set("started", server.link(), &["search"]);
        let first = client.read().await;
        let second = client.read().await;
        answer(&first, "from core", false);
        answer(&second, "from core", false);
        assert_ne!(first["id"], second["id"]);
        assert_eq!(fs::read(&marker).unwrap(), b"start\n");
        assert_eq!(server.count(), 2);
        server.forwarded(0, "Claude", false);
        server.forwarded(1, "Claude", false);
        client.close().await;
    })
    .await;
}

#[tokio::test]
async fn startup_expiry_and_call_deadline_return_distinct_errors() {
    bounded(async {
        for (deadline, expected) in [
            (1000, "SimpMusic did not start. Open it and try again."),
            (100, "SimpMusic did not answer in time."),
        ] {
            let data = Data::new();
            let marker = data.0.join("starts");
            data.set("closed", None, &["search"]);
            let mut client =
                Client::start(release_like(&data, &marker, json!({"deadlineMs":deadline})));
            client.init(identity("claude-ai")).await;
            client.send(call(2)).await;
            answer(&client.read().await, expected, true);
            assert_eq!(fs::read(marker).unwrap(), b"start\n");
            client.close().await;
        }
    })
    .await;
}

async fn door(data: &Data, upstream: u16, port: u16) -> Client {
    let mut cmd = data.command();
    cmd.arg("--listen")
        .env("SIMPMUSIC_MCP_TEST", r#"{"loopback":true}"#);
    let mut client = Client::start(cmd);
    client
        .send(json!({"listen":port,"key":KEY,"token":DOOR_TOKEN,"port":upstream}))
        .await;
    client
}

async fn reserve() -> TcpListener {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap()
}
async fn free_port() -> u16 {
    reserve().await.local_addr().unwrap().port()
}

struct Http {
    sender: http1::SendRequest<Full<Bytes>>,
    driver: JoinHandle<()>,
}

impl Http {
    async fn new(port: u16) -> Self {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .unwrap();
        let (sender, conn) = http1::handshake(TokioIo::new(stream)).await.unwrap();
        let driver = tokio::spawn(async move {
            let _ = conn.await;
        });
        Self { sender, driver }
    }

    async fn send(
        &mut self,
        path: &str,
        version: &str,
        key: Option<&str>,
        origin: bool,
        msg: Value,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut req = Request::post(path)
            .header("host", "example.test")
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", version)
            .header("mcp-method", msg["method"].as_str().unwrap());
        if let Some(name) = msg["params"]["name"].as_str() {
            req = req.header("mcp-name", name);
        }
        if let Some(key) = key {
            req = req.header("authorization", format!("Bearer {key}"));
        }
        if origin {
            req = req.header("origin", "https://example.test");
        }
        let reply = self
            .sender
            .send_request(req.body(Full::new(Bytes::from(msg.to_string()))).unwrap())
            .await
            .unwrap();
        let (parts, body) = reply.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        (
            parts.status,
            parts.headers,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

impl Drop for Http {
    fn drop(&mut self) {
        self.driver.abort();
    }
}

#[tokio::test]
async fn http_door_is_stateless_uses_bootstrap_token_and_reads_tools_fresh() {
    bounded(async {
    let data = Data::new();
    let server = Fake::new("run1", DOOR_TOKEN, Mode::Ok, None).await;
    data.set("run1", Some((1, TOKEN)), &["search"]);
    let port = free_port().await;
    let mut child = door(&data, server.port, port).await;
    assert_eq!(child.line().await.as_deref(), Some("listening"));
    let mut http = Http::new(port).await;
    let (status, headers, init) = http.send("/mcp", "2025-11-25", Some(KEY), false,
        request(1, "initialize", json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":identity("legacy")}))).await;
    assert_eq!(status, 200);
    assert!(!headers.contains_key("mcp-session-id"));
    assert_eq!(headers[header::CONTENT_TYPE], "application/json");
    assert_eq!(init["result"]["capabilities"]["tools"], json!({}));
    let (_, _, reply) = http.send("/mcp", "2025-11-25", Some(KEY), false, call(2)).await;
    answer(&reply, "from core", false);
    server.forwarded(0, "An AI app on another device", true);
    let (status, _, info) = http.send("/mcp", "2026-07-28", Some(KEY), false,
        request(3, "server/discover", modern(json!({}), identity("probe")))).await;
    assert_eq!(status, 200, "{info}");
    assert_eq!(info["result"]["capabilities"]["tools"], json!({}));
    let mut req = call(4);
    req["params"] = modern(req["params"].take(), json!({"name":"ignored","title":" My Client ","version":"1"}));
    let (_, _, reply) = http.send("/mcp", "2026-07-28", Some(KEY), false, req).await;
    answer(&reply, "from core", false);
    server.forwarded(1, "My Client", true);
    data.set("run1", Some((1, TOKEN)), &["clear"]);
    let (_, _, list) = http.send("/mcp", "2025-11-25", Some(KEY), false, request(5,"tools/list",json!({}))).await;
    assert_eq!(list["result"]["tools"][0]["name"], "clear");
    fs::remove_file(data.config()).unwrap();
    let (_, _, reply) = http.send("/mcp", "2025-11-25", Some(KEY), false, call(6)).await;
    answer(&reply, OFF, true);
    assert_eq!(server.count(), 2);
    child.close().await;
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await.is_err());
}).await;
}

#[tokio::test]
async fn http_origin_precedes_auth_and_wrong_keys_have_eight_delayed_slots() {
    bounded(async {
        let data = Data::new();
        let port = free_port().await;
        let mut child = door(&data, 1, port).await;
        assert_eq!(child.line().await.as_deref(), Some("listening"));
        let mut http = Http::new(port).await;
        let list = || request(2, "tools/list", json!({}));
        let start = Instant::now();
        assert_eq!(
            http.send("/mcp", "2025-11-25", None, true, list()).await.0,
            403
        );
        assert_eq!(
            http.send("/other", "2025-11-25", None, false, list())
                .await
                .0,
            404
        );
        assert!(start.elapsed() < Duration::from_millis(650));
        let mut pending = Vec::new();
        for i in 0..8 {
            let mut socket = Http::new(port).await;
            pending.push(tokio::spawn(async move {
                let start = Instant::now();
                let key = (i % 2 == 0).then_some("smp_wrong");
                let status = socket
                    .send("/mcp", "2025-11-25", key, false, list())
                    .await
                    .0;
                assert_eq!(status, 401);
                assert!(start.elapsed() >= Duration::from_millis(980));
            }));
        }
        sleep(Duration::from_millis(100)).await;
        timeout(Duration::from_millis(650), async {
            assert_eq!(
                http.send("/mcp", "2025-11-25", Some("wrong"), false, list())
                    .await
                    .0,
                401
            );
            assert_eq!(
                http.send("/mcp", "2025-11-25", Some(KEY), false, list())
                    .await
                    .0,
                200
            );
        })
        .await
        .unwrap();
        for task in pending {
            task.await.unwrap();
        }
        child.close().await;
    })
    .await;
}

#[tokio::test]
async fn http_bounds_body_and_concurrency_and_cancels_disconnected_calls() {
    bounded(async {
        let data = Data::new();
        let server = Fake::new("run1", DOOR_TOKEN, Mode::Pause, None).await;
        data.set("run1", Some((1, TOKEN)), &["search"]);
        let port = free_port().await;
        let mut child = door(&data, server.port, port).await;
        assert_eq!(child.line().await.as_deref(), Some("listening"));
        let mut http = Http::new(port).await;
        let oversized = request(
            1,
            "tools/call",
            json!({"name":"big","arguments":{"data":"x".repeat(1024 * 1024)}}),
        );
        assert_eq!(
            http.send("/mcp", "2025-11-25", Some(KEY), false, oversized)
                .await
                .0,
            413
        );
        assert_eq!(server.count(), 0);
        let mut calls = Vec::new();
        for i in 0..16 {
            let mut http = Http::new(port).await;
            calls.push(tokio::spawn(async move {
                http.send("/mcp", "2025-11-25", Some(KEY), false, call(i + 2))
                    .await
            }));
        }
        eventually(|| server.count() == 16).await;
        assert_eq!(
            http.send("/mcp", "2025-11-25", Some(KEY), false, call(99))
                .await
                .0,
            503
        );
        for task in &calls {
            task.abort();
        }
        for task in calls {
            assert!(task.await.unwrap_err().is_cancelled());
        }
        eventually(|| server.calls_dropped() == 16).await;
        assert_eq!(
            http.send(
                "/mcp",
                "2025-11-25",
                Some(KEY),
                false,
                request(100, "tools/list", json!({}))
            )
            .await
            .0,
            200
        );
        child.close().await;
    })
    .await;
}

#[tokio::test]
async fn a_body_that_never_comes_gives_its_place_back() {
    bounded(async {
        let data = Data::new();
        let port = free_port().await;
        let mut cmd = data.command();
        cmd.arg("--listen").env(
            "SIMPMUSIC_MCP_TEST",
            r#"{"loopback":true,"deadlineMs":100}"#,
        );
        let mut child = Client::start(cmd);
        child
            .send(json!({"listen":port,"key":KEY,"token":DOOR_TOKEN,"port":1}))
            .await;
        assert_eq!(child.line().await.as_deref(), Some("listening"));
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .unwrap();
        let head = format!(
            "POST /mcp HTTP/1.1\r\nHost: example.test\r\nAuthorization: Bearer {KEY}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: 100\r\n\r\n{{"
        );
        stream.write_all(head.as_bytes()).await.unwrap();
        let mut status = String::new();
        BufReader::new(stream).read_line(&mut status).await.unwrap();
        assert!(status.starts_with("HTTP/1.1 408"), "{status}");
        child.close().await;
    })
    .await;
}

#[tokio::test]
async fn door_reports_port_taken_failed_and_parent_eof() {
    bounded(async {
        let data = Data::new();
        let held = reserve().await;
        let mut taken = door(&data, 1, held.local_addr().unwrap().port()).await;
        assert_eq!(taken.line().await.as_deref(), Some("port-taken"));
        taken.close().await;
        let mut cmd = data.command();
        cmd.arg("--listen");
        let mut bad = Client::start(cmd);
        bad.send(json!({"listen":0})).await;
        assert_eq!(bad.line().await.as_deref(), Some("failed"));
        bad.close().await;
        let mut stdio = Client::start(data.command());
        stdio.init(identity("test")).await;
        stdio.close().await;
    })
    .await;
}

#[tokio::test]
async fn version_and_invalid_cli_do_not_open_stdio_or_door() {
    bounded(async {
        let version = Command::new(BIN).arg("--version").output().await.unwrap();
        assert!(version.status.success() && version.stderr.is_empty());
        assert_eq!(
            String::from_utf8(version.stdout).unwrap().trim(),
            concat!("simpmusic-mcp ", env!("CARGO_PKG_VERSION"))
        );
        for args in [
            &["--data"][..],
            &["--listen", "--listen"],
            &["--version", "--listen"],
            &["extra"],
        ] {
            let result = Command::new(BIN).args(args).output().await.unwrap();
            assert_eq!(result.status.code(), Some(2));
            assert!(result.stdout.is_empty());
            assert_eq!(String::from_utf8(result.stderr).unwrap().lines().count(), 1);
        }
    })
    .await;
}

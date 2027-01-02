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

//! The door for AI apps on other devices: MCP over plain HTTP, open to whoever has the key.

use crate::{
    server::Server,
    upstream::{Endpoint, Timing, Upstream, is_token},
};
use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use hyper::server::conn::http1;
use hyper_util::{
    rt::{TokioIo, TokioTimer},
    service::TowerToHyperService,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use serde::Deserialize;
use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    process::ExitCode,
    sync::Arc,
    time::Duration,
};
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::{sleep, timeout},
};

const LONGEST_ORDER: u64 = 4 * 1024;
const LONGEST_BODY: usize = 1024 * 1024;
const CALLS_AT_ONCE: usize = 16;
const CONNECTIONS_AT_ONCE: usize = 64;
/// So many wrong keys wait their second at once; further ones are turned away without a wait, and hold up nobody.
const WAITING_AT_ONCE: usize = 8;
const WRONG_KEY_WAIT: Duration = Duration::from_secs(1);

/// The one line SimpMusic says. Arguments and the environment are for every program to read, so nothing stands there.
#[derive(Deserialize)]
struct Order {
    listen: u16,
    key: String,
    token: String,
    port: u16,
}

struct Gate {
    key: String,
    /// For a request with all that belongs to it. A call gives up before, and says so.
    patience: Duration,
    calls: Semaphore,
    waiting: Semaphore,
}

/// Ends when SimpMusic closes stdin, which its own end does too.
pub async fn run(data: Option<PathBuf>, timing: Timing, loopback: bool) -> ExitCode {
    let mut input = BufReader::new(tokio::io::stdin());
    let mut line = String::new();
    let _ = (&mut input).take(LONGEST_ORDER).read_line(&mut line).await;
    let order: Option<Order> = serde_json::from_str(&line).ok();
    let Some(order) =
        order.filter(|order| order.listen > 0 && !order.key.is_empty() && is_token(&order.token))
    else {
        println!("failed");
        return ExitCode::SUCCESS;
    };
    let address = if loopback {
        Ipv4Addr::LOCALHOST
    } else {
        Ipv4Addr::UNSPECIFIED
    };
    let listener = match listen(SocketAddr::from((address, order.listen))).await {
        Ok(listener) => listener,
        Err(error) => {
            let is_taken = error.kind() == io::ErrorKind::AddrInUse;
            println!("{}", if is_taken { "port-taken" } else { "failed" });
            return ExitCode::SUCCESS;
        }
    };
    println!("listening");

    let endpoint = Endpoint {
        port: order.port,
        token: order.token,
    };
    let upstream = Arc::new(Upstream::new(data, Some(endpoint), None, timing));
    let gate = Arc::new(Gate {
        key: order.key,
        patience: timing.deadline * 2,
        calls: Semaphore::new(CALLS_AT_ONCE),
        waiting: Semaphore::new(WAITING_AT_ONCE),
    });
    // A LAN address or the name of a tunnel stands in Host. A page that rebinds DNS to get here has no key.
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(LONGEST_BODY)
        .disable_allowed_hosts();
    let sessions = Arc::new(NeverSessionManager::default());
    let service = StreamableHttpService::new(
        move || Ok(Server::new(upstream.clone(), true)),
        sessions,
        config,
    );
    let router = Router::new()
        .route_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(gate, admit));
    let parent_is_gone = async {
        let mut rest = [0; 256];
        while input.read(&mut rest).await.is_ok_and(|read| read > 0) {}
    };
    tokio::select! {
        () = serve(listener, router) => ExitCode::FAILURE,
        () = parent_is_gone => ExitCode::SUCCESS,
    }
}

/// On macOS a port that another program has on one address only can still be had on all of them, so somebody who
/// answers there counts as well.
async fn listen(address: SocketAddr) -> io::Result<TcpListener> {
    let asked = TcpStream::connect((Ipv4Addr::LOCALHOST, address.port()));
    if let Ok(Ok(_)) = timeout(Duration::from_millis(500), asked).await {
        return Err(io::ErrorKind::AddrInUse.into());
    }
    TcpListener::bind(address).await
}

/// Like axum::serve, which gives hyper no clock: a device that goes to sleep would keep its connection for good, and
/// one day there would be none left.
async fn serve(listener: TcpListener, router: Router) {
    let mut http = http1::Builder::new();
    // With a clock, hyper hangs up on whoever sends no request for 30 s.
    http.timer(TokioTimer::new());
    let places = Arc::new(Semaphore::new(CONNECTIONS_AT_ONCE));
    while let Ok(place) = places.clone().acquire_owned().await {
        let Ok((stream, _)) = listener.accept().await else {
            sleep(Duration::from_millis(100)).await;
            continue;
        };
        let service = TowerToHyperService::new(router.clone());
        let connection = http.serve_connection(TokioIo::new(stream), service);
        tokio::spawn(async move {
            let _ = connection.await;
            drop(place);
        });
    }
}

async fn admit(State(gate): State<Arc<Gate>>, request: Request, next: Next) -> Response {
    // Only pages in a browser send it, and none of them has business here.
    if request.headers().contains_key(header::ORIGIN) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !gate.knows(request.headers()) {
        if let Ok(_place) = gate.waiting.try_acquire() {
            sleep(WRONG_KEY_WAIT).await;
        }
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(_place) = gate.calls.try_acquire() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    timeout(gate.patience, next.run(request))
        .await
        .unwrap_or_else(|_| StatusCode::REQUEST_TIMEOUT.into_response())
}

impl Gate {
    fn knows(&self, headers: &HeaderMap) -> bool {
        let shown = headers
            .get(header::AUTHORIZATION)
            .map(|value| value.as_bytes());
        let key = shown.and_then(|value| value.strip_prefix(b"Bearer "));
        key.is_some_and(|key| key.ct_eq(self.key.as_bytes()).into())
    }
}

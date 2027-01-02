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

use hmac::{Hmac, Mac};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, body::Bytes, client::conn::http1, header};
use hyper_util::rt::TokioIo;
use rmcp::model::JsonObject;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::{
    fs, io,
    net::Ipv4Addr,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};
use tokio::{
    net::TcpStream,
    sync::watch,
    task::{JoinHandle, spawn_blocking},
    time::{Instant, sleep, timeout, timeout_at},
};

pub const OFF: &str =
    "AI apps are turned off in SimpMusic. Turn them on in SimpMusic: Settings, AI.";
pub const STOPPED: &str = "SimpMusic stopped answering. Try again.";
const BROKEN: &str = "SimpMusic could not read the AI apps file.";
const NOT_STARTED: &str = "SimpMusic did not start. Open it and try again.";
const DEV_CLOSED: &str = "Start SimpMusic first.";

pub type Starter = Arc<dyn Fn() -> bool + Send + Sync>;

#[derive(Clone, Copy)]
pub struct Timing {
    pub deadline: Duration,
    pub startup: Duration,
    pub poll: Duration,
    pub watch: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            // AI apps give up after a minute. The user has 45 seconds of it to answer what a change asks.
            deadline: Duration::from_secs(58),
            startup: Duration::from_secs(20),
            poll: Duration::from_millis(250),
            watch: Duration::from_secs(2),
        }
    }
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolRecord {
    pub name: String,
    pub title: String,
    pub description: String,
    pub input_schema: JsonObject,
    pub read_only: bool,
    pub destructive: bool,
}

#[derive(Deserialize, PartialEq)]
pub struct Endpoint {
    pub port: u16,
    pub token: String,
}

#[derive(Deserialize)]
pub struct Manifest {
    run: String,
    port: Option<u16>,
    token: Option<String>,
    pub tools: Vec<ToolRecord>,
}

impl Manifest {
    fn endpoint(&self) -> Option<(u16, &str)> {
        Some((self.port?, self.token.as_deref()?))
    }
}

#[derive(Serialize)]
pub struct Call<'a> {
    pub name: &'a str,
    pub arguments: &'a JsonObject,
    pub caller: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub text: String,
    pub is_error: bool,
}

#[derive(Clone)]
struct Launch {
    expires: Instant,
    started: watch::Receiver<Option<bool>>,
}

pub struct Upstream {
    file: Option<PathBuf>,
    door: Option<Endpoint>,
    starter: Option<Starter>,
    launch: Mutex<Option<Launch>>,
    pub timing: Timing,
}

impl Upstream {
    pub fn new(
        data: Option<PathBuf>,
        door: Option<Endpoint>,
        starter: Option<Starter>,
        timing: Timing,
    ) -> Self {
        Self {
            file: data.map(|dir| dir.join("ai-tools.json")),
            door,
            starter,
            launch: Mutex::default(),
            timing,
        }
    }

    pub fn enabled(&self) -> bool {
        self.file
            .as_ref()
            .is_some_and(|file| match fs::metadata(file) {
                Ok(_) => true,
                Err(e) => e.kind() != io::ErrorKind::NotFound,
            })
    }

    pub fn stamp(&self) -> io::Result<Option<(SystemTime, u64)>> {
        let Some(file) = &self.file else {
            return Ok(None);
        };
        match fs::metadata(file) {
            Ok(meta) => Ok(Some((meta.modified()?, meta.len()))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn read(&self) -> Result<Option<Manifest>, &'static str> {
        let Some(file) = &self.file else {
            return Ok(None);
        };
        for attempt in 0..4 {
            match fs::read(file) {
                Ok(bytes) => {
                    if let Ok(manifest) = serde_json::from_slice(&bytes) {
                        return Ok(Some(manifest));
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(_) => (),
            }
            if attempt != 3 {
                sleep(Duration::from_millis(25)).await;
            }
        }
        Err(BROKEN)
    }

    async fn required_file(&self) -> Result<Manifest, &'static str> {
        self.read().await?.ok_or(OFF)
    }

    async fn connect(&self, manifest: &Manifest) -> Option<Link> {
        let (port, token) = if let Some(door) = &self.door {
            (door.port, door.token.as_str())
        } else {
            manifest.endpoint()?
        };
        timeout(
            Duration::from_secs(2),
            Link::verify(port, token, &manifest.run, self.door.is_some()),
        )
        .await
        .ok()
        .flatten()
    }

    fn start(&self) -> Result<Launch, &'static str> {
        let starter = self.starter.clone().ok_or(DEV_CLOSED)?;
        let mut launch = self.launch.lock().unwrap();
        if let Some(current) = launch
            .as_ref()
            .filter(|current| current.expires > Instant::now())
        {
            return Ok(current.clone());
        }
        let (started, rx) = watch::channel(None);
        let attempt = Launch {
            expires: Instant::now() + self.timing.startup,
            started: rx,
        };
        spawn_blocking(move || {
            let success = starter();
            if !success {
                eprintln!("{NOT_STARTED}");
            }
            started.send_replace(Some(success));
        });
        *launch = Some(attempt.clone());
        Ok(attempt)
    }

    async fn wait_for_start(&self) -> Result<Link, &'static str> {
        let Launch {
            expires,
            mut started,
        } = self.start()?;
        let answer = timeout_at(expires, async {
            if !started
                .wait_for(Option::is_some)
                .await
                .is_ok_and(|status| *status == Some(true))
            {
                return Err(NOT_STARTED);
            }
            loop {
                match self.read().await {
                    Ok(Some(manifest)) => {
                        if let Some(link) = self.connect(&manifest).await {
                            return Ok(link);
                        }
                    }
                    Ok(None) => return Err(OFF),
                    Err(_) => (),
                }
                sleep(self.timing.poll).await;
            }
        })
        .await
        .unwrap_or(Err(NOT_STARTED));
        if answer.is_ok() {
            let mut launch = self.launch.lock().unwrap();
            if launch
                .as_ref()
                .is_some_and(|attempt| attempt.expires == expires)
            {
                *launch = None;
            }
        }
        answer
    }

    async fn ready(&self) -> Result<Link, &'static str> {
        let first = self.required_file().await?;
        if let Some(link) = self.connect(&first).await {
            return Ok(link);
        }
        if self.door.is_some() {
            return Err(STOPPED);
        }
        let next = self.required_file().await?;
        if (next.run != first.run || next.endpoint() != first.endpoint())
            && let Some(link) = self.connect(&next).await
        {
            return Ok(link);
        }
        self.wait_for_start().await
    }

    pub async fn call(&self, call: Call<'_>) -> Result<Answer, &'static str> {
        // Sent once, whatever comes of it: by a second time something else may be playing.
        self.ready().await?.call(&call).await
    }
}

struct Link {
    sender: http1::SendRequest<Full<Bytes>>,
    driver: JoinHandle<()>,
    host: String,
    auth: header::HeaderValue,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.driver.abort();
    }
}

#[derive(Deserialize)]
struct Hello {
    run: String,
    proof: String,
}

impl Link {
    async fn verify(port: u16, token: &str, run: &str, door: bool) -> Option<Self> {
        if port == 0 || !is_token(token) {
            return None;
        }
        let mut auth = header::HeaderValue::from_str(&format!("Bearer {token}")).ok()?;
        auth.set_sensitive(true);
        let mut random = [0; 32];
        getrandom::fill(&mut random).ok()?;
        let nonce = hex(&random);
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await.ok()?;
        let (sender, conn) = http1::handshake(TokioIo::new(stream)).await.ok()?;
        let driver = tokio::spawn(async move {
            let _ = conn.await;
        });
        let mut link = Self {
            sender,
            driver,
            host: format!("127.0.0.1:{port}"),
            auth,
        };
        let request = link
            .post(
                "/ai-tools/hello",
                &serde_json::json!({"nonce":nonce,"door":door}),
            )
            .ok()?;
        let response = link.sender.send_request(request).await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let bytes = Limited::new(response.into_body(), 16 * 1024)
            .collect()
            .await
            .ok()?
            .to_bytes();
        let hello: Hello = serde_json::from_slice(&bytes).ok()?;
        if hello.run != run {
            return None;
        }
        let proof = unhex(&hello.proof)?;
        let mut mac = Hmac::<Sha256>::new_from_slice(token.as_bytes()).ok()?;
        mac.update(b"simpmusic-ai-tools\n");
        mac.update(hello.run.as_bytes());
        mac.update(b"\n");
        mac.update(nonce.as_bytes());
        mac.verify_slice(&proof).ok()?;
        Some(link)
    }

    fn post(
        &self,
        path: &'static str,
        value: &impl Serialize,
    ) -> Result<Request<Full<Bytes>>, &'static str> {
        let body = serde_json::to_vec(value).map_err(|_| STOPPED)?;
        Request::post(path)
            .header(header::HOST, &self.host)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Full::new(Bytes::from(body)))
            .map_err(|_| STOPPED)
    }

    async fn call(mut self, call: &Call<'_>) -> Result<Answer, &'static str> {
        let mut request = self.post("/ai-tools/call", call)?;
        let headers = request.headers_mut();
        headers.insert(header::AUTHORIZATION, self.auth.clone());
        // No "Connection: close": Ktor reads no further then, and never finds out that this end has hung up. The link
        // ends with this function, and a change that still waits for the user's yes has to go with it.
        let response = self
            .sender
            .send_request(request)
            .await
            .map_err(|_| STOPPED)?;
        if !response.status().is_success() {
            return Err(STOPPED);
        }
        let body = response
            .into_body()
            .collect()
            .await
            .map_err(|_| STOPPED)?
            .to_bytes();
        serde_json::from_slice(&body).map_err(|_| STOPPED)
    }
}

pub fn is_token(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn hex(bytes: &[u8; 32]) -> String {
    let digits = b"0123456789abcdef";
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push(digits[usize::from(b >> 4)] as char);
        s.push(digits[usize::from(b & 15)] as char);
    }
    s
}

fn unhex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut bytes = [0; 32];
    for (out, pair) in bytes.iter_mut().zip(s.as_bytes().as_chunks::<2>().0) {
        let high = (pair[0] as char).to_digit(16)?;
        let low = (pair[1] as char).to_digit(16)?;
        *out = (high * 16 + low) as u8;
    }
    Some(bytes)
}

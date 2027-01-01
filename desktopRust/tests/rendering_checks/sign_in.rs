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

//! Signing in, the saved accounts, and the two kinds of sync with a phone, over a server that answers as told.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    dialogs,
    nav::{self, Route},
    pages::settings::Outside,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const SIZE: (u32, u32) = (1000, 700);
const WIDE: (u32, u32) = (1500, 860);
const COOKIE: &str = "SAPISID=example; __Secure-3PSID=example";

/// What the server says next.
#[derive(Default)]
struct Says {
    /// Answers about browsers wait while this is set.
    held: AtomicBool,
    profiles: Mutex<Option<Value>>,
    signed_in: Mutex<Value>,
    accounts: Mutex<Value>,
}

impl Says {
    fn wait(&self) {
        let until = Instant::now() + Duration::from_secs(8);
        while self.held.load(Ordering::Acquire) && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
        }
    }
    fn answer(&self, path: &str) -> Option<(&'static str, Value)> {
        let ok = |value: Value| Some(("200 OK", value));
        match path.split('?').next()? {
            "/browser-login/profiles" => {
                self.wait();
                match self.profiles.lock().unwrap().clone() {
                    Some(profiles) => ok(profiles),
                    None => Some(("500 Internal Server Error", json!({"error":"No browsers"}))),
                }
            }
            "/browser-login/import" | "/accounts/sign-in" => {
                self.wait();
                ok(self.signed_in.lock().unwrap().clone())
            }
            "/accounts" => ok(self.accounts.lock().unwrap().clone()),
            "/settings/discord/oauth" => ok(json!({"enabled":false})),
            "/settings/discord/complete" => ok(json!({"enabled":true})),
            _ => None,
        }
    }
}

/// What sends the cookie or the token pasted by hand; before it stands Cancel.
const SET: (&str, usize) = ("dialog-action", 1);

struct Stage {
    screen: Screen,
    fixture: Arc<Fixture>,
    says: Arc<Says>,
    size: (u32, u32),
}

impl Stage {
    fn new(size: (u32, u32)) -> Result<Self> {
        let says = Arc::new(Says::default());
        let server = says.clone();
        let (mut screen, fixture, _) =
            Screen::serving("sign-in", size, move |path, _| server.answer(path))?;
        screen.shown("home-account")?;
        Ok(Self {
            screen,
            fixture,
            says,
            size,
        })
    }

    fn picture(&mut self, name: &str) -> Result<()> {
        for _ in 0..4 {
            self.screen.app.advance_clock(Duration::from_millis(400));
            self.screen.draw()?;
        }
        self.screen.capture(name, self.size)
    }

    fn open(&mut self, route: Route, page: &'static str) -> Result<()> {
        self.screen.update(|_, cx| nav::open(route, cx))?;
        self.screen.shown(page)?;
        // The page slides in, and takes no click before it is there.
        self.screen.app.advance_clock(Duration::from_millis(600));
        self.screen.draw()
    }

    fn at(&mut self, route: Route) -> Result<()> {
        self.screen
            .wait(&format!("{route:?} to be in front"), |s| {
                s.update(|_, cx| nav::current(cx) == route)
            })?;
        self.screen.app.advance_clock(Duration::from_millis(600));
        self.screen.draw()
    }

    /// Brings something of the sign-in page to where it can be seen and pressed.
    fn find(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} on the page"), |s| {
            let place = s.bounds(id.clone())?;
            let by = match place.map(|it| (it.top(), it.bottom())) {
                Some((_, bottom)) if bottom > px(SIZE.1 as f32 - 20.) => -120.,
                Some((top, _)) if top < px(80.) => 120.,
                Some(_) => return Ok(true),
                None => return Ok(false),
            };
            s.update(|w, cx| {
                w.scroll("login-page", ScrollDelta::Pixels(point(px(0.), px(by))), cx)
            })?;
            Ok(false)
        })
    }

    fn event(&self, event: Value) {
        self.screen.event(serde_json::from_value(event).unwrap());
    }

    fn sent(&mut self, route: &'static str, count: usize) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{count} of {route}"), |_| {
            Ok(fixture.count(route) == count)
        })
    }

    fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} to go"), |s| {
            s.app.advance_clock(Duration::from_millis(100));
            Ok(s.bounds(id.clone())?.is_none())
        })
    }

    fn says(&mut self, text: &str) -> Result<()> {
        self.screen.wait(&format!("the toast {text:?}"), |s| {
            s.update(|w, _| {
                w.try_find("toast")
                    .is_some_and(|it| it.label() == Some(text))
            })
        })
    }

    fn outside(&mut self) -> Result<Vec<String>> {
        self.screen
            .update(|_, cx| std::mem::take(&mut cx.default_global::<Outside>().links))
    }

    fn type_in(&mut self, text: &str) -> Result<()> {
        self.screen.click("field-body")?;
        self.screen.update(|w, cx| w.input(text, cx))?;
        self.screen.draw()
    }

    /// Whether the dialog for a pasted cookie has nothing it could send.
    fn nothing_to_set(&mut self) -> Result<bool> {
        self.screen.update(|w, _| {
            w.try_find(SET)
                .is_some_and(|set| set.disabled() == Some(true))
        })
    }

    /// The answer to the next sign-in, let go only when `during` has been looked at.
    fn signing(
        &mut self,
        press: impl Into<ElementId>,
        answer: Value,
        during: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        *self.says.signed_in.lock().unwrap() = answer;
        self.says.held.store(true, Ordering::Release);
        self.screen.click(press)?;
        self.screen.draw()?;
        let looked = during(self);
        self.says.held.store(false, Ordering::Release);
        looked
    }
}

fn profile(id: &str, browser: &str, name: &str, status: &str) -> Value {
    json!({"id":id,"browser":browser,"name":name,"status":status,"keychain":browser == "Chrome"})
}

fn browsers() -> Value {
    json!([
        profile("a", "Chrome", "Personal", "COOKIES_FOUND"),
        profile("b", "Chrome", "Work", "NO_COOKIES"),
        profile("c", "Firefox", "default-release", "UNREADABLE"),
        profile("d", "Opera", "Default", "UNSUPPORTED"),
        profile("e", "Safari", "Default", "PERMISSION_REQUIRED"),
    ])
}

pub fn run() -> Result<()> {
    let mut stage = Stage::new(SIZE)?;
    from_a_browser(&mut stage)?;
    nothing_to_choose(&mut stage)?;
    by_hand(&mut stage)?;
    saved_accounts(&mut stage)?;
    another_account(&mut stage)?;
    from_a_phone(&mut stage)?;
    paired_phones(&mut stage)?;
    what_the_server_asks(&mut stage)?;
    other_looks()
}

/// The import is on its way from the press on, and the notice over it only has to be closed.
fn told(stage: &mut Stage, imports: usize, picture: Option<&str>) -> Result<()> {
    stage.sent("/browser-login/import", imports)?;
    stage.screen.shown("alert-dialog-surface")?;
    if let Some(name) = picture {
        stage.picture(name)?;
    }
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.gone("alert-dialog-surface")
}

fn from_a_browser(stage: &mut Stage) -> Result<()> {
    *stage.says.profiles.lock().unwrap() = Some(browsers());
    stage.says.held.store(true, Ordering::Release);
    stage.open(Route::Login, "login-page")?;
    stage.picture("youtube-loading")?;
    stage.says.held.store(false, Ordering::Release);
    stage.find("profile-a")?;
    stage.picture("youtube-browsers")?;
    ensure!(
        stage.screen.bounds("profile-d")?.is_none(),
        "a profile that cannot be read has a row that can be pressed"
    );

    // While it is read nothing else can be started, the dialog for a pasted cookie included.
    stage.signing(
        "profile-a",
        json!({"accepted":false,"failure":"FILE_ACCESS_DENIED"}),
        |stage| {
            told(stage, 1, Some("youtube-notice"))?;
            stage.picture("youtube-importing")?;
            ensure!(
                stage.screen.bounds("profile-a")?.is_none(),
                "still a button"
            );
            stage.screen.click("login-developer")?;
            stage.screen.draw()?;
            ensure!(stage.screen.bounds("login-manual-value")?.is_none());
            Ok(())
        },
    )?;
    ensure!(
        stage.fixture.body("/browser-login/import")
            == Some(
                json!({"service":"youtube","profile":profile("a", "Chrome", "Personal", "COOKIES_FOUND")})
            )
    );
    stage.find("login-problem")?;
    if cfg!(target_os = "macos") {
        // Denied the file, the row now opens the settings that allow it, and the list is read again after them.
        let access = |id: &'static str| (ElementId::from(id), "access");
        stage.find(access("profile-a"))?;
        stage.picture("youtube-file-denied")?;
        let before = stage.fixture.count("/browser-login/profiles");
        stage.find("profile-a")?;
        stage.screen.click("profile-a")?;
        stage.find(access("profile-e"))?;
        stage.screen.click(access("profile-e"))?;
        ensure!(
            stage.outside()?
                == ["x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles"; 2],
            "a click on the button in a row opens the settings once"
        );
        ensure!(stage.fixture.count("/browser-login/import") == 1);
        back_from_settings(stage)?;
        stage.sent("/browser-login/profiles", before + 1)?;
        stage.gone("login-problem")?;
        back_from_settings(stage)?;
        ensure!(
            stage.fixture.count("/browser-login/profiles") == before + 1,
            "a window that only came to the front read the browsers again"
        );
    }

    stage.find("profile-a")?;
    stage.signing(
        "profile-a",
        json!({"accepted":false,"failure":null}),
        |stage| told(stage, 2, None),
    )?;
    stage.find("login-problem")?;
    stage.picture("youtube-rejected")?;
    stage.find("login-refresh")?;
    stage.screen.click("login-refresh")?;
    stage.gone("login-problem")?;
    // Signed in before the notice was read: the page stays under it until it is closed.
    stage.find("profile-a")?;
    stage.signing("profile-a", json!({"accepted":true,"failure":null}), |_| {
        Ok(())
    })?;
    stage.screen.shown("profile-a")?;
    let at = stage.screen.update(|_, cx| nav::current(cx))?;
    ensure!(at == Route::Login, "gone from under the notice: {at:?}");
    told(stage, 3, None)?;
    stage.says("Login success")?;
    stage.at(Route::Home)?;

    // Pressing the profile was the decision: Escape closes the notice alone, and leaving the page stops nothing.
    stage.open(Route::Login, "login-page")?;
    stage.find("profile-a")?;
    let signed_in = json!({"accepted":true,"failure":null});
    stage.signing("profile-a", signed_in, |stage| {
        stage.sent("/browser-login/import", 4)?;
        stage.screen.shown("alert-dialog-surface")?;
        stage.screen.update(|w, cx| w.press("escape", cx))?;
        stage.gone("alert-dialog-surface")?;
        stage.screen.click("back")?;
        stage.at(Route::Home)
    })?;
    stage.says("Login success")
}

/// Another window comes to the front, and then this one again.
fn back_from_settings(stage: &mut Stage) -> Result<()> {
    struct Other;
    impl Render for Other {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Empty
        }
    }
    let other = stage
        .screen
        .app
        .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| Other))?;
    stage.screen.draw()?;
    stage.screen.update(|w, _| w.activate_window())?;
    stage.screen.draw()?;
    stage
        .screen
        .app
        .update_window(other.into(), |_, w, _| w.remove_window())?;
    stage.screen.draw()
}

fn nothing_to_choose(stage: &mut Stage) -> Result<()> {
    *stage.says.profiles.lock().unwrap() = None;
    stage.open(Route::Login, "login-page")?;
    stage.find("login-problem")?;
    stage.picture("youtube-unreadable")?;
    *stage.says.profiles.lock().unwrap() = Some(json!([]));
    stage.find("login-refresh")?;
    stage.screen.click("login-refresh")?;
    stage.screen.shown("login-guide")?;
    stage.picture("youtube-guide")?;
    stage.screen.click("login-guide-open")?;
    ensure!(
        stage.outside()? == ["https://www.simpmusic.org/blogs/en/how-to-log-in-on-desktop-app"]
    );
    stage.screen.click("back")?;
    stage.at(Route::Home)
}

fn by_hand(stage: &mut Stage) -> Result<()> {
    *stage.says.profiles.lock().unwrap() = Some(browsers());
    stage.open(Route::Login, "login-page")?;
    stage.screen.click("login-developer")?;
    stage.screen.shown("login-manual-value")?;
    stage.picture("youtube-by-hand")?;
    ensure!(stage.nothing_to_set()?, "nothing was pasted yet");
    stage.type_in(COOKIE)?;
    stage.signing(SET, json!({"accepted":false,"failure":null}), |stage| {
        stage.says("Processing")?;
        stage.gone("login-manual-value")
    })?;
    stage.says("Login failed")?;
    ensure!(
        stage.fixture.body("/accounts/sign-in")
            == Some(json!({"service":"youtube","value":COOKIE}))
    );
    // What was pasted is not there any more when the dialog comes back.
    stage.screen.click("login-developer")?;
    stage.screen.shown("login-manual-value")?;
    ensure!(stage.nothing_to_set()?, "the cookie is still there");
    stage.type_in(COOKIE)?;
    stage.signing(SET, json!({"accepted":true,"failure":null}), |_| Ok(()))?;
    stage.says("Login success")?;
    stage.at(Route::Home)?;

    // Spotify's page has its own cookie, and a sheet over the ones of a web view it does not have here.
    stage.open(Route::SpotifyLogin, "login-page")?;
    stage.find("profile-a")?;
    stage.picture("spotify-browsers")?;
    stage.screen.click("login-cookies")?;
    stage.picture("spotify-cookies")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.screen.app.advance_clock(Duration::from_millis(500));
    stage.screen.draw()?;
    stage.screen.click("login-developer")?;
    stage.screen.shown("login-manual-value")?;
    stage.type_in("example")?;
    stage.signing(SET, json!({"accepted":true,"failure":null}), |_| Ok(()))?;
    stage.at(Route::Home)?;
    ensure!(
        stage.fixture.body("/accounts/sign-in")
            == Some(json!({"service":"spotify","value":"example"}))
    );

    // A build without a Discord application takes a token, and says so with the same guide.
    stage.open(Route::DiscordLogin, "account-login-page")?;
    stage.screen.shown("login-guide")?;
    stage.picture("discord-token")?;
    stage.screen.click("login-developer")?;
    stage.screen.shown("login-manual-value")?;
    stage.type_in("example")?;
    stage.screen.click(SET)?;
    stage.says("Login success")?;
    stage.at(Route::Home)?;
    ensure!(stage.fixture.body("/settings/discord/complete") == Some(json!({"value":"example"})));
    Ok(())
}

fn accounts() -> Value {
    json!([
        {"email":"one@example.com","name":"First listener","thumbnail":"","inUse":true},
        {"email":"two@example.com","name":"Người nghe thứ hai","thumbnail":"","inUse":false},
    ])
}

fn saved_accounts(stage: &mut Stage) -> Result<()> {
    *stage.says.accounts.lock().unwrap() = accounts();
    let open = |stage: &mut Stage| -> Result<()> {
        stage.screen.update(dialogs::accounts)?;
        stage.screen.shown("accounts-surface")
    };
    open(stage)?;
    stage.screen.shown("account-two@example.com")?;
    stage.picture("accounts")?;
    let (first, second) = (
        stage.screen.bounds("account-one@example.com")?,
        stage.screen.bounds("account-two@example.com")?,
    );
    ensure!(first.zip(second).is_some_and(|(a, b)| a.bottom() < b.top()));
    // It closes by its own buttons only.
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.picture("accounts")?;
    stage.screen.click("account-two@example.com")?;
    stage.sent("/accounts/use", 1)?;
    stage.sent("/accounts", 2)?;
    ensure!(stage.fixture.body("/accounts/use") == Some(json!({"email":"two@example.com"})));

    stage.screen.click("accounts-log-out")?;
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("accounts-log-out")?;
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.gone("alert-dialog-surface")?;
    ensure!(stage.fixture.count("/accounts/log-out") == 0);
    stage.screen.click("accounts-log-out")?;
    stage.screen.shown("alert-dialog-surface")?;
    stage.screen.click(("dialog-action", 1_usize))?;
    stage.sent("/accounts/log-out", 1)?;
    stage.gone("accounts-surface")?;

    *stage.says.accounts.lock().unwrap() = json!([]);
    open(stage)?;
    stage.picture("accounts-none")?;
    stage.screen.click("accounts-guest")?;
    stage.gone("accounts-surface")?;
    stage.sent("/accounts/use", 2)?;
    ensure!(stage.fixture.body("/accounts/use") == Some(json!({"email":null})));
    open(stage)?;
    stage.screen.click("accounts-close")?;
    stage.gone("accounts-surface")?;
    open(stage)?;
    stage.screen.click("accounts-add")?;
    stage.at(Route::Login)?;
    stage.screen.click("back")?;
    stage.at(Route::Home)
}

/// Home, the sidebar and the Library read again when another account is in use, wherever that was decided.
fn another_account(stage: &mut Stage) -> Result<()> {
    let (home, library) = (
        stage.fixture.count("/home"),
        stage.fixture.count("/library"),
    );
    stage.event(json!({"type":"account"}));
    stage.sent("/home", home + 1)?;
    stage.sent("/library", library + 1)?;
    stage.open(Route::Library, "library-bar")?;
    // It reads more than once as it opens; what counts is that it reads again after that.
    let mut read = 0;
    let fixture = stage.fixture.clone();
    let mut quiet = 0;
    stage.screen.wait("the Library to have read", |_| {
        let now = fixture.count("/library/overview");
        quiet = if now == read { quiet + 1 } else { 0 };
        read = now;
        Ok(read > 0 && quiet > 20)
    })?;
    stage.event(json!({"type":"account"}));
    stage.screen.wait("the Library to read again", |_| {
        Ok(fixture.count("/library/overview") > read)
    })?;
    stage.screen.update(|_, cx| nav::back(cx))?;
    stage.at(Route::Home)
}

/// A code of the size a real link needs, though it says nothing.
fn invite(selected: usize) -> Value {
    let side = 45_usize;
    let finder = |x: usize, y: usize| {
        let edge = |at: usize| at == 2 || at == 8;
        let middle = |at: usize| (4..=6).contains(&at);
        (2..=8).contains(&x)
            && (2..=8).contains(&y)
            && (edge(x) || edge(y) || middle(x) && middle(y))
    };
    let last = side - 1;
    let rows: Vec<String> = (0..side)
        .map(|y| {
            (0..side)
                .map(|x| {
                    let corner = finder(x, y) || finder(last - x, y) || finder(x, last - y);
                    let near = |a: usize, b: usize| a <= 9 && b <= 9;
                    let quiet = x < 2 || y < 2 || x > last - 2 || y > last - 2;
                    let kept = near(x, y) || near(last - x, y) || near(x, last - y);
                    if corner || !quiet && !kept && (x * 7 + y * 13 + x * y) % 3 == 0 {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect()
        })
        .collect();
    let addresses = [
        json!({"interfaceName":"en0","ip":"192.0.2.10"}),
        json!({"interfaceName":"utun4","ip":"198.51.100.7"}),
    ];
    json!({"qr":rows,"selected":addresses[selected],"addresses":addresses})
}

fn login_step(step: &str, invite: Value, message: &str) -> Value {
    json!({"type":"login-sync","step":step,"invite":invite,"services":["YouTube Music","Spotify"],"message":message})
}

fn from_a_phone(stage: &mut Stage) -> Result<()> {
    let step = |step: &str| login_step(step, Value::Null, "Address already in use");
    stage.screen.update(dialogs::login_sync)?;
    stage.sent("/login-sync/start", 1)?;
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("phone-starting")?;
    stage.event(login_step("waiting", invite(0), ""));
    stage.screen.shown("qr-code")?;
    stage.picture("phone-code")?;
    stage.screen.click("sync-address-1")?;
    stage.sent("/login-sync/select", 1)?;
    ensure!(
        stage.fixture.body("/login-sync/select")
            == Some(json!({"interfaceName":"utun4","ip":"198.51.100.7"}))
    );
    stage.event(login_step("waiting", invite(1), ""));
    stage.screen.draw()?;

    // Five minutes, counted again from the phone connecting.
    stage.screen.app.advance_clock(Duration::from_secs(299));
    stage.screen.draw()?;
    stage.event(step("connected"));
    stage.gone("qr-code")?;
    stage.picture("phone-connected")?;
    stage.screen.app.advance_clock(Duration::from_secs(290));
    stage.screen.draw()?;
    ensure!(stage.fixture.count("/login-sync/expire") == 0);
    stage.screen.app.advance_clock(Duration::from_secs(15));
    stage.sent("/login-sync/expire", 1)?;
    for (name, starts) in [
        ("expired", 2),
        ("no-network", 3),
        ("failed", 4),
        ("rejected", 5),
    ] {
        stage.event(step(name));
        stage.picture(&format!("phone-{name}"))?;
        stage.screen.click(("dialog-action", 0_usize))?;
        stage.sent("/login-sync/start", starts)?;
    }
    ensure!(stage.fixture.count("/login-sync/stop") == 0);
    stage.event(step("done"));
    stage.sent("/login-sync/stop", 1)?;
    stage.picture("phone-done")?;
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.gone("alert-dialog-surface")?;
    stage.sent("/login-sync/stop", 2)
}

fn phones(pairing: Value, problem: Option<&str>, settings: bool) -> Value {
    json!({"type":"library-sync","problem":problem,"pairing":pairing,
        "peers":[{"id":"1","name":"Nothing Phone","os":"Android 17","lastSyncAt":0},{"id":"2","name":"iPhone","os":"iOS 26","lastSyncAt":null}],
        "settings":settings.then(|| json!({"fromName":"Nothing Phone","keys":["lyrics_provider","quality"]}))})
}

fn pairing(step: &str, invite: Value, problem: Option<&str>) -> Value {
    json!({"step":step,"invite":invite,"name":"iPhone","problem":problem,"message":"Permission denied"})
}

fn paired_phones(stage: &mut Stage) -> Result<()> {
    let idle = || pairing("idle", Value::Null, None);
    // With no phone yet it goes straight to the code.
    stage.screen.update(dialogs::library_sync)?;
    stage.sent("/library-sync/pair", 1)?;
    stage.sent("/library-sync/check-network", 1)?;
    let mut alone = phones(pairing("waiting", invite(0), None), None, false);
    alone["peers"] = json!([]);
    stage.event(alone);
    stage.screen.shown("qr-code")?;
    stage.picture("library-code")?;
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.gone("alert-dialog-surface")?;
    stage.sent("/library-sync/stop-pairing", 1)?;

    stage.event(phones(idle(), None, true));
    stage.screen.draw()?;
    stage.screen.update(dialogs::library_sync)?;
    stage.screen.shown("peer-1-remove")?;
    stage.picture("library-phones")?;
    ensure!(
        stage.fixture.count("/library-sync/pair") == 1,
        "a paired phone's list gave way to a code"
    );
    stage.screen.click("sync-settings-leave")?;
    stage.sent("/library-sync/settings", 1)?;
    ensure!(stage.fixture.body("/library-sync/settings") == Some(json!({"enabled":false})));

    stage.event(phones(idle(), Some("WINDOWS_PUBLIC_NETWORK"), false));
    stage.screen.shown("sync-problem")?;
    stage.picture("library-windows")?;
    stage.screen.click("sync-problem-fix")?;
    ensure!(stage.outside()? == ["ms-settings:network-status"]);
    stage.event(phones(idle(), Some("PORT_IN_USE"), false));
    stage.picture("library-port")?;

    stage.screen.click("peer-1-remove")?;
    stage.picture("library-remove")?;
    ensure!(stage.fixture.count("/library-sync/remove") == 0);
    // The question stands over the list and has the same two places for its buttons.
    let question = |stage: &mut Stage, button: usize| -> Result<()> {
        let at = stage.screen.update(|w, _| {
            let all = w.find_all(("dialog-action", button));
            all.iter()
                .map(|it| it.bounds().center())
                .min_by(|a, b| a.y.partial_cmp(&b.y).unwrap())
        })?;
        let at = at.expect("the question's buttons");
        stage.screen.update(|w, cx| {
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })?;
        stage.screen.draw()
    };
    question(stage, 1)?;
    stage.sent("/library-sync/remove", 1)?;
    ensure!(stage.fixture.body("/library-sync/remove") == Some(json!({"id":"1"})));
    stage.screen.app.advance_clock(Duration::from_millis(500));
    stage.screen.draw()?;

    // From the code of another phone Cancel goes back to the list.
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.sent("/library-sync/pair", 2)?;
    stage.event(phones(pairing("waiting", invite(1), None), None, false));
    stage.screen.shown("qr-code")?;
    stage.screen.click("sync-address-0")?;
    stage.sent("/library-sync/select", 1)?;
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.sent("/library-sync/stop-pairing", 2)?;
    ensure!(stage.screen.bounds("alert-dialog-surface")?.is_some());
    for (name, state) in [
        ("paired", pairing("paired", Value::Null, None)),
        ("failed", pairing("failed", Value::Null, Some("FAILED"))),
        (
            "port-taken",
            pairing("failed", Value::Null, Some("PORT_IN_USE")),
        ),
        ("no-network", pairing("no-network", Value::Null, None)),
        ("starting", pairing("starting", Value::Null, None)),
    ] {
        stage.event(phones(state, None, false));
        stage.picture(&format!("library-{name}"))?;
    }
    stage.event(phones(idle(), None, true));
    stage.screen.shown("sync-settings-apply")?;
    stage.screen.click("sync-settings-apply")?;
    stage.sent("/library-sync/settings", 2)?;
    ensure!(stage.fixture.body("/library-sync/settings") == Some(json!({"enabled":true})));
    stage.gone("alert-dialog-surface")
}

fn what_the_server_asks(stage: &mut Stage) -> Result<()> {
    let logins = |from: Option<&str>| json!({"type":"pending-logins","fromName":from,"services":["YouTube Music","Last.fm"]});
    stage.event(logins(Some("Nothing Phone")));
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("logins-from-phone")?;
    // Only an answer closes it, and only once the server has heard it.
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.picture("logins-from-phone")?;
    ensure!(stage.screen.bounds("alert-dialog-surface")?.is_some());
    stage.screen.click(("dialog-action", 1_usize))?;
    stage.sent("/library-sync/logins", 1)?;
    ensure!(stage.fixture.body("/library-sync/logins") == Some(json!({"enabled":true})));
    stage.event(logins(None));
    stage.gone("alert-dialog-surface")?;

    let expired = json!({"type":"session-expired","expired":true});
    stage.event(expired.clone());
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("session-expired")?;
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.sent("/accounts/session-seen", 1)?;
    stage.gone("alert-dialog-surface")?;
    ensure!(
        stage
            .screen
            .update(|_, cx| nav::current(cx) == Route::Home)?
    );
    stage.event(expired);
    stage.screen.shown("alert-dialog-surface")?;
    stage.screen.click(("dialog-action", 1_usize))?;
    stage.at(Route::Login)?;
    stage.find("profile-a")?;
    ensure!(stage.fixture.count("/accounts/check-session") > 0);
    Ok(())
}

/// The same places in the light theme read from right to left, with glass, and in a wide window.
fn other_looks() -> Result<()> {
    for (look, size, event) in [
        (
            "light-he",
            SIZE,
            appearance("LIGHT", "he", "DEFAULT", true, false),
        ),
        (
            "wide-large",
            WIDE,
            appearance("DARK", "vi", "LARGE", false, false),
        ),
    ] {
        let mut stage = Stage::new(size)?;
        *stage.says.profiles.lock().unwrap() = Some(browsers());
        *stage.says.accounts.lock().unwrap() = accounts();
        stage.screen.event(event);
        stage.screen.draw()?;
        stage.open(Route::SpotifyLogin, "login-page")?;
        stage.find("profile-a")?;
        stage.picture(&format!("{look}-spotify"))?;
        stage.screen.click("login-developer")?;
        stage.screen.shown("login-manual-value")?;
        stage.picture(&format!("{look}-by-hand"))?;
        stage.screen.update(|w, cx| w.press("escape", cx))?;
        stage.gone("login-manual-value")?;
        *stage.says.profiles.lock().unwrap() = Some(json!([]));
        stage.find("login-refresh")?;
        stage.screen.click("login-refresh")?;
        stage.screen.shown("login-guide")?;
        stage.picture(&format!("{look}-guide"))?;
        stage.screen.click("back")?;
        stage.at(Route::Home)?;

        stage.screen.update(dialogs::accounts)?;
        stage.screen.shown("account-two@example.com")?;
        stage.picture(&format!("{look}-accounts"))?;
        stage.screen.click("accounts-close")?;
        stage.gone("accounts-surface")?;
        stage.screen.update(dialogs::login_sync)?;
        stage.event(login_step("waiting", invite(1), ""));
        stage.screen.shown("qr-code")?;
        stage.picture(&format!("{look}-phone-code"))?;
        stage.screen.click(("dialog-action", 0_usize))?;
        stage.gone("alert-dialog-surface")?;
        stage.event(phones(
            pairing("idle", Value::Null, None),
            Some("WINDOWS_PUBLIC_NETWORK"),
            true,
        ));
        stage.screen.draw()?;
        stage.screen.update(dialogs::library_sync)?;
        stage.screen.shown("peer-1-remove")?;
        stage.picture(&format!("{look}-library-phones"))?;
    }
    Ok(())
}

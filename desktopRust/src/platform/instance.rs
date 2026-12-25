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

//! One SimpMusic for each user: a second start hands its link to the one that runs and ends, as the single
//! instance guard at the top of DesktopApp.kt does.

use std::{
    collections::hash_map::RandomState,
    env,
    fs::{self, File, OpenOptions, TryLockError},
    hash::BuildHasher,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

const LOCK: &str = "desktop.lock";
const ADDRESS: &str = "desktop.instance";
const TAKEN: &str = "ok";
/// In the place of the address, by one that only has to finish.
const LEAVING: &str = "leaving";
/// How long the first one may take to answer: it can be starting itself.
const PATIENCE: Duration = Duration::from_secs(5);
const LINK_LIMIT: u64 = 16 * 1024;

pub enum Start {
    /// Nobody else runs. The file is the lock, held until it is dropped.
    First(File),
    Second(Running),
    /// There is no folder to tell from.
    Unknown,
}

/// From here on a later start waits for this one to end, rather than have it come to the front.
pub fn leave(directory: &Path) {
    let _ = publish(&directory.join(ADDRESS), LEAVING);
}

/// The SimpMusic that runs already.
pub struct Running(PathBuf);

/// The app's own folder, which the Compose app and the server use too.
pub fn directory() -> Option<PathBuf> {
    Some(env::home_dir()?.join(".simpmusic"))
}

/// The first `scheme://…` among the arguments. Any scheme: the system starts the app with every link it is
/// registered for.
pub fn link(arguments: impl IntoIterator<Item = String>) -> Option<String> {
    arguments
        .into_iter()
        .map(|argument| argument.trim().trim_matches('"').to_owned())
        .find(|argument| {
            argument.split_once("://").is_some_and(|(scheme, rest)| {
                !rest.is_empty()
                    && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                    && scheme
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"+.-".contains(&c))
            })
        })
}

/// Becomes the one that runs, or finds it. `asked` hears of every later start, with the link it brought.
pub fn claim(
    directory: &Path,
    asked: impl Fn(Option<String>) + Send + 'static,
) -> io::Result<Start> {
    fs::create_dir_all(directory)?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(directory.join(LOCK))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Ok(Start::Second(Running(directory.join(ADDRESS))));
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    // Another user of the computer can reach the port too, but not read the file.
    let token = format!(
        "{:016x}{:016x}",
        RandomState::new().hash_one(0),
        RandomState::new().hash_one(1)
    );
    publish(
        &directory.join(ADDRESS),
        &format!("{} {token}", listener.local_addr()?.port()),
    )?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if let Ok(link) = receive(&stream, &token) {
                asked(link);
            }
        }
    });
    Ok(Start::First(lock))
}

/// Replaced whole, so nobody reads half an address.
fn publish(path: &Path, address: &str) -> io::Result<()> {
    let written = path.with_extension("new");
    let _ = fs::remove_file(&written);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(&written)?.write_all(address.as_bytes())?;
    fs::rename(written, path)
}

fn receive(mut stream: &TcpStream, token: &str) -> io::Result<Option<String>> {
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    let mut lines = BufReader::new(stream.take(LINK_LIMIT)).lines();
    let mut line = || {
        lines
            .next()
            .unwrap_or(Err(io::ErrorKind::UnexpectedEof.into()))
    };
    if line()? != token {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let link = line()?;
    writeln!(stream, "{TAKEN}")?;
    Ok(Some(link).filter(|link| !link.is_empty()))
}

impl Running {
    pub fn leaving(&self) -> bool {
        fs::read_to_string(&self.0).is_ok_and(|address| address == LEAVING)
    }

    /// Brings it to the front, with the link this start was given. False when nobody answered.
    pub fn ask(&self, link: Option<&str>) -> bool {
        let deadline = Instant::now() + PATIENCE;
        loop {
            // The address may still be the last run's: only the right answer counts.
            if self.try_ask(link).is_ok_and(|taken| taken) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn try_ask(&self, link: Option<&str>) -> io::Result<bool> {
        let address = fs::read_to_string(&self.0)?;
        let (port, token) = address
            .split_once(' ')
            .and_then(|(port, token)| Some((port.parse::<u16>().ok()?, token)))
            .ok_or(io::ErrorKind::InvalidData)?;
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.set_read_timeout(Some(Duration::from_secs(1)))?;
        // A line each: a link has no line breaks of its own.
        let link = link.unwrap_or_default().lines().next().unwrap_or_default();
        write!(stream, "{token}\n{link}\n")?;
        let mut answer = String::new();
        BufReader::new(stream.take(8)).read_line(&mut answer)?;
        Ok(answer.trim_end() == TAKEN)
    }
}

#[cfg(test)]
mod tests {
    use super::{ADDRESS, Running, Start, claim, link};
    use std::{
        env, fs,
        io::{Read, Write},
        net::{Ipv4Addr, TcpStream},
        path::{Path, PathBuf},
        sync::mpsc,
        time::Duration,
    };

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                env::temp_dir().join(format!("simpmusic-instance-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn second(folder: &Path) -> Running {
        match claim(folder, |_| {}).unwrap() {
            Start::Second(running) => running,
            _ => panic!("two of them run"),
        }
    }

    #[test]
    fn a_second_start_hands_its_link_to_the_first() {
        let folder = Folder::new("handover");
        let (send, asked) = mpsc::channel();
        let Start::First(lock) = claim(&folder.0, move |link| send.send(link).unwrap()).unwrap()
        else {
            panic!("nobody else runs");
        };
        let wait = Duration::from_secs(5);
        let sign_in = "simpmusic://discord-auth?code=sample&state=sample";
        assert!(second(&folder.0).ask(Some(sign_in)));
        assert_eq!(asked.recv_timeout(wait).unwrap().as_deref(), Some(sign_in));
        // Started again without a link, it only comes to the front.
        assert!(second(&folder.0).ask(None));
        assert_eq!(asked.recv_timeout(wait).unwrap(), None);

        drop(lock);
        assert!(
            matches!(claim(&folder.0, |_| {}).unwrap(), Start::First(_)),
            "once it is gone the next start is the first"
        );
    }

    #[test]
    fn one_that_is_leaving_is_waited_for() {
        let folder = Folder::new("leaving");
        let first = claim(&folder.0, |_| {}).unwrap();
        assert!(!second(&folder.0).leaving());
        super::leave(&folder.0);
        assert!(second(&folder.0).leaving());
        drop(first);
        let _next = claim(&folder.0, |_| {}).unwrap();
        assert!(
            !second(&folder.0).leaving(),
            "the next one is there to stay"
        );
    }

    #[test]
    fn a_stranger_on_the_port_is_not_listened_to() {
        let folder = Folder::new("stranger");
        let (send, asked) = mpsc::channel();
        let _first = claim(&folder.0, move |link| send.send(link).unwrap()).unwrap();
        let address = fs::read_to_string(folder.0.join(ADDRESS)).unwrap();
        let port: u16 = address.split_once(' ').unwrap().0.parse().unwrap();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        write!(stream, "guess\nsimpmusic://analytics\n").unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        assert_eq!(answer, "");
        assert!(second(&folder.0).ask(None));
        assert_eq!(
            asked.recv_timeout(Duration::from_secs(5)).unwrap(),
            None,
            "the first to be heard is the one that knows the token"
        );
    }

    #[cfg(unix)]
    #[test]
    fn only_the_user_can_read_where_to_ask() {
        use std::os::unix::fs::PermissionsExt;
        let folder = Folder::new("private");
        let _first = claim(&folder.0, |_| {}).unwrap();
        let about = fs::metadata(folder.0.join(ADDRESS)).unwrap();
        assert_eq!(about.permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn a_link_is_told_from_the_other_arguments() {
        let found = |arguments: &[&str]| link(arguments.iter().map(|&a| a.to_owned()));
        for link in [
            "simpmusic://watch?v=4NRXx6U8ABQ",
            "wordbyword://lastfm-auth?token=sample",
            "https://simpmusic.org/app/watch?v=4NRXx6U8ABQ",
        ] {
            assert_eq!(found(&["--flag", link]).as_deref(), Some(link));
            // Windows hands the quotes of the registered command over too.
            assert_eq!(found(&[&format!("\"{link}\" ")]).as_deref(), Some(link));
        }
        assert_eq!(
            found(&["--flag", "/a/path", "://x", "1a://x", "a://"]),
            None
        );
    }
}

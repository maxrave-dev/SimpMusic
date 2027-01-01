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

//! The app's own store of pictures: the covers the user picked, and the covers of everything downloaded. The server
//! writes it (ArtworkStore.kt) and this app only reads it, before its own cache and the network are asked.

use sha2::{Digest as _, Sha256};
use std::{
    env,
    path::{Path, PathBuf},
};

/// What the address of a picked cover starts with; the name of its file follows.
pub(crate) const PICKED: &str = "simpmusic-artwork:";

/// Whether a picture can be had for this address at all.
pub(crate) fn is_picture(address: &str) -> bool {
    ["https://", "http://", "file:", PICKED]
        .iter()
        .any(|scheme| address.starts_with(scheme))
}

/// The file with the picture at this address, where the store has it.
pub(super) fn stored(address: &str) -> Option<PathBuf> {
    in_store(&env::home_dir()?.join(".simpmusic/artwork"), address)
}

fn in_store(store: &Path, address: &str) -> Option<PathBuf> {
    let file = store.join(name(address)?);
    file.is_file().then_some(file)
}

/// The name an address has in the store. ArtworkName.kt has the same rule, and both are held to the same values.
fn name(address: &str) -> Option<String> {
    if let Some(name) = picked_name(address) {
        return Some(name.into());
    }
    let picture = address
        .strip_prefix("https://")
        .or_else(|| address.strip_prefix("http://"))
        .filter(|picture| !picture.is_empty())?;
    let key = match video(picture) {
        Some(video) => format!("ytimg/{video}"),
        None if is_from(picture, "googleusercontent.com") || is_from(picture, "ggpht.com") => {
            without_size(picture).into()
        }
        None => picture.into(),
    };
    Some(
        Sha256::digest(key)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

/// Rows from before the store hold the path of a file, here or on a phone this computer is paired with.
fn picked_name(address: &str) -> Option<&str> {
    let name = match address.strip_prefix(PICKED) {
        Some(name) => name,
        None => address.strip_prefix("file:")?.rsplit('/').next()?,
    };
    let number = name.strip_prefix("cover_")?.strip_suffix(".jpg")?;
    ((1..=10).contains(&number.len()) && is_number(number)).then_some(name)
}

/// The id of the video in `i.ytimg.com/vi/<id>/hq720.jpg?sqp=...`.
fn video(picture: &str) -> Option<&str> {
    let (_, path) = picture
        .split_once('/')
        .filter(|_| is_from(picture, "ytimg.com"))?;
    let file = path
        .strip_prefix("vi/")
        .or_else(|| path.strip_prefix("vi_webp/"))?;
    let (video, _) = file.split_once('/')?;
    (!video.is_empty()).then_some(video)
}

/// Without `=w544-h544-l90-rj` or `=s1200` at its end.
fn without_size(picture: &str) -> &str {
    let Some((start, size)) = picture
        .rsplit_once('=')
        .filter(|(_, size)| !size.contains('/'))
    else {
        return picture;
    };
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let sized = match (size.strip_prefix('s'), size.strip_prefix('w')) {
        (Some(side), _) => digits(side) > 0,
        (_, Some(width)) => {
            let (width, rest) = width.split_at(digits(width));
            !width.is_empty() && rest.strip_prefix("-h").is_some_and(|it| digits(it) > 0)
        }
        _ => false,
    };
    if sized { start } else { picture }
}

fn is_from(picture: &str, domain: &str) -> bool {
    let host = picture.split('/').next().unwrap_or_default();
    host.strip_suffix(domain)
        .is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{in_store, is_picture, name};
    use std::{env, fs, process};

    /// The values of ArtworkNameTest.kt.
    #[test]
    fn names_are_the_servers() {
        let google = "771725db070c08110e2b9d5299ca3e5f438d85afb59bfef019bcf9d43a2ffcf2";
        let channel = "1db30d6a560f1dcf32d2a9de29f7f1edb7710dc225aa92c20a5c75dab820b647";
        let video = "eda0e32f0deab7f23171ef6fcc893ff010c71d37ba11d8131dbc479462a065fd";
        for (address, expected) in [
            ("simpmusic-artwork:cover_991.jpg", Some("cover_991.jpg")),
            ("file:/home/a%20b/cover_991.jpg", Some("cover_991.jpg")),
            ("file:///C:/covers/cover_991.jpg", Some("cover_991.jpg")),
            ("simpmusic-artwork:../cover_991.jpg", None),
            ("simpmusic-artwork:cover_.jpg", None),
            ("simpmusic-artwork:cover_12345678901.jpg", None),
            ("file:/home/me/holiday.jpg", None),
            ("content://media/1", None),
            ("", None),
            (
                "https://lh3.googleusercontent.com/abc_DEF-1=w544-h544-l90-rj",
                Some(google),
            ),
            (
                "http://lh3.googleusercontent.com/abc_DEF-1=w120-h120",
                Some(google),
            ),
            (
                "https://lh3.googleusercontent.com/abc_DEF-1=s1200",
                Some(google),
            ),
            ("https://lh3.googleusercontent.com/abc_DEF-1", Some(google)),
            ("https://yt3.ggpht.com/ytc/AbC=s88-c-k", Some(channel)),
            (
                "https://i.ytimg.com/vi/dQw4w9WgXcQ/hq720.jpg?sqp=-oay&rs=AMz",
                Some(video),
            ),
            (
                "http://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg",
                Some(video),
            ),
            (
                "https://i.ytimg.com/vi_webp/dQw4w9WgXcQ/sddefault.webp",
                Some(video),
            ),
            (
                "https://i.ytimg.com/pl_c/PLx/studio_square_thumbnail.jpg?sqp=a&rs=b",
                Some("0deea29598cf3f442c2c154ee0f59a1349855266286278a0a94029b89b06d150"),
            ),
            (
                "https://example.com/a=w100.jpg",
                Some("38ed978dc6ef11f38d14cb4ff0971c101c2f9a4a5a919ed83f5cd8476f42095f"),
            ),
        ] {
            assert_eq!(name(address).as_deref(), expected, "{address}");
        }
    }

    #[test]
    fn only_what_is_there_is_found_whatever_size_is_asked_for() {
        let store = env::temp_dir().join(format!("simpmusic-store-{}", process::id()));
        fs::create_dir_all(&store).unwrap();
        let of = |size| format!("https://lh3.googleusercontent.com/abc_DEF-1={size}");
        assert_eq!(in_store(&store, &of("w544-h544")), None);
        let file = store.join(name(&of("w960-h960")).unwrap());
        fs::write(&file, b"picture").unwrap();
        assert_eq!(in_store(&store, &of("w120-h120-l90-rj")), Some(file));
        assert_eq!(in_store(&store, "simpmusic-artwork:cover_1.jpg"), None);
        fs::remove_dir_all(&store).unwrap();
    }

    #[test]
    fn a_picked_cover_is_a_picture() {
        assert!(is_picture("simpmusic-artwork:cover_1.jpg"));
        assert!(!is_picture("content://media/1"));
    }
}

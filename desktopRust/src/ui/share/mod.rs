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

//! Opens the sheets a picture is shared from. Any page or menu can: one host, drawn by the shell, holds them.

mod file;
mod taste;

#[cfg(feature = "capture")]
pub use file::save_into;
pub(crate) use file::{name as file_name, save, send};
pub use taste::{TasteSource, taste_card};

use super::{menus::ShareKind, session};
use crate::{
    artwork::Artwork,
    components::share::{
        self, ItemCard, LINES_MAX, LinePicker, LyricsCard, Palette, PickedLines, Receipt,
        ShareSheet, SharedPicture, TasteReading,
    },
    models::taste::Profile,
    t,
};
use gpui_kit::*;
use std::rc::Rc;

/// Everything ShareLyricsSheet is opened with.
#[derive(Clone)]
pub struct Lyrics {
    /// Every line of the song, the blank ones too, so that an index means what the player counts.
    pub lines: Vec<SharedString>,
    pub title: SharedString,
    pub artists: SharedString,
    pub artwork: Option<SharedString>,
    /// The page's own colour, which the sheet takes.
    pub seed: Hsla,
    /// The line being sung.
    pub line: usize,
}

enum Subject {
    Receipt(Receipt, Hsla),
    Taste(TasteReading),
    Item(ItemCard),
    Lyrics {
        lyrics: Lyrics,
        lines: Rc<Vec<SharedString>>,
        picked: PickedLines,
        scroll: ScrollHandle,
        preview: bool,
    },
}

struct Shared {
    subject: Subject,
    /// A ground picked by hand; without one the card follows its artwork.
    ground: Option<Hsla>,
    file: String,
}

pub(crate) struct ShareHost {
    /// Kept while its sheet leaves.
    shared: Option<Shared>,
    open: bool,
    sending: Option<Task<()>>,
}

struct Sharing(Entity<ShareHost>);
impl Global for Sharing {}

pub(super) fn install(cx: &mut App) {
    let host = cx.new(|_| ShareHost {
        shared: None,
        open: false,
        sending: None,
    });
    cx.set_global(Sharing(host));
}

pub(super) fn host(cx: &App) -> Entity<ShareHost> {
    cx.global::<Sharing>().0.clone()
}

fn open(subject: Subject, file: String, cx: &mut App) {
    host(cx).update(cx, |host, cx| {
        host.shared = Some(Shared {
            subject,
            ground: None,
            file,
        });
        host.open = true;
        cx.notify();
    });
}

/// "Share as image" of a song, an album, a playlist or an artist. `by` is who made it; an artist needs none.
pub fn item(
    kind: ShareKind,
    title: impl Into<SharedString>,
    by: impl Into<SharedString>,
    artwork: Option<SharedString>,
    cx: &mut App,
) {
    let by = by.into();
    let of = |word: &str| match by.trim() {
        "" => word.to_owned(),
        _ => format!("{word} · {by}"),
    };
    let subtitle = match kind {
        ShareKind::Song => by.to_string(),
        ShareKind::Album => of(t!(album)),
        ShareKind::Playlist => of(t!(playlist)),
        ShareKind::Podcast => of(t!(podcasts)),
        ShareKind::Artist => t!(artist).to_owned(),
    };
    let card = ItemCard {
        title: title.into(),
        subtitle: subtitle.into(),
        artwork: artwork.filter(|url| !url.trim().is_empty()),
        circle: kind == ShareKind::Artist,
    };
    open(Subject::Item(card), file::name("SimpMusic_share"), cx);
}

/// The sheet a lyrics card is made in: first its lines, then the card.
pub fn lyrics(lyrics: Lyrics, cx: &mut App) {
    let title = match lyrics.title.trim() {
        "" => "lyrics",
        _ => &lyrics.title,
    };
    let stem: String = title
        .chars()
        .take(32)
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    let file = file::name(&format!("SimpMusic_{stem}"));
    let scroll = ScrollHandle::new();
    scroll.scroll_to_top_of_item(lyrics.line.saturating_sub(1));
    let subject = Subject::Lyrics {
        lines: Rc::new(lyrics.lines.clone()),
        picked: PickedLines::starting_at(lyrics.line, lyrics.lines.len()),
        scroll,
        preview: false,
        lyrics,
    };
    open(subject, file, cx);
}

pub(super) fn receipt(receipt: Receipt, page: Hsla, cx: &mut App) {
    open(
        Subject::Receipt(receipt, page),
        file::name("SimpMusic_receipt"),
        cx,
    );
}

fn taste(profile: Profile, cx: &mut App) {
    open(
        Subject::Taste(TasteReading(profile)),
        file::name("SimpMusic_taste"),
        cx,
    );
}

impl Shared {
    fn title(&self) -> &'static str {
        match self.subject {
            Subject::Receipt(..) => t!(receipt_share_title),
            Subject::Taste(_) => t!(taste_share_title),
            Subject::Item(_) => t!(share_as_image),
            Subject::Lyrics { .. } => t!(share_lyrics),
        }
    }
    fn seed(&self, art: &Entity<Artwork>, window: &mut Window, cx: &mut App) -> Hsla {
        let url = match &self.subject {
            Subject::Receipt(_, page) => return *page,
            Subject::Lyrics { lyrics, .. } => return lyrics.seed,
            Subject::Taste(reading) => reading.0.artist_images.first().cloned(),
            Subject::Item(card) => card.artwork.as_ref().map(ToString::to_string),
        };
        let color = url.and_then(|url| art.update(cx, |art, cx| art.dominant(&url, window, cx)));
        share::ground(color)
    }
    fn picture(
        &self,
        art: &Entity<Artwork>,
        ground: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> SharedPicture {
        let room = ShareSheet::room(window);
        match &self.subject {
            Subject::Receipt(receipt, _) => receipt.draw(room, window, cx),
            Subject::Taste(reading) => reading.draw(art, ground, room, window, cx),
            Subject::Item(card) => card.draw(art, ground, window, cx),
            Subject::Lyrics {
                lyrics,
                lines,
                picked,
                ..
            } => LyricsCard {
                lines: picked.of(lines),
                title: lyrics.title.clone(),
                artists: lyrics.artists.clone(),
                artwork: lyrics.artwork.clone(),
            }
            .draw(art, ground, room, window, cx),
        }
    }
}

impl ShareHost {
    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }

    fn send(
        &mut self,
        picture: &SharedPicture,
        and_show: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(shared) = self.shared.as_ref().filter(|_| self.sending.is_none()) else {
            return;
        };
        let done = send(picture, &shared.file, and_show, window, cx);
        self.sending = Some(cx.spawn(async move |this, cx| {
            done.await;
            let _ = this.update(cx, |this, _| this.sending = None);
        }));
    }

    /// A tap on a line; a fourth one is refused out loud.
    fn toggle_line(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(Shared {
            subject: Subject::Lyrics { picked, .. },
            ..
        }) = &mut self.shared
        {
            if !picked.toggle(index) {
                session::toast(t!(share_lyrics_max_reached, LINES_MAX), cx);
            }
            cx.notify();
        }
    }

    fn preview_lines(&mut self, show: bool, cx: &mut Context<Self>) {
        if let Some(Shared {
            subject:
                Subject::Lyrics {
                    preview,
                    scroll,
                    lyrics,
                    ..
                },
            ..
        }) = &mut self.shared
        {
            *preview = show;
            scroll.scroll_to_top_of_item(lyrics.line.saturating_sub(1));
            cx.notify();
        }
    }
}

impl Render for ShareHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shared) = &self.shared else {
            return div().absolute().into_any_element();
        };
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        let seed = shared.seed(&art, window, cx);
        let host = cx.weak_entity();
        let close = {
            let host = host.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = host.update(cx, |host, cx| host.close(cx));
            }
        };
        if let Subject::Lyrics {
            lines,
            picked,
            scroll,
            preview: false,
            ..
        } = &shared.subject
        {
            let (toggled, continued) = (host.clone(), host);
            let picker = LinePicker {
                lines: lines.clone(),
                picked: picked.clone(),
                scroll: scroll.clone(),
                toggle: Rc::new(move |index, _, cx| {
                    let _ = toggled.update(cx, |host, cx| host.toggle_line(index, cx));
                }),
                go_on: Rc::new(move |_, cx| {
                    let _ = continued.update(cx, |host, cx| host.preview_lines(true, cx));
                }),
            };
            return ShareSheet::lines("share-sheet", seed, picker)
                .open(self.open)
                .on_dismiss(close)
                .into_any_element();
        }
        let ground = shared.ground.unwrap_or(seed);
        let ready = match &shared.subject {
            Subject::Item(ItemCard {
                artwork: Some(url), ..
            }) => share::settled(&art, url, window, cx),
            _ => true,
        };
        let picture = shared.picture(&art, ground, window, cx);
        let act = |and_show: bool| {
            let (host, picture) = (host.clone(), picture.clone());
            move |window: &mut Window, cx: &mut App| {
                let _ = host.update(cx, |host, cx| host.send(&picture, and_show, window, cx));
            }
        };
        let (save, send) = (act(false), act(true));
        let mut sheet =
            ShareSheet::picture("share-sheet", shared.title(), seed, picture, save, send)
                .open(self.open)
                .on_dismiss(close)
                .ready(ready);
        if matches!(shared.subject, Subject::Receipt(..)) {
            sheet = sheet.shadow();
        } else {
            let host = host.clone();
            sheet = sheet.palette(Palette {
                selected: ground,
                select: Rc::new(move |ground, _, cx| {
                    let _ = host.update(cx, |host, cx| {
                        if let Some(shared) = &mut host.shared {
                            shared.ground = Some(ground);
                            cx.notify();
                        }
                    });
                }),
            });
        }
        if matches!(shared.subject, Subject::Lyrics { .. }) {
            sheet = sheet.on_back(move |_, cx| {
                let _ = host.update(cx, |host, cx| host.preview_lines(false, cx));
            });
        }
        sheet.into_any_element()
    }
}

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

use super::{NowPlaying, close_panel};
use crate::{
    api,
    artwork::Artwork,
    components::{
        button::{Button, ButtonKind},
        chip::Chip,
        now_playing::PageTopBar,
        sheet::Sheet,
        song_info::{SaveDialog, SongFact},
    },
    models::now_playing::{Genre, SongDetails},
    t,
    theme::{self, Theme},
    ui::{
        lyrics::state::PlayerLyrics,
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{prelude::*, *};
use image::{ExtendedColorType, ImageEncoder as _, codecs::jpeg::JpegEncoder};

/// The side of the cover saved beside a song.
const COVER: u32 = 544;

/// Everything there is to know of the song and of the stream it plays from.
pub(crate) struct InfoSheet {
    open: bool,
    facts: Entity<Facts>,
}

impl InfoSheet {
    pub(super) fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        let sheet = cx.weak_entity();
        Self {
            open: false,
            facts: cx.new(|cx| Facts::new(now, lyrics, sheet, cx)),
        }
    }

    pub(super) fn show(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        self.facts.update(cx, |facts, cx| {
            facts.open = true;
            facts.asked = None;
            facts.read(cx);
        });
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.facts.update(cx, |facts, _| facts.open = false);
        cx.notify();
    }
}

impl Render for InfoSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (facts, sheet) = (self.facts.clone(), cx.weak_entity());
        theme::scoped(
            Theme::current(cx).force_dark(),
            Sheet::new("info-sheet")
                .page()
                .label(t!(description))
                .open(self.open)
                .on_dismiss(move |_, cx| {
                    let _ = sheet.update(cx, Self::close);
                })
                .child(move || facts.clone()),
        )
    }
}

struct Facts {
    now: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    sheet: WeakEntity<InfoSheet>,
    open: bool,
    /// The song and the stream these are of.
    asked: Option<(String, Option<u32>)>,
    details: SongDetails,
    genres: Option<Vec<Genre>>,
    looking_up: bool,
    details_task: Option<Task<()>>,
    genres_task: Option<Task<()>>,
    saving: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl Facts {
    fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        sheet: WeakEntity<InfoSheet>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |this, _, cx| {
                    if this.open {
                        this.read(cx);
                        cx.notify();
                    }
                }),
                cx.observe(&lyrics, |this, _, cx| {
                    if this.open {
                        cx.notify();
                    }
                }),
            ],
            now,
            lyrics,
            sheet,
            open: false,
            asked: None,
            details: SongDetails::default(),
            genres: None,
            looking_up: false,
            details_task: None,
            genres_task: None,
            saving: None,
        }
    }

    /// Asks for the song playing, and again when its stream is known at last.
    fn read(&mut self, cx: &mut Context<Self>) {
        let player = &self.now.read(cx).player;
        let wanted = player.video_id.clone().map(|id| (id, player.bitrate));
        if self.asked == wanted {
            return;
        }
        let same = |asked: &Option<(String, Option<u32>)>| {
            asked.as_ref().map(|(id, _)| id) == wanted.as_ref().map(|(id, _)| id)
        };
        let new_song = !same(&self.asked);
        self.asked.clone_from(&wanted);
        if new_song {
            self.details = SongDetails::default();
            self.genres = None;
            self.genres_task = None;
            self.looking_up = false;
        }
        let Some((client, (id, _))) = session::client(cx).zip(wanted) else {
            return;
        };
        let request = api::player::details(&client, &id);
        self.details_task = Some(cx.spawn(async move |weak, cx| {
            if let Ok(details) = request.await {
                let _ = weak.update(cx, |this, cx| {
                    if this.genres.is_none() {
                        this.genres.clone_from(&details.genres);
                    }
                    this.details = details;
                    cx.notify();
                });
            }
        }));
        if new_song {
            self.looking_up = true;
            let request = api::player::genres(&client, &id);
            self.genres_task = Some(cx.spawn(async move |weak, cx| {
                let genres = request.await;
                let _ = weak.update(cx, |this, cx| {
                    this.looking_up = false;
                    if let Ok(genres) = genres {
                        this.genres = Some(genres);
                    }
                    cx.notify();
                });
            }));
        }
    }

    /// Saves the song, and its cover beside it, in the Downloads folder.
    fn save(&mut self, cover: std::sync::Arc<RenderImage>, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let state = self.now.read(cx);
        let name = file_name(&state.player.title, &state.artists());
        let encoded = cx.background_executor().spawn(async move { jpeg(&cover) });
        self.saving = Some(cx.spawn(async move |_, cx| {
            let Some(cover) = encoded.await else {
                return;
            };
            let request = api::player::save(&client, &name, &cover);
            if let Err(error) = request.await {
                cx.update(|cx| session::fail(error, cx));
            }
        }));
    }

    fn genres(&self) -> SongFact {
        match &self.genres {
            Some(genres) if !genres.is_empty() => {
                let chips = genres.iter().enumerate().map(|(at, genre)| {
                    let (radio, sheet) = (genre.radio_id.clone(), self.sheet.clone());
                    Chip::new(("genre", at), genre.label.clone())
                        .compact()
                        .on_click(move |_, _, cx| {
                            if let Some(id) = radio.clone() {
                                let _ = sheet.update(cx, InfoSheet::close);
                                nav::open(Route::Playlist { id, yours: false }, cx);
                                close_panel(cx);
                            }
                        })
                        .into_any_element()
                });
                SongFact::row(t!(genres), chips.collect())
            }
            None if self.looking_up => SongFact::line(t!(genres), t!(looking_up)),
            _ => SongFact::line(t!(genres), t!(unknown)),
        }
    }
}

/// The name a song is saved under, without what a file name cannot hold.
fn file_name(title: &str, artists: &str) -> String {
    format!("{title} - {artists}")
        .replace(['|', '\\', '?', '*', '<', '"', ':', '>', '/'], "")
        .replace(' ', "_")
}

/// The picture as a JPEG, in the signed bytes Kotlin's JSON writes.
fn jpeg(image: &RenderImage) -> Option<Vec<i8>> {
    let size = image.size(0);
    let pixels: Vec<u8> = image
        .pixels(0)?
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[blue, green, red, _]| [*red, *green, *blue])
        .collect();
    let mut file = Vec::new();
    let (width, height) = (size.width.0 as u32, size.height.0 as u32);
    JpegEncoder::new_with_quality(&mut file, 100)
        .write_image(&pixels, width, height, ExtendedColorType::Rgb8)
        .ok()?;
    Some(file.into_iter().map(|byte| byte as i8).collect())
}

impl Render for Facts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        let state = self.now.read(cx);
        let player = state.player.clone();
        let info = state.info.clone().unwrap_or_default();
        let known = state.info.is_some();
        let (artists, download) = (state.artists(), state.download.clone());
        let cover = player.artwork_url.as_ref().and_then(|url| {
            art.update(cx, |art, cx| {
                art.loaded_backdrop(url, COVER, COVER, window, cx)
            })
        });
        let unknown = || SharedString::from(t!(unknown));
        let or_unknown = |value: Option<String>| value.map_or_else(unknown, Into::into);
        let number = |value: Option<i32>| or_unknown(value.map(|value| value.to_string()));
        let format = self.details.format.clone().unwrap_or_default();
        let lyrics = self.lyrics.read(cx).shown();
        let contributor = lyrics.and_then(|shown| shown.lyrics.contributor.clone());
        let itag = self.details.format.as_ref().map(|format| format.itag);
        let address = format!(
            "https://music.youtube.com/watch?v={}",
            player.video_id.clone().unwrap_or_default()
        );
        let sheet = self.sheet.clone();
        let title = player.title.clone();
        let done = self.now.clone();
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .child(PageTopBar::new(
                "info-bar",
                title.clone(),
                48.,
                move |_, cx| {
                    let _ = sheet.update(cx, InfoSheet::close);
                },
            ))
            .child(div().h(px(10.)))
            .child(SongFact::line(t!(title), title))
            .child(SongFact::line(t!(artists), artists))
            .child(SongFact::line(
                t!(album),
                or_unknown(self.details.album.clone()),
            ))
            .child(self.genres())
            .child(SongFact::line(t!(itag), number(itag)))
            .child(SongFact::line(t!(mime_type), or_unknown(format.mime_type)))
            .child(SongFact::line(t!(codec), or_unknown(format.codecs)))
            .child(SongFact::line(t!(bitrate), number(format.bitrate)))
            .child(SongFact::line(t!(bpm), number(format.bpm)))
            .child(SongFact::line(t!(key), or_unknown(format.music_key)))
            .child(SongFact::line(t!(scale), or_unknown(format.key_scale)))
            .child(SongFact::line(
                t!(extract_source),
                or_unknown(self.details.extract_source.clone()),
            ))
            .children(contributor.map(|name| SongFact::line(t!(lyrics_contributed_by), name)))
            .child(SongFact::line(
                t!(plays),
                or_unknown(info.view_count.map(|count| count.to_string())),
            ))
            .child(SongFact::line(
                t!(like),
                t!(
                    like_and_dislike,
                    info.like.unwrap_or(0),
                    info.dislike.unwrap_or(0)
                ),
            ))
            .child(SongFact::text(
                t!(description),
                info.description
                    .filter(|_| known)
                    .map_or_else(|| t!(no_description).into(), SharedString::from),
            ))
            .child(SongFact::link(t!(youtube_url), address))
            .child(
                div().py(px(10.)).child(
                    Button::new(
                        "save-song-file",
                        t!(download_this_song_video_file_to_your_device),
                    )
                    .kind(ButtonKind::Outlined)
                    .disabled(cover.is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(cover) = cover.clone() {
                            this.save(cover, cx);
                        }
                    })),
                ),
            )
            .child(div().h(px(18.)))
            .child(SaveDialog::new(download, move |_, cx| {
                done.update(cx, NowPlaying::dismiss_download);
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{file_name, jpeg};
    use gpui_kit::RenderImage;
    use image::{Frame, ImageFormat, Rgba, RgbaImage};

    #[::core::prelude::v1::test]
    fn a_song_is_saved_under_a_name_every_system_takes() {
        assert_eq!(
            file_name("What? \"Now\" 1/2", "A | B: C"),
            "What_Now_12_-_A__B_C"
        );
    }

    #[::core::prelude::v1::test]
    fn the_cover_is_a_jpeg_with_its_colours_the_right_way_round() {
        // Pictures on screen are blue first.
        let drawn = RgbaImage::from_pixel(8, 8, Rgba([200, 30, 20, 255]));
        let file: Vec<u8> = jpeg(&RenderImage::new([Frame::new(drawn)]))
            .unwrap()
            .into_iter()
            .map(|byte| byte as u8)
            .collect();
        let read = image::load_from_memory_with_format(&file, ImageFormat::Jpeg).unwrap();
        let [r, g, b] = read.to_rgb8().get_pixel(4, 4).0;
        assert!(r.abs_diff(20) < 4 && g.abs_diff(30) < 4 && b.abs_diff(200) < 4);
    }
}

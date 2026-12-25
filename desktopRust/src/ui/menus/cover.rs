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

//! A playlist's own cover: a square cut out of a picture, saved with the app's data (ImageIo.jvm.kt persistPickedImage).

use super::{Me, Text, show_dialog};
use crate::{
    artwork::render_image,
    components::crop::{Crop, Cropper},
};
use anyhow::{Context as _, Result};
use gpui_kit::*;
use image::{
    DynamicImage, ImageDecoder as _, ImageReader, Rgb, RgbImage, codecs::jpeg::JpegEncoder,
    imageops::FilterType,
};
use std::{env, fs, io::Cursor, path::PathBuf, rc::Rc, sync::Arc};

const SIDE: u32 = 1024; // ImageCropperDialog.kt:71
/// Enough for the stage on a screen of twice the density.
const PREVIEW: u32 = 900;

struct Cover {
    me: Me,
    source: Arc<DynamicImage>,
    preview: Arc<RenderImage>,
    /// Laid out once the window is known.
    crop: Option<Crop>,
    saved: Text,
}

/// Opens on the picture at `path`. One that cannot be read opens nothing, as in the Compose app.
pub(super) fn open(path: PathBuf, saved: Text, cx: &mut App) {
    let picture = cx.background_executor().spawn(async move {
        let source = decode(&fs::read(path)?)?;
        let (w, h) = (source.width(), source.height());
        let by = (PREVIEW as f32 / w.min(h) as f32).min(1.);
        let size = |side: u32| ((side as f32 * by).round() as u32).max(1);
        let preview = source.resize_exact(size(w), size(h), FilterType::Triangle);
        anyhow::Ok((source, render_image(preview.into_rgba8())))
    });
    cx.spawn(async move |cx| {
        if let Ok((source, preview)) = picture.await {
            cx.update(|cx| {
                show_dialog(cx, |me, _| Cover {
                    me,
                    source: Arc::new(source),
                    preview,
                    crop: None,
                    saved,
                });
            });
        }
    })
    .detach();
}

fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let turned = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(turned);
    Ok(image)
}

/// The square as the JPEG the app keeps; what is see-through comes out black.
fn cut(source: &DynamicImage, (x, y, side): (u32, u32, u32)) -> Result<Vec<u8>> {
    let square = source
        .crop_imm(x, y, side, side)
        .resize_exact(SIDE, SIDE, FilterType::CatmullRom)
        .into_rgba8();
    let square = RgbImage::from_fn(SIDE, SIDE, |x, y| {
        let [r, g, b, a] = square.get_pixel(x, y).0;
        Rgb([r, g, b].map(|channel| (u16::from(channel) * u16::from(a) / 255) as u8))
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 100).encode_image(&square)?;
    Ok(jpeg)
}

/// Named after what is in it: a new picture gets a new address, and the same one keeps its own
/// (ModalBottomSheet.kt:3485–3490, with Java's hash of an array).
fn file_name(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(1_u32, |hash, &byte| {
        hash.wrapping_mul(31).wrapping_add(byte as i8 as u32)
    });
    format!("cover_{hash}.jpg")
}

fn save(jpeg: &[u8]) -> Result<String> {
    let covers = env::home_dir()
        .context("no home folder")?
        .join(".simpmusic/playlist_covers");
    fs::create_dir_all(&covers)?;
    let file = covers.join(file_name(jpeg));
    fs::write(&file, jpeg)?;
    Ok(file_uri(&file.to_string_lossy()))
}

/// Java's File.toURI, which is what the app has stored for every cover so far.
fn file_uri(path: &str) -> String {
    let path = path.replace('\\', "/");
    let mut uri = String::from(if path.starts_with('/') {
        "file:"
    } else {
        "file:/"
    });
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~:@!$&'()*+,;=".contains(&byte) {
            uri.push(byte.into());
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

impl Cover {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(crop) = self.crop else {
            return;
        };
        let (source, saved) = (self.source.clone(), self.saved.clone());
        let cover = cx
            .background_executor()
            .spawn(async move { save(&cut(&source, crop.square())?) });
        window
            .spawn(cx, async move |cx| {
                if let Ok(cover) = cover.await {
                    let _ = cx.update(|window, cx| saved(cover, window, cx));
                }
            })
            .detach();
        self.me.close(cx);
    }
}

impl Render for Cover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let source = (self.source.width(), self.source.height());
        let crop = *self
            .crop
            .get_or_insert_with(|| Crop::new(source, window.viewport_size().width.into()));
        let (me, moved, save) = (self.me, cx.weak_entity(), cx.weak_entity());
        div().id("crop-cover").child(Cropper {
            picture: self.preview.clone(),
            crop,
            moved: Rc::new(move |by, _, cx| {
                let _ = moved.update(cx, |this, cx| {
                    this.crop = this.crop.map(|crop| crop.pan(by));
                    cx.notify();
                });
            }),
            cancel: Rc::new(move |_, cx| me.close(cx)),
            save: Rc::new(move |window, cx| {
                let _ = save.update(cx, |this, cx| this.save(window, cx));
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{cut, decode, file_name, file_uri};
    use image::{DynamicImage, Rgba, RgbaImage};

    #[test]
    fn a_cover_is_the_square_asked_for_and_is_named_after_itself() {
        let picture = DynamicImage::ImageRgba8(RgbaImage::from_fn(60, 20, |x, _| {
            Rgba([
                if x < 40 { 255 } else { 0 },
                0,
                if x < 40 { 0 } else { 255 },
                255,
            ])
        }));
        let blue = decode(&cut(&picture, (40, 0, 20)).unwrap())
            .unwrap()
            .to_rgb8();
        assert_eq!(blue.dimensions(), (1024, 1024));
        let [r, _, b] = blue.get_pixel(500, 500).0;
        assert!(r < 8 && b > 247, "{r} {b}");
        // java.util.Arrays.hashCode(byte[]{1, -1}) is 991.
        assert_eq!(file_name(&[1, 255]), "cover_991.jpg");
        assert_ne!(file_name(b"one"), file_name(b"two"));
    }

    #[test]
    fn addresses_read_as_the_ones_java_wrote() {
        assert_eq!(
            file_uri("/home/a b/cover_1.jpg"),
            "file:/home/a%20b/cover_1.jpg"
        );
        assert_eq!(
            file_uri(r"C:\covers\cover_1.jpg"),
            "file:/C:/covers/cover_1.jpg"
        );
    }
}

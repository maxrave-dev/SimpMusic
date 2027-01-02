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

use crate::{
    api::{Client, Inbox},
    palette::Palette,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use gpui_kit::*;
use image::{Frame, ImageReader, RgbaImage};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Cursor,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// What is kept beside the pictures on screen, which always stay.
const LIMIT: usize = 24 * 1024 * 1024;
const ENCODED_LIMIT: u64 = 16 * 1024 * 1024;
/// What the Compose app lets Coil keep.
const DISK_LIMIT: u64 = 512 * 1024 * 1024;
/// How long a file is taken as it is before its picture is asked for again (NetworkFirstInterceptor.kt).
const FRESH: Duration = Duration::from_secs(24 * 60 * 60);

/// What a picture says about itself at its own size.
#[derive(Clone, Copy)]
pub(crate) struct Original {
    pub palette: Palette,
    material_seed: Option<u32>,
    /// Its width over its height.
    pub aspect: f32,
    /// How bright its top band is, from 0 to 1.
    pub top_light: f32,
}

struct ReadyImage {
    image: Arc<RenderImage>,
    original: Option<Original>,
    bytes: usize,
    used: u64,
    /// Out of a file that was due to be fetched again, at a time when the network could not be used.
    old: bool,
}

struct Lru {
    images: HashMap<String, ReadyImage>,
    bytes: usize,
    clock: u64,
    cap: usize,
}

impl Lru {
    fn new(cap: usize) -> Self {
        Self {
            images: HashMap::new(),
            bytes: 0,
            clock: 0,
            cap,
        }
    }

    fn get(&mut self, key: &str) -> Option<Arc<RenderImage>> {
        let item = self.images.get_mut(key)?;
        self.clock += 1;
        item.used = self.clock;
        Some(item.image.clone())
    }

    fn put(
        &mut self,
        key: String,
        decoded: Decoded,
        old: bool,
        protected: impl Fn(&str) -> bool,
        mut discard: impl FnMut(Arc<RenderImage>),
    ) {
        if let Some(before) = self.images.remove(&key) {
            self.bytes -= before.bytes;
            discard(before.image);
        }
        let Decoded { image, original } = decoded;
        let size = image.size(0);
        let bytes = size.width.0 as usize * size.height.0 as usize * 4;
        self.shrink(self.cap.saturating_sub(bytes), protected, discard);
        self.clock += 1;
        self.bytes += bytes;
        self.images.insert(
            key,
            ReadyImage {
                image,
                original,
                bytes,
                used: self.clock,
                old,
            },
        );
    }

    /// Lets the pictures used longest ago go until what is left takes no more than `most`.
    fn shrink(
        &mut self,
        most: usize,
        protected: impl Fn(&str) -> bool,
        mut discard: impl FnMut(Arc<RenderImage>),
    ) {
        while self.bytes > most
            && let Some(victim) = self
                .images
                .iter()
                .filter(|(key, _)| !protected(key))
                .min_by_key(|(_, item)| item.used)
                .map(|(key, _)| key.clone())
        {
            let victim = self.images.remove(&victim).unwrap();
            self.bytes -= victim.bytes;
            discard(victim.image);
        }
    }
}

type Ticket = Arc<AtomicBool>;
type Job = (String, Ticket);
type Completed = (String, Ticket, Fetch);

struct Decoded {
    image: Arc<RenderImage>,
    original: Option<Original>,
}

/// A picture as it comes out of its file.
struct Read {
    pixels: RgbaImage,
    original: Option<Original>,
    /// Whether it is read fast enough to do it again while a frame is drawn.
    quick: bool,
}

impl Read {
    /// One whose file is `kept` can be read again.
    fn finish(self, key: &str, kept: bool) -> Decoded {
        Decoded {
            image: if kept && self.quick {
                remade_image(self.pixels, key)
            } else {
                render_image(self.pixels)
            },
            original: self.original,
        }
    }
}

enum Fetch {
    Ready(Decoded),
    /// Kept from before, and old enough to be asked for again once the network may be used.
    Old(Decoded),
    Failed,
    Deferred,
}

/// How pictures are fetched.
#[derive(Default)]
struct Network {
    allowed: AtomicBool,
    /// The server fetches them while a proxy or Secure DNS is set: it knows both.
    relay: Mutex<Option<Client>>,
}

pub struct Artwork {
    sender: mpsc::Sender<Job>,
    pending: HashMap<String, Ticket>,
    failed: HashSet<String>,
    deferred: HashSet<String>,
    network: Arc<Network>,
    shown: HashMap<EntityId, HashSet<String>>,
    /// The views whose end is listened for.
    owners: HashSet<EntityId>,
    cache: Lru,
    holder: Arc<RenderImage>,
    holder_color: u32,
    /// While something covers the whole window, which is not painted then: its pictures stay, for when it is seen again.
    pub covered: bool,
    _listen: Task<()>,
}

impl Artwork {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (sender, recv) = mpsc::channel::<Job>();
        let recv = Arc::new(Mutex::new(recv));
        let results = Inbox::<Completed>::default();
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(12)))
            // A quarter of a megabyte for each host otherwise, for as long as the connection is kept.
            .input_buffer_size(16 * 1024)
            .output_buffer_size(4 * 1024)
            .build()
            .into();
        let network = Arc::<Network>::default();
        thread::spawn(|| cache_directory().map(|directory| prune(&directory, DISK_LIMIT)));
        for worker in 0..6 {
            let (recv, results, agent, network) = (
                recv.clone(),
                results.clone(),
                agent.clone(),
                network.clone(),
            );
            thread::spawn(move || {
                loop {
                    let job = recv.lock().unwrap().recv();
                    let Ok((key, ticket)) = job else { return };
                    if ticket.load(Ordering::Acquire) {
                        let image = fetch(&agent, &key, worker, &network);
                        results.send((key, ticket, image));
                    }
                }
            });
        }
        let listen = cx.spawn(async move |weak, cx| {
            loop {
                let (key, ticket, image) = results.next().await;
                if weak
                    .update(cx, |this, cx| this.complete(key, ticket, image, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let holder = image::load_from_memory(include_bytes!(
            "../../composeApp/src/commonMain/composeResources/drawable/holder.png"
        ))
        .expect("embedded artwork placeholder");
        let [r, g, b, _] = holder.to_rgba8().get_pixel(0, 0).0;
        Self {
            sender,
            pending: HashMap::new(),
            failed: HashSet::new(),
            deferred: HashSet::new(),
            network,
            shown: HashMap::new(),
            owners: HashSet::new(),
            cache: Lru::new(LIMIT),
            holder: render_image(holder.thumbnail(256, 256).into_rgba8()),
            holder_color: u32::from_be_bytes([0, r, g, b]),
            covered: false,
            _listen: listen,
        }
    }

    fn seen(&self, window: &Window) -> Bounds<Pixels> {
        if self.covered {
            Bounds::new(Point::default(), window.viewport_size())
        } else {
            window.content_mask().bounds
        }
    }

    /// A view with pictures says so each time it draws: those it no longer shows make room, and all of them once
    /// it is gone.
    pub fn begin<T: 'static>(art: &Entity<Self>, window: &Window, cx: &mut Context<T>) {
        let owner = cx.entity_id();
        let new = art.update(cx, |this, _| {
            this.shown.entry(owner).or_default().clear();
            this.owners.insert(owner)
        });
        if new {
            let art = art.clone();
            cx.on_release(move |_, cx| {
                art.update(cx, |this, _| {
                    this.owners.remove(&owner);
                    this.forget(owner);
                });
            })
            .detach();
        }
        let art = art.clone();
        window.defer(cx, move |_, cx| {
            art.update(cx, |this, _| {
                let shown = &this.shown;
                this.failed
                    .retain(|key| shown.values().any(|keys| keys.contains(key)));
                this.deferred
                    .retain(|key| shown.values().any(|keys| keys.contains(key)));
                this.pending.retain(|key, ticket| {
                    let needed = shown.values().any(|keys| keys.contains(key));
                    if !needed {
                        ticket.store(false, Ordering::Release);
                    }
                    needed
                });
            })
        });
    }

    /// The colours and the shape of the picture at `url`, once they have been read.
    pub(crate) fn original(
        &mut self,
        url: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Original> {
        let key = format!("0x0 {url}");
        self.load(&Resource::Embedded(key.clone().into()), window, cx);
        self.cache.images.get(&key).and_then(|image| image.original)
    }

    /// What a whole scheme of colours is made from, once the picture at `url` has been read. The app's own for one
    /// that cannot be had.
    pub(crate) fn material_seed(
        &mut self,
        url: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<u32> {
        let key = format!("0x0m {url}");
        self.load(&Resource::Embedded(key.clone().into()), window, cx);
        if let Some(image) = self.cache.images.get(&key) {
            return image.original?.material_seed;
        }
        (self.failed.contains(&key) || self.deferred.contains(&key))
            .then_some(crate::theme::color::SEED)
    }

    pub(crate) fn dominant(&mut self, url: &str, window: &mut Window, cx: &mut App) -> Option<u32> {
        Some(self.original(url, window, cx)?.palette.dominant?.rgb)
    }

    /// Keeps only the pictures the views on screen show, for as long as nobody sees the app: the rest is a file away.
    pub(crate) fn rest(&mut self, cx: &mut App) {
        let shown = &self.shown;
        self.cache.shrink(
            0,
            |name| shown.values().any(|keys| keys.contains(name)),
            |image| cx.drop_image(image, None),
        );
    }

    /// A view nobody sees any more keeps no picture from making room for others.
    pub(crate) fn forget(&mut self, owner: EntityId) {
        self.shown.remove(&owner);
    }

    pub(crate) fn loaded_backdrop(
        &mut self,
        url: &str,
        width: u32,
        height: u32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        self.load(
            &Resource::Embedded(format!("{width}x{height} {url}").into()),
            window,
            cx,
        )?
        .ok()
    }

    #[cfg(feature = "hot")]
    pub(crate) fn is_loading(&self) -> bool {
        !self.pending.is_empty()
    }

    /// What to ask for `url` by at this size. What slides comes out a pixel larger or smaller on some frames: the
    /// picture that is here already does for those, where asking anew would leave its place empty until it came.
    pub(crate) fn key(&self, url: &str, width: u32, height: u32) -> String {
        let of = |(width, height): (u32, u32)| format!("{width}x{height} {url}");
        let exact = of((width, height));
        if self.cache.images.contains_key(&exact) {
            return exact;
        }
        let sizes = (width.saturating_sub(1)..=width + 1)
            .flat_map(|width| (height.saturating_sub(1)..=height + 1).map(move |h| (width, h)));
        let near: Vec<String> = sizes.map(of).collect();
        let here = |key: &&String| self.cache.images.contains_key(*key);
        let coming = |key: &&String| self.pending.contains_key(*key);
        (near.iter().find(here))
            .or_else(|| near.iter().find(coming))
            .cloned()
            .unwrap_or(exact)
    }

    /// Lets a picture that could not be had be asked for again, whatever it was wanted for.
    pub(crate) fn retry(&mut self, url: &str, cx: &mut App) {
        let again: HashSet<String> = (self.failed.iter())
            .filter(|key| (key.split_once(' ')).is_some_and(|(_, address)| address == url))
            .cloned()
            .collect();
        self.failed.retain(|key| !again.contains(key));
        self.ask_again(&again, cx);
    }

    /// Nothing more will come for this picture at this size: it is here, or it cannot be had.
    pub(crate) fn settled(&self, url: &str, width: u32, height: u32) -> bool {
        let key = format!("{width}x{height} {url}");
        self.cache.images.contains_key(&key)
            || self.failed.contains(&key)
            || self.deferred.contains(&key)
    }

    pub fn set_network_allowed(&mut self, allowed: bool, cx: &mut App) {
        if !self.network.allowed.swap(allowed, Ordering::AcqRel) && allowed {
            let mut late = std::mem::take(&mut self.deferred);
            let old = self.cache.images.iter().filter(|(_, image)| image.old);
            late.extend(old.map(|(key, _)| key.clone()));
            self.ask_again(&late, cx);
        }
    }

    /// Fetches pictures through `server`, or straight from where they are.
    pub fn set_relay(&mut self, server: Option<Client>, cx: &mut App) {
        let mut relay = self.network.relay.lock().unwrap();
        // One that was started again may have been away when it was asked.
        let changed = relay.is_some() || server.is_some();
        *relay = server;
        drop(relay);
        if changed {
            let failed = std::mem::take(&mut self.failed);
            self.ask_again(&failed, cx);
        }
    }

    /// The store has something new: what could not be had before may be in it now.
    pub fn store_changed(&mut self, cx: &mut App) {
        let here = |key: &String| {
            (key.split_once(' ')).is_some_and(|(_, address)| store::stored(address).is_some())
        };
        let come: HashSet<String> = (self.failed.iter().chain(&self.deferred))
            .filter(|key| here(key))
            .cloned()
            .collect();
        self.failed.retain(|key| !come.contains(key));
        self.deferred.retain(|key| !come.contains(key));
        self.ask_again(&come, cx);
    }

    fn lose(&mut self, image: &RenderImage, cx: &mut App) {
        let of =
            |(key, ready): (&String, &ReadyImage)| (*ready.image == *image).then(|| key.clone());
        let Some(key) = self.cache.images.iter().find_map(of) else {
            return;
        };
        if let Some(lost) = self.cache.images.remove(&key) {
            self.cache.bytes -= lost.bytes;
        }
        self.ask_again(&HashSet::from([key]), cx);
    }

    fn ask(&mut self, key: &str) {
        let ticket = Arc::new(AtomicBool::new(true));
        if self.sender.send((key.to_owned(), ticket.clone())).is_ok() {
            self.pending.insert(key.to_owned(), ticket);
        }
    }

    fn ask_again(&self, pictures: &HashSet<String>, cx: &mut App) {
        for (owner, keys) in &self.shown {
            if !keys.is_disjoint(pictures) {
                cx.notify(*owner);
            }
        }
    }

    fn complete(&mut self, key: String, ticket: Ticket, image: Fetch, cx: &mut App) {
        if !self
            .pending
            .get(&key)
            .is_some_and(|pending| Arc::ptr_eq(pending, &ticket))
        {
            return;
        }
        self.pending.remove(&key);
        let shown = &self.shown;
        let old = matches!(image, Fetch::Old(_));
        match image {
            Fetch::Ready(image) | Fetch::Old(image) => self.cache.put(
                key.clone(),
                image,
                old,
                |name| shown.values().any(|keys| keys.contains(name)),
                |image| cx.drop_image(image, None),
            ),
            Fetch::Failed => {
                self.failed.insert(key.clone());
            }
            Fetch::Deferred => {
                if !self.network.allowed.load(Ordering::Acquire) {
                    self.deferred.insert(key.clone());
                }
            }
        }
        // Told of a failure too: a picture that waits to be shared may not wait for ever.
        for (owner, keys) in shown {
            if keys.contains(&key) {
                cx.notify(*owner);
            }
        }
    }
}

impl ImageCache for Artwork {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        _: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let Resource::Embedded(key) = resource else {
            return None;
        };
        self.shown
            .entry(window.current_view())
            .or_default()
            .insert(key.to_string());
        let key = key.as_ref();
        // An old one stays up until the new one is there.
        let missing = match self.cache.images.get(key) {
            Some(image) => image.old && self.network.allowed.load(Ordering::Acquire),
            None => !self.deferred.contains(key),
        };
        if missing && !self.failed.contains(key) && !self.pending.contains_key(key) {
            self.ask(key);
        }
        self.cache.get(key).map(Ok)
    }
}

/// A page made out of a cover. It is worked out once for a song and a size, away from the window.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Ground {
    /// Its colours as a mesh that hangs from where the cover ends, this far down the page.
    Mesh { seam: f32 },
    /// Itself, blurred by this much, with the colours of its edges running on past them.
    Soft(f32),
}

/// A [`Ground`] as it is told to the worker that makes it, in pixels.
enum Made {
    Mesh { seam: f32, blur: f32 },
    Blurred { blur: f32 },
}

impl Ground {
    // AppleMusicMeshBackdrop.kt MESH_BLUR.
    const MESH_BLUR: f32 = 44.;
    /// Ends the size of a page wanted, with what it is made of after it.
    const MARK: char = 'g';

    fn mark(self, scale: f32) -> String {
        let made = match self {
            Self::Mesh { seam } => {
                format!("{}r{}", (seam * scale).round(), Self::MESH_BLUR * scale)
            }
            Self::Soft(blur) => format!("s{}", blur * scale),
        };
        format!("{}{made}", Self::MARK)
    }

    fn read(text: &str) -> Option<Made> {
        if let Some(blur) = text.strip_prefix('s') {
            let blur = blur.parse().ok()?;
            return Some(Made::Blurred { blur });
        }
        let (seam, blur) = text.split_once('r')?;
        Some(Made::Mesh {
            seam: seam.parse().ok()?,
            blur: blur.parse().ok()?,
        })
    }
}

impl Artwork {
    /// The page this large that `ground` makes of a cover, once it is here.
    pub(crate) fn ground(
        &mut self,
        url: &str,
        ground: Ground,
        page: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let scale = window.scale_factor();
        let [width, height] =
            [page.width, page.height].map(|side| (f32::from(side) * scale).round() as u32);
        if width == 0 || height == 0 {
            return None;
        }
        let key = format!("{width}x{height}{} {url}", ground.mark(scale));
        self.load(&Resource::Embedded(key.into()), window, cx)?.ok()
    }
}

/// A picture out of the cache could not be painted, as it could not be made again: its file is gone. It is asked for as
/// if it had never been here.
fn lost(art: &Entity<Artwork>, image: Arc<RenderImage>, window: &Window, cx: &mut App) {
    let art = art.clone();
    window.defer(cx, move |_, cx| {
        art.update(cx, |cache, cx| cache.lose(&image, cx));
    });
}

pub fn picture(
    art: &Entity<Artwork>,
    url: Option<&str>,
    radius: f32,
    placeholder: bool,
) -> impl IntoElement {
    let art = art.clone();
    let painter = art.clone();
    let url = url.filter(|url| store::is_picture(url)).map(str::to_owned);
    canvas(
        move |bounds, window, cx| {
            // What stands just outside is there too: once in view, the tile may be moved along as it is.
            let seen = art.read(cx).seen(window).dilate(px(64.));
            let visible = seen.intersect(&bounds);
            if visible.size.width <= px(0.) || visible.size.height <= px(0.) {
                return None;
            }
            art.update(cx, |cache, cx| {
                let image = url.as_ref().and_then(|url| {
                    let scale = window.scale_factor();
                    let w = (f32::from(bounds.size.width) * scale).ceil() as u32;
                    let h = (f32::from(bounds.size.height) * scale).ceil() as u32;
                    cache
                        .load(
                            &Resource::Embedded(format!("{w}x{h} {url}").into()),
                            window,
                            cx,
                        )
                        .and_then(Result::ok)
                });
                image.map(|image| (image, None)).or_else(|| {
                    placeholder.then(|| (cache.holder.clone(), Some(cache.holder_color)))
                })
            })
        },
        move |bounds, result, window, cx| {
            let Some((image, holder_color)) = result else {
                return;
            };
            let corners = Corners {
                top_left: px(radius),
                top_right: px(radius),
                bottom_left: px(radius),
                bottom_right: px(radius),
            };
            let image_bounds = if let Some(color) = holder_color {
                let mut quad = fill(bounds, rgb(color));
                quad.corner_radii = corners;
                window.paint_quad(quad);
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let pad = w.min(h) * 0.3;
                let side = px(h.min((w - 2. * pad) / 0.512).min((h - 2. * pad) / 0.657));
                Bounds {
                    origin: bounds.center() - point(side / 2., side / 2.),
                    size: size(side, side),
                }
            } else {
                let dim = image.size(0);
                let w = dim.width.0 as f32;
                let h = dim.height.0 as f32;
                let scale =
                    (f32::from(bounds.size.width) / w).max(f32::from(bounds.size.height) / h);
                let (w, h) = (px(w * scale), px(h * scale));
                Bounds {
                    origin: bounds.center() - point(w / 2., h / 2.),
                    size: size(w, h),
                }
            };
            let painted =
                window.paint_image(bounds, image_bounds, corners, image.clone(), 0, false);
            if painted.is_err() {
                lost(&painter, image, window, cx);
            }
        },
    )
    .size_full()
    .absolute()
    .top_0()
    .left_0()
}

mod mesh;
pub(crate) mod soft;
pub(crate) mod store;
mod tile;
pub use tile::{ArtworkTile, Picture, playlist_gradient, title_tone};
pub(crate) use tile::{Lean, tilted_holder};

pub(crate) fn render_image(mut pixels: RgbaImage) -> Arc<RenderImage> {
    bgra(&mut pixels);
    Arc::new(RenderImage::new([Frame::new(pixels)]))
}

/// A picture [`fetch_image`] made for `key`. A window that has it keeps it in the memory for graphics: here it only
/// takes up as much again, and its file makes another.
fn remade_image(mut pixels: RgbaImage, key: &str) -> Arc<RenderImage> {
    bgra(&mut pixels);
    let key = key.to_owned();
    Arc::new(RenderImage::remade(pixels, move || {
        let made = fetch_image(&key, 0, |_| Err(None))?.image;
        let size = made.size(0);
        let bytes = made.pixels(0)?.to_vec();
        RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bytes)
    }))
}

fn bgra(pixels: &mut RgbaImage) {
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
}

/// The most pixels of a file that is read again while a frame is drawn: those of a `maxresdefault.jpg`, which take four
/// milliseconds.
const QUICK: u32 = 1280 * 720;

/// How wide YouTube's `hqdefault.jpg` is, the largest thumbnail every video has.
const HQ_WIDTH: u32 = 480;

fn rewrite(url: &str, width: u32, height: u32) -> String {
    let Some((_, remote)) = url.split_once("://") else {
        return url.into();
    };
    let Some((host, path)) = remote.split_once('/') else {
        return url.into();
    };
    if ["googleusercontent.com", "ggpht.com"].iter().any(|domain| {
        host == *domain
            || host
                .strip_suffix(domain)
                .is_some_and(|sub| sub.ends_with('.'))
    }) && let Some((start, size)) = url.rsplit_once("=w")
        && let Some((old_w, rest)) = size.split_once("-h")
    {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !old_w.is_empty() && old_w.bytes().all(|b| b.is_ascii_digit()) && digits > 0 {
            return format!("{start}=w{width}-h{height}{}", &rest[digits..]);
        }
    }
    if host == "music.youtube.com"
        && let Some(url) = mix_cover(url, width.max(height))
    {
        return url;
    }
    if host == "i.ytimg.com"
        && let Some((id, file)) = path.strip_prefix("vi/").and_then(|p| p.split_once('/'))
    {
        let suffix = file.find('?').map_or("", |i| &file[i..]);
        let variant = match width {
            0..=320 => "mqdefault",
            321..=HQ_WIDTH => "hqdefault",
            _ => return url.into(),
        };
        let origin = &url[..url.len() - path.len()];
        return format!("{origin}vi/{id}/{variant}.jpg{suffix}");
    }
    url.into()
}

/// The largest cover of a mix that is asked for. YouTube refuses one of 8000.
const MIX_COVER_LIMIT: u32 = 2000;

/// The cover of a mix (`image/mixart?r=…`) at another size. YouTube draws it at the width and the height that `r` begins
/// with: fields 2 and 3 of a protobuf, in base64. It refuses any that is not a square. None for every other address.
fn mix_cover(url: &str, side: u32) -> Option<String> {
    const WIDTH: u8 = 2 << 3;
    const HEIGHT: u8 = 3 << 3;
    let (start, drawn) = url.split_once("/image/mixart?r=")?;
    let (drawn, more) = drawn.split_at(drawn.find('&').unwrap_or(drawn.len()));
    let drawn = drawn.trim_end_matches("%3D").trim_end_matches('=');
    let drawn = URL_SAFE_NO_PAD.decode(drawn).ok()?;
    // A number is seven bits a byte, the lowest first, and its last byte has no eighth bit.
    let after = |bytes: &[u8], field: u8| {
        let number = bytes.strip_prefix(&[field])?;
        let last = number.iter().position(|byte| byte & 0x80 == 0)?;
        Some(number[last + 1..].to_vec())
    };
    let picture = after(&after(&drawn, WIDTH)?, HEIGHT)?;
    let mut size = Vec::new();
    let mut left = side.min(MIX_COVER_LIMIT);
    while left > 0x7f {
        size.push(left as u8 | 0x80);
        left >>= 7;
    }
    size.push(left as u8);
    let sized = [&[WIDTH], &size[..], &[HEIGHT], &size, &picture].concat();
    let sized = URL_SAFE_NO_PAD.encode(sized);
    Some(format!("{start}/image/mixart?r={sized}{more}"))
}

/// The path of a `file:` URI after its scheme, as Java's `File.toURI()` writes it: one slash, percent-encoded.
fn file_path(uri: &str) -> Option<String> {
    let raw = uri.strip_prefix("//").unwrap_or(uri).as_bytes();
    let mut path = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' {
            let hex = std::str::from_utf8(raw.get(i + 1..i + 3)?).ok()?;
            path.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            path.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8(path).ok()
}

fn fetch(agent: &ureq::Agent, key: &str, worker: usize, network: &Network) -> Fetch {
    let mut deferred = false;
    let result = fetch_image(key, worker, |url| {
        if !network.allowed.load(Ordering::Acquire) {
            deferred = true;
            return Err(None);
        }
        let relay = network.relay.lock().unwrap().clone();
        match relay {
            Some(server) => server.cover(url),
            None => agent.get(url).call(),
        }
        .map_err(Some)
    });
    match result {
        Some(image) if deferred => Fetch::Old(image),
        Some(image) => Fetch::Ready(image),
        None if deferred => Fetch::Deferred,
        None => Fetch::Failed,
    }
}

pub fn cache_directory() -> Option<PathBuf> {
    Some(cache_folder()?.join("simpmusic-artwork"))
}

/// macOS and Windows give each user a temporary folder of their own. Linux shares /tmp, where someone else could
/// lay a link in the way of what is written here.
pub(crate) fn cache_folder() -> Option<PathBuf> {
    Some(if cfg!(target_os = "linux") {
        env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(env::home_dir()?.join(".cache")))?
    } else {
        env::temp_dir()
    })
}

/// Deletes the oldest files until the rest fit in `limit`.
fn prune(directory: &Path, limit: u64) {
    let mut files: Vec<_> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let about = entry.metadata().ok()?;
            Some((about.modified().ok()?, about.len(), entry.path()))
        })
        .collect();
    files.sort_unstable_by_key(|(modified, ..)| Reverse(*modified));
    let mut kept = 0;
    for (_, bytes, path) in files {
        kept += bytes;
        if kept > limit {
            let _ = fs::remove_file(path);
        }
    }
}

fn fetch_image(
    key: &str,
    worker: usize,
    mut get: impl FnMut(&str) -> Result<ureq::http::Response<ureq::Body>, Option<ureq::Error>>,
) -> Option<Decoded> {
    let (dimensions, original) = key.split_once(' ')?;
    let (dimensions, material) = dimensions
        .strip_suffix('m')
        .map_or((dimensions, false), |d| (d, true));
    let (w, h) = dimensions.split_once('x')?;
    let (h, ground) = match h.split_once(Ground::MARK) {
        Some((h, ground)) => (h, Some(Ground::read(ground)?)),
        None => (h, None),
    };
    let (h, lean) = match h.split_once(Lean::MARK) {
        Some((h, lean)) => (h, Some(Lean::read(lean)?)),
        None => (h, None),
    };
    let (w, h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    let read_original = w == 0 && h == 0;
    // The picture the palette is read from: a page has no detail that a size of its own would add to.
    let sized = if read_original || ground.is_some() {
        original.into()
    } else {
        rewrite(original, w, h)
    };
    let directory = cache_directory()?;
    let mut hasher = DefaultHasher::new();
    sized.hash(&mut hasher);
    let cache_path = directory.join(format!("{:016x}", hasher.finish()));
    let decode = |bytes: &[u8]| -> Option<Read> {
        let mut decoder = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(64 * 1024 * 1024);
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        decoder.limits(limits);
        let image = decoder.decode().ok()?;
        if let Some(ground) = &ground {
            let cover = image.into_rgba8();
            let page = match *ground {
                Made::Mesh { seam, blur } => mesh::page(&cover, original, (w, h), seam, blur),
                Made::Blurred { blur } => soft::frosted(&cover, (w, h), blur, false),
            };
            return Some(Read {
                pixels: page,
                original: None,
                quick: false,
            });
        }
        if read_original {
            let aspect = image.width() as f32 / image.height().max(1) as f32;
            let rgba = image.into_rgba8();
            return Some(Read {
                pixels: RgbaImage::new(1, 1),
                original: Some(Original {
                    palette: if material {
                        Palette::default()
                    } else {
                        crate::palette::swatches(&rgba)
                    },
                    material_seed: material.then(|| crate::palette::artwork_seed(&rgba)),
                    aspect,
                    top_light: mesh::top_light(&rgba),
                }),
                quick: false,
            });
        }
        let quick = image.width() * image.height() <= QUICK;
        let factor = (w as f32 / image.width() as f32).max(h as f32 / image.height() as f32);
        let pixels = if factor < 1. {
            image
                .resize(
                    (image.width() as f32 * factor).ceil() as u32,
                    (image.height() as f32 * factor).ceil() as u32,
                    image::imageops::FilterType::Triangle,
                )
                .into_rgba8()
        } else {
            image.into_rgba8()
        };
        let pixels = match lean {
            Some(lean) => tile::tilt(&pixels, lean),
            None => pixels,
        };
        Some(Read {
            pixels,
            original: None,
            quick,
        })
    };
    // Before the cache and the network, as the player asks the downloads before its own cache.
    let kept_by_server = store::stored(original)
        .filter(|path| fs::metadata(path).is_ok_and(|m| m.len() <= ENCODED_LIMIT))
        .and_then(|path| decode(&fs::read(path).ok()?));
    if let Some(read) = kept_by_server {
        return Some(read.finish(key, true));
    }
    if original.starts_with(store::PICKED) {
        return None;
    }
    // A cover picked before there was a store, at a path the store could not take it over from.
    if let Some(path) = original.strip_prefix("file:") {
        let path = file_path(path)?;
        return fs::metadata(&path)
            .is_ok_and(|m| m.is_file() && m.len() <= ENCODED_LIMIT)
            .then(|| fs::read(&path).ok())
            .flatten()
            .and_then(|bytes| decode(&bytes))
            .map(|read| read.finish(key, true));
    }
    let kept = fs::metadata(&cache_path)
        .ok()
        .filter(|m| m.len() <= ENCODED_LIMIT);
    let read = || Some(decode(&fs::read(&cache_path).ok()?)?.finish(key, true));
    let fresh = kept.as_ref().is_some_and(|m| {
        m.modified()
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age < FRESH))
    });
    if fresh && let Some(image) = read() {
        return Some(image);
    }
    // An old one will do where no newer one can be had.
    let stale = || kept.as_ref().and_then(|_| read());
    let Some((bytes, image)) = download(&sized, original, &mut get)
        .and_then(|bytes| decode(&bytes).map(|image| (bytes, image)))
    else {
        return stale();
    };
    let mut kept = false;
    if fs::create_dir_all(&directory).is_ok() {
        let staging = cache_path.with_extension(format!("{}-{worker}", std::process::id()));
        kept = fs::write(&staging, bytes).is_ok() && fs::rename(&staging, &cache_path).is_ok();
        let _ = fs::remove_file(staging);
    }
    Some(image.finish(key, kept))
}

/// The picture at `sized`, or at another address of `original` where there is none.
fn download(
    sized: &str,
    original: &str,
    mut get: impl FnMut(&str) -> Result<ureq::http::Response<ureq::Body>, Option<ureq::Error>>,
) -> Option<Vec<u8>> {
    let response = get(sized)
        .or_else(|error| {
            // Only videos in HD have a maxresdefault.jpg, and a mix's cover is refused with a 400.
            let other = if sized == original {
                original.replace("maxresdefault", "hqdefault")
            } else {
                original.into()
            };
            let refused = match error {
                Some(ureq::Error::StatusCode(400)) => original.contains("/image/mixart?"),
                Some(ureq::Error::StatusCode(404)) => true,
                _ => false,
            };
            if sized != other && refused {
                get(&other)
            } else {
                Err(error)
            }
        })
        .ok()?;
    response
        .into_body()
        .with_config()
        .limit(ENCODED_LIMIT)
        .read_to_vec()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn rewrite_requests_the_drawn_size_without_touching_unrelated_hosts() {
        assert_eq!(
            rewrite(
                "https://lh3.googleusercontent.com/art=w120-h120-s-rj",
                320,
                180
            ),
            "https://lh3.googleusercontent.com/art=w320-h180-s-rj"
        );
        assert_eq!(
            rewrite("https://yt3.ggpht.com/art=w120-h120", 64, 64),
            "https://yt3.ggpht.com/art=w64-h64"
        );
        assert_eq!(
            rewrite(
                "https://i.ytimg.com/vi/test/maxresdefault.jpg?q=1",
                320,
                180
            ),
            "https://i.ytimg.com/vi/test/mqdefault.jpg?q=1"
        );
        assert_eq!(
            rewrite("https://i.ytimg.com/vi/test/maxresdefault.jpg", 321, 180),
            "https://i.ytimg.com/vi/test/hqdefault.jpg"
        );
        assert_eq!(
            rewrite("https://i.ytimg.com/vi/test/maxresdefault.jpg", 960, 540),
            "https://i.ytimg.com/vi/test/maxresdefault.jpg"
        );
        assert_eq!(
            rewrite("https://fake-googleusercontent.com/art=w12-h12", 24, 24),
            "https://fake-googleusercontent.com/art=w12-h12"
        );
    }

    #[::core::prelude::v1::test]
    fn the_cover_of_a_mix_is_asked_for_at_the_drawn_size() {
        let cover = |r: &str| format!("https://music.youtube.com/image/mixart?r={r}");
        // The same picture at 600, 160, 320, 100 and 2000.
        let given = cover("ENgEGNgEMgIIBw");
        for (width, height, r) in [
            (160, 160, "EKABGKABMgIIBw"),
            // Never anything but a square, which YouTube would refuse.
            (320, 180, "EMACGMACMgIIBw"),
            (99, 100, "EGQYZDICCAc"),
            (8000, 8000, "ENAPGNAPMgIIBw"),
        ] {
            assert_eq!(rewrite(&given, width, height), cover(r));
        }
        assert_eq!(
            rewrite(&cover("ENgEGNgEMgIIBw%3D%3D&x=1"), 160, 160),
            cover("EKABGKABMgIIBw&x=1")
        );
        for other in ["", "MgIIBw", "not base64!", "EA"] {
            assert_eq!(rewrite(&cover(other), 160, 160), cover(other));
        }
    }
    #[::core::prelude::v1::test]
    fn file_uris_from_java_become_paths() {
        assert_eq!(
            file_path("/Users/a/My%20covers/nh%E1%BA%A1c.jpg").as_deref(),
            Some("/Users/a/My covers/nhạc.jpg")
        );
        assert_eq!(file_path("///tmp/a.jpg").as_deref(), Some("/tmp/a.jpg"));
        assert_eq!(file_path("/tmp/%2"), None);
    }
    #[::core::prelude::v1::test]
    fn the_disk_cache_drops_its_oldest_files() {
        let directory = env::temp_dir().join(format!("simpmusic-prune-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let start = std::time::SystemTime::now() - Duration::from_secs(100);
        for (age, name) in ["old", "middle", "new"].iter().enumerate() {
            let file = fs::File::create(directory.join(name)).unwrap();
            file.set_len(10).unwrap();
            file.set_modified(start + Duration::from_secs(age as u64))
                .unwrap();
        }
        prune(&directory, 20);
        let left = |name| directory.join(name).exists();
        assert!(!left("old") && left("middle") && left("new"));
        fs::remove_dir_all(directory).unwrap();
    }
    #[::core::prelude::v1::test]
    fn a_picture_is_asked_for_again_after_a_day_and_the_old_one_kept_where_it_cannot_be_had() {
        let url = format!("https://example.invalid/{}.png", std::process::id());
        let key = format!("1x1 {url}");
        let mut png = Cursor::new(Vec::new());
        RgbaImage::new(1, 1)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let asked = std::cell::Cell::new(0);
        let there = |_: &str| {
            asked.set(asked.get() + 1);
            let body = ureq::Body::builder().data(png.get_ref().clone());
            Ok(ureq::http::Response::new(body))
        };
        let gone = |_: &str| {
            asked.set(asked.get() + 1);
            Err(Some(ureq::Error::ConnectionFailed))
        };
        assert!(fetch_image(&key, 0, there).is_some());
        assert!(fetch_image(&key, 0, there).is_some());
        assert_eq!(asked.get(), 1);
        let mut hasher = DefaultHasher::new();
        url.hash(&mut hasher);
        let name = format!("{:016x}", hasher.finish());
        let path = cache_directory().unwrap().join(name);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(std::time::SystemTime::now() - FRESH)
            .unwrap();
        assert!(fetch_image(&key, 0, gone).is_some());
        assert!(fetch_image(&key, 0, there).is_some());
        assert_eq!(asked.get(), 3);
        assert!(fetch_image(&key, 0, gone).is_some());
        assert_eq!(asked.get(), 3);
        fs::remove_file(path).unwrap();
    }
    #[::core::prelude::v1::test]
    fn lru_evicts_oldest_outside_the_frame_and_keeps_all_that_is_shown() {
        let mut cache = Lru::new(12);
        let sample = || Decoded {
            image: render_image(RgbaImage::new(1, 1)),
            original: None,
        };
        for key in ["a", "b", "c"] {
            cache.put(key.into(), sample(), false, |_| false, |_| {});
        }
        let _ = cache.get("a");
        let mut dropped = Vec::new();
        let id = cache.images["c"].image.id;
        cache.put(
            "d".into(),
            sample(),
            false,
            |key| key == "b",
            |image| dropped.push(image.id),
        );
        assert_eq!(dropped, [id]);
        assert_eq!(cache.bytes, 12);
        // A screen with more pictures than fit still shows every one of them.
        let never = |_| panic!("evicted current frame");
        cache.put("e".into(), sample(), false, |_| true, never);
        assert!(cache.get("e").is_some());
        assert_eq!(cache.bytes, 16);
        // They make room as soon as nobody shows them.
        cache.put("f".into(), sample(), false, |_| false, |_| {});
        assert_eq!(cache.bytes, 12);
    }
}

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

//! The frames of a video, in a file the server writes and this process maps. `FrameFile` in the server's
//! VideoFrames.kt lays it out: a header, one more for each of three frames, then their pixels. Everything is
//! little-endian, as every machine this app runs on is.

use memmap2::{MmapOptions, MmapRaw};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering, fence},
};

const MAGIC: u32 = u32::from_le_bytes(*b"SMPV");
const LAYOUT: u32 = 1;
/// Where the header keeps the room of one frame, how many there are and the number of the newest.
const ROOM: usize = 8;
const COUNT: usize = 12;
const LATEST: usize = 16;
const SLOTS: usize = 3;
/// The header of a frame: its number, which is 0 while it is being written, its width, its height and its stride.
const SLOT_HEADERS: usize = 64;
const SLOT_HEADER: usize = 64;
const PIXELS: usize = 4096;
const LONGEST_SIDE: u32 = 8192;
/// The writer has to pass the reader three times over to spoil one copy, so a second try is already rare.
const TRIES: usize = 4;

/// One whole frame: blue, green, red and a full alpha for each pixel, without padding.
pub struct Frame {
    pub number: u32,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct Reader {
    path: PathBuf,
    /// Taken only when the reader goes, since Windows does not delete a file that is mapped.
    memory: Option<MmapRaw>,
    room: usize,
}

impl Reader {
    pub fn open(path: &Path) -> Option<Self> {
        let memory = MmapOptions::new()
            .map_raw_read_only(&File::open(path).ok()?)
            .ok()?;
        let header = |at| number(&memory, at);
        if memory.len() < PIXELS
            || [header(0), header(4), header(COUNT)] != [MAGIC, LAYOUT, SLOTS as u32]
        {
            return None;
        }
        let room = header(ROOM) as usize;
        (memory.len() >= PIXELS + SLOTS * room).then(|| Self {
            path: path.to_owned(),
            room,
            memory: Some(memory),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The newest frame, unless it is the one numbered `shown` or none can be had whole.
    pub fn read(&self, shown: u32) -> Option<Frame> {
        let memory = self.memory.as_ref()?;
        for _ in 0..TRIES {
            let latest = number(memory, LATEST);
            if latest == 0 || latest == shown {
                return None;
            }
            if let Some(frame) = self.copy(memory, latest) {
                return Some(frame);
            }
        }
        None
    }

    fn copy(&self, memory: &MmapRaw, latest: u32) -> Option<Frame> {
        let slot = latest as usize % SLOTS;
        let header = SLOT_HEADERS + slot * SLOT_HEADER;
        if number(memory, header) != latest {
            return None;
        }
        let [width, height, stride] = [4, 8, 12].map(|at| number(memory, header + at));
        let (row, stride) = (width as usize * 4, stride as usize);
        if !(1..=LONGEST_SIDE).contains(&width)
            || !(1..=LONGEST_SIDE).contains(&height)
            || stride < row
            || stride.checked_mul(height as usize)? > self.room
        {
            return None;
        }
        let mut pixels: Vec<u8> = Vec::with_capacity(row * height as usize);
        for line in 0..height as usize {
            // SAFETY: `open` saw that every frame's room lies in the map and the test above that this row lies in the
            // room. The writer may change the bytes meanwhile; the number read again below tells, and drops them.
            unsafe {
                let from = memory
                    .as_ptr()
                    .add(PIXELS + slot * self.room + line * stride);
                std::ptr::copy_nonoverlapping(from, pixels.as_mut_ptr().add(line * row), row);
            }
        }
        // SAFETY: the loop has written every one of these bytes.
        unsafe { pixels.set_len(row * height as usize) };
        fence(Ordering::Acquire);
        if number(memory, header) != latest {
            return None;
        }
        // mpv leaves the fourth byte as it finds it.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel[3] = u8::MAX;
        }
        Some(Frame {
            number: latest,
            width,
            height,
            pixels,
        })
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.memory = None;
        // The server deletes it as well: whoever goes last, or alone, leaves nothing behind.
        let _ = fs::remove_file(&self.path);
    }
}

fn number(memory: &MmapRaw, at: usize) -> u32 {
    debug_assert!(at.is_multiple_of(4) && at + 4 <= PIXELS);
    // SAFETY: a map starts on a page and is at least `PIXELS` long, so this is four aligned bytes in it.
    unsafe { &*memory.as_ptr().add(at).cast::<AtomicU32>() }.load(Ordering::Acquire)
}

/// The server's half, for the checks that have no server.
#[cfg(any(test, feature = "capture"))]
pub struct Writer {
    path: PathBuf,
    memory: MmapRaw,
    room: usize,
    latest: u32,
}

#[cfg(any(test, feature = "capture"))]
impl Writer {
    pub fn create(path: &Path, room: usize) -> std::io::Result<Self> {
        let file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        file.set_len((PIXELS + SLOTS * room) as u64)?;
        let writer = Self {
            path: path.to_owned(),
            memory: MmapOptions::new().map_raw(&file)?,
            room,
            latest: 0,
        };
        writer.put(4, LAYOUT);
        writer.put(ROOM, room as u32);
        writer.put(COUNT, SLOTS as u32);
        writer.put(0, MAGIC);
        Ok(writer)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn room(&self) -> usize {
        self.room
    }

    /// Four bytes a pixel, `width` of them a row.
    pub fn write(&mut self, width: u32, pixels: &[u8]) -> u32 {
        self.begin(width, pixels);
        fence(Ordering::Release);
        let header = SLOT_HEADERS + (self.latest as usize + 1) % SLOTS * SLOT_HEADER;
        self.latest += 1;
        self.put(header, self.latest);
        self.put(LATEST, self.latest);
        self.latest
    }

    /// Everything of the next frame but its number, which is where a writer that dies half-way stops.
    pub fn begin(&mut self, width: u32, pixels: &[u8]) {
        assert!(pixels.len() <= self.room);
        let slot = (self.latest as usize + 1) % SLOTS;
        let header = SLOT_HEADERS + slot * SLOT_HEADER;
        self.put(header, 0);
        fence(Ordering::Release);
        self.put(header + 4, width);
        self.put(header + 8, pixels.len() as u32 / 4 / width);
        self.put(header + 12, width * 4);
        // SAFETY: the file was made long enough for `SLOTS` times this room.
        unsafe {
            let to = self.memory.as_mut_ptr().add(PIXELS + slot * self.room);
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), to, pixels.len());
        }
    }

    fn put(&self, at: usize, value: u32) {
        // SAFETY: four aligned bytes of the header, as in `number`.
        unsafe { &*self.memory.as_ptr().add(at).cast::<AtomicU32>() }
            .store(value, Ordering::Release);
    }
}

#[cfg(any(test, feature = "capture"))]
impl Drop for Writer {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, SLOT_HEADER, SLOT_HEADERS, Writer};
    use std::{
        env, fs,
        path::PathBuf,
        sync::atomic::{AtomicBool, AtomicU32, Ordering},
        thread,
    };

    fn file(name: &str) -> PathBuf {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        env::temp_dir().join(format!("ring-{name}-{}-{number}", std::process::id()))
    }

    fn filled(width: usize, height: usize, with: u8) -> Vec<u8> {
        vec![with; width * height * 4]
    }

    #[test]
    fn a_frame_comes_out_as_it_went_in_with_a_full_alpha() {
        let mut writer = Writer::create(&file("whole"), 64).unwrap();
        let reader = Reader::open(writer.path()).unwrap();
        assert!(reader.read(0).is_none(), "nothing has been written yet");
        writer.write(2, &[1, 2, 3, 0, 4, 5, 6, 9]);
        let frame = reader.read(0).unwrap();
        assert_eq!((frame.number, frame.width, frame.height), (1, 2, 1));
        assert_eq!(frame.pixels, [1, 2, 3, 255, 4, 5, 6, 255]);
        assert!(reader.read(1).is_none(), "that one is already on screen");
    }

    #[test]
    fn no_copy_mixes_two_frames_however_fast_they_are_written() {
        const SIDE: usize = 128;
        let mut writer = Writer::create(&file("torn"), SIDE * SIDE * 4).unwrap();
        let reader = Reader::open(writer.path()).unwrap();
        writer.write(SIDE as u32, &filled(SIDE, SIDE, 1));
        let (enough, done) = (AtomicBool::new(false), AtomicBool::new(false));
        thread::scope(|scope| {
            scope.spawn(|| {
                // On a busy machine the reader may not get to run until the writer has been at it for a while.
                let mut number = 2u32;
                while number < 6_000 || number < 300_000 && !enough.load(Ordering::Acquire) {
                    writer.write(SIDE as u32, &filled(SIDE, SIDE, number as u8));
                    number += 1;
                }
                done.store(true, Ordering::Release);
            });
            let mut seen = 0;
            while !done.load(Ordering::Acquire) {
                let Some(frame) = reader.read(0) else {
                    continue;
                };
                let colour = frame.number as u8;
                let mixed = frame
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .position(|pixel| pixel[..3] != [colour; 3]);
                assert_eq!(mixed, None, "in frame {}", frame.number);
                seen += 1;
                enough.store(seen > 10, Ordering::Release);
            }
            assert!(seen > 10, "only {seen} frames were read");
        });
    }

    #[test]
    fn a_frame_that_changes_while_it_is_copied_is_dropped() {
        let mut writer = Writer::create(&file("late"), 64).unwrap();
        let reader = Reader::open(writer.path()).unwrap();
        writer.write(2, &filled(2, 2, 7));
        // The newest is still said to be the first, whose place a later one has begun to take.
        writer.put(SLOT_HEADERS + SLOT_HEADER, 0);
        assert!(reader.read(0).is_none());
        writer.put(SLOT_HEADERS + SLOT_HEADER, 4);
        assert!(reader.read(0).is_none());
        writer.put(SLOT_HEADERS + SLOT_HEADER, 1);
        assert_eq!(reader.read(0).unwrap().pixels[0], 7);
    }

    #[test]
    fn a_writer_that_dies_leaves_its_last_whole_frame() {
        let path = file("dead");
        let mut writer = Writer::create(&path, 64).unwrap();
        let reader = Reader::open(&path).unwrap();
        writer.write(2, &filled(2, 2, 1));
        writer.write(2, &filled(2, 2, 2));
        writer.begin(2, &filled(2, 1, 3));
        drop(writer);
        let frame = reader.read(1).unwrap();
        assert_eq!((frame.number, frame.height), (2, 2));
        assert!(
            frame
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[0] == 2)
        );
    }

    #[test]
    fn a_new_size_arrives_with_its_own_frame() {
        let mut writer = Writer::create(&file("size"), 256).unwrap();
        let reader = Reader::open(writer.path()).unwrap();
        writer.write(4, &filled(4, 2, 1));
        assert_eq!(size_of(&reader, 0), (4, 2));
        // Until the frame in the new size is whole, the old one still is.
        writer.begin(2, &filled(2, 8, 2));
        assert_eq!(size_of(&reader, 0), (4, 2));
        writer.write(2, &filled(2, 8, 2));
        assert_eq!(size_of(&reader, 1), (2, 8));
    }

    fn size_of(reader: &Reader, shown: u32) -> (u32, u32) {
        let frame = reader.read(shown).unwrap();
        assert_eq!(frame.pixels.len() as u32, frame.width * frame.height * 4);
        (frame.width, frame.height)
    }

    #[test]
    fn a_header_that_does_not_fit_the_file_is_not_believed() {
        let path = file("header");
        let mut writer = Writer::create(&path, 64).unwrap();
        writer.write(2, &filled(2, 2, 1));
        let reader = Reader::open(&path).unwrap();
        let header = SLOT_HEADERS + SLOT_HEADER;
        // Taller than its room, wider than its stride, larger than any screen, nothing at all.
        for (width, height, stride) in [(2, 9, 8), (4, 2, 8), (9_000, 1, 36_000), (0, 0, 0)] {
            writer.put(header + 4, width);
            writer.put(header + 8, height);
            writer.put(header + 12, stride);
            assert!(reader.read(0).is_none(), "{width}x{height} at {stride}");
        }
        writer.put(super::ROOM, 1 << 20);
        assert!(Reader::open(&path).is_none(), "the room is not in the file");
        let other = file("other");
        fs::write(&other, vec![0; 8192]).unwrap();
        assert!(Reader::open(&other).is_none());
        fs::remove_file(&other).unwrap();
    }

    #[test]
    fn whoever_goes_last_leaves_no_file() {
        let path = file("gone");
        let writer = Writer::create(&path, 64).unwrap();
        let reader = Reader::open(&path).unwrap();
        drop(reader);
        assert!(!path.exists(), "the reader left it behind");
        drop(writer);
        let writer = Writer::create(&path, 64).unwrap();
        drop(writer);
        assert!(!path.exists(), "the writer left it behind");
    }
}

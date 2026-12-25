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

//! The listening receipt (ListeningReceipt.kt).

use super::SharedPicture;
use crate::{
    components::drawing::{Area, Block, Drawing, Pen, Words},
    i18n::figures,
    t,
    theme::{
        Theme,
        typography::{MONO_FAMILY, Role, Type},
    },
};
use gpui_kit::{base::LayoutDirection, *};
use image::{Frame, RgbaImage};
use jiff::civil::Date;
use std::sync::{Arc, OnceLock};

const LINES: usize = 10;
const WIDTH: f32 = 340.;
const PAD: f32 = 20.;
const QTY: f32 = 40.;
const AMT: f32 = 54.;
const BARCODE: (f32, f32) = (210., 42.);
const INK: u32 = 0x1c1c1c;
const PAPER: u32 = 0xe4e4e4;
const SLOT: u32 = 0x141414;
/// The slip in the card's slot: 340 points at this size leave a margin either side of 68.
const SLIP: f32 = 0.17;

/// One printed row: how often it was played, what it was, and how long it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct ReceiptLine {
    pub plays: i64,
    pub item: String,
    pub seconds: i64,
}

impl ReceiptLine {
    pub fn new(plays: i64, title: &str, artists: &str, seconds: i64) -> Self {
        let item = [without_guests(title), artists.to_owned()]
            .into_iter()
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" - ");
        Self {
            plays,
            item,
            seconds,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Receipt {
    period: SharedString,
    order: i64,
    name: Option<SharedString>,
    printed_on: Date,
    lines: Vec<ReceiptLine>,
    /// Behind the barcode and the auth code: the same ten songs always print the same marks.
    seed: u32,
}

impl Receipt {
    /// `songs` are the most played first, each with its title as it is stored.
    pub fn new(
        period: impl Into<SharedString>,
        order: i64,
        name: Option<SharedString>,
        printed_on: Date,
        songs: impl IntoIterator<Item = (String, ReceiptLine)>,
    ) -> Self {
        let (titles, lines): (Vec<_>, Vec<_>) = songs.into_iter().take(LINES).unzip();
        Self {
            period: period.into(),
            order,
            name,
            printed_on,
            lines,
            seed: fnv1a(&titles.join("|")),
        }
    }

    pub fn period(&self) -> SharedString {
        self.period.clone()
    }

    fn items(&self) -> i64 {
        self.lines.iter().map(|line| line.plays).sum()
    }

    /// Each line costs QTY × AMT, and the total is their sum.
    fn total_seconds(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| line.plays * line.seconds.max(0))
            .sum()
    }

    fn auth_code(&self) -> String {
        format!("{:06}", self.seed % 1_000_000)
    }

    pub fn draw(&self, width: f32, window: &mut Window, cx: &mut App) -> SharedPicture {
        SharedPicture::new(self.print(width, window, cx))
    }

    fn print(&self, width: f32, window: &mut Window, cx: &mut App) -> Drawing {
        let mut roll = Roll {
            rtl: LayoutDirection::global(cx).is_rtl(),
            pen: Pen::new(Theme::current(cx), window, cx),
            y: 40.,
            width,
            printed: Vec::new(),
        };
        let ink = Hsla::from(rgb(INK));
        let poppins = |size: f32, roll: &Roll| {
            Words::sized(Role::BodyLarge, size, &roll.pen.theme)
                .color(ink)
                .align(TextAlign::Center)
        };
        let brand = poppins(38., &roll).leading(40. / 38.).bold();
        roll.text(brand, "SIMPMUSIC");
        roll.y += 11.;
        let period = poppins(14., &roll).leading(18. / 14.);
        roll.text(period, &self.period.to_uppercase());
        roll.y += 36.;

        let order = format!("{:04}", self.order);
        let order = match &self.name {
            Some(name) => t!(receipt_order, order, name),
            None => t!(receipt_order_anonymous, order.as_str()),
        };
        roll.line(&order);
        let date = self.printed_on;
        roll.line(&t!(
            receipt_date,
            figures::weekday_full(date.weekday()),
            figures::month_full(date.month()),
            date.day(),
            date.year()
        ));
        roll.rule();
        roll.row(t!(receipt_qty), t!(receipt_item), t!(receipt_amount));
        roll.rule();
        for line in &self.lines {
            roll.row(&line.plays.to_string(), &line.item, &clock(line.seconds));
        }
        roll.rule();
        roll.sum(t!(receipt_item_count), &self.items().to_string());
        roll.sum(t!(receipt_total), &total(self.total_seconds()));
        roll.rule();
        roll.y += 14.;
        roll.line(&t!(receipt_card, date.year()));
        roll.line(&t!(receipt_auth_code, self.auth_code()));
        if let Some(name) = &self.name {
            roll.line(&t!(receipt_cardholder, name));
        }
        roll.y += 26.;
        roll.text(
            mono(16., 20.).align(TextAlign::Center),
            &t!(receipt_thanks).to_uppercase(),
        );
        roll.y += 10.;
        for (x, bar) in barcode(self.seed, BARCODE.0 as i32) {
            let x = (width - BARCODE.0) / 2. + x as f32;
            roll.printed
                .push(Print::Bar(Area::new(x, roll.y, bar as f32, BARCODE.1)));
        }
        roll.y += BARCODE.1 + 4.;
        roll.text(mono(14., 18.).align(TextAlign::Center), "simpmusic.org");
        roll.finish()
    }
}

fn mono(size: f32, line: f32) -> Words {
    Words::styled(Type::of(MONO_FAMILY, size, rgb(INK).into())).leading(line / size)
}

enum Print {
    Text(Block, f32, f32),
    Bar(Area),
    Rule(f32),
}

/// Paper coming out of the printer: every print moves it on. It is as long as what was printed.
struct Roll<'a> {
    pen: Pen<'a>,
    y: f32,
    width: f32,
    rtl: bool,
    printed: Vec<Print>,
}

impl Roll<'_> {
    fn inner(&self) -> f32 {
        self.width - 2. * PAD
    }
    fn lay(&self, words: Words, text: &str, width: f32, lines: usize) -> Block {
        words
            .text(text)
            .lay(width, lines, self.pen.window, self.pen.cx)
            .within(width)
    }
    fn text(&mut self, words: Words, text: &str) {
        let block = self.lay(words, text, self.inner(), usize::MAX);
        let height = block.height;
        self.printed.push(Print::Text(block, PAD, self.y));
        self.y += height;
    }
    fn line(&mut self, text: &str) {
        self.text(mono(16., 20.), &text.to_uppercase());
    }
    fn rule(&mut self) {
        self.printed.push(Print::Rule(self.y + 6. + 0.75));
        self.y += 13.5;
    }
    /// QTY, ITEM and AMT in their columns, which turn round where reading does.
    fn row(&mut self, qty: &str, item: &str, amount: &str) {
        let room = self.inner() - QTY - AMT;
        let (start, end) = if self.rtl {
            (TextAlign::Right, TextAlign::Left)
        } else {
            (TextAlign::Left, TextAlign::Right)
        };
        let words = || mono(16., 20.);
        // A mix of a hundred minutes has more digits than its column: the last one is cut off.
        let amount = words().align(end).text(amount);
        let cells = [
            (
                self.lay(words().align(start).clipped(), &qty.to_uppercase(), QTY, 1),
                0.,
            ),
            (
                self.lay(words().align(start), &item.to_uppercase(), room, 2),
                QTY,
            ),
            (
                amount.line(self.pen.window, self.pen.cx).cut_to(AMT),
                QTY + room,
            ),
        ];
        self.y += 2.;
        let mut height = 0_f32;
        for (block, x) in cells {
            let width = block.width;
            height = height.max(block.height);
            let x = if self.rtl {
                self.inner() - x - width
            } else {
                x
            };
            self.printed.push(Print::Text(block, PAD + x, self.y));
        }
        self.y += height + 4.;
    }
    fn sum(&mut self, label: &str, value: &str) {
        let (left, right) = if self.rtl {
            (value.to_owned(), label.to_uppercase())
        } else {
            (label.to_uppercase(), value.to_owned())
        };
        self.y += 3.;
        let mut height = 0_f32;
        for (text, align) in [(left, TextAlign::Left), (right, TextAlign::Right)] {
            let block = self.lay(mono(16., 20.).align(align), &text, self.inner(), 1);
            height = height.max(block.height);
            self.printed.push(Print::Text(block, PAD, self.y));
        }
        self.y += height + 3.;
    }
    fn finish(mut self) -> Drawing {
        let height = self.y + 16.;
        let sheet = Area::new(0., 0., self.width, height);
        self.pen.fill(sheet, 0., rgb(PAPER).into());
        self.pen.tiles(sheet, paper());
        let ink = Hsla::from(rgb(INK));
        for print in &self.printed {
            match print {
                Print::Text(block, x, y) => self.pen.text(block, *x, *y),
                Print::Bar(area) => self.pen.fill(*area, 0., ink),
                Print::Rule(y) => self.pen.dashes(
                    vec![(PAD, *y), (self.width - PAD, *y)],
                    false,
                    1.5,
                    ink,
                    (4.5, 3.),
                ),
            }
        }
        self.pen.finish(self.width, height)
    }
}

/// The scanned sheet. Laid edge to edge and repeated, a long receipt is more paper, not stretched paper.
fn paper() -> &'static Arc<RenderImage> {
    static PAPER: OnceLock<Arc<RenderImage>> = OnceLock::new();
    PAPER.get_or_init(|| {
        let scan = image::load_from_memory(include_bytes!(
            "../../../../composeApp/src/commonMain/composeResources/drawable/receipt_paper.jpg"
        ))
        .expect("embedded receipt paper");
        // The scan is grey, so red and blue need no swap.
        Arc::new(RenderImage::new([Frame::new(scan.into_rgba8())]))
    })
}

/// `Song (feat. A, B & C)` → `Song`: the guest list is what pushes a title past its two rows.
fn without_guests(title: &str) -> String {
    const NAMES: [&str; 5] = ["featuring", "feat.", "feat", "ft.", "ft"];
    let mut kept = String::with_capacity(title.len());
    let mut rest = title;
    while let Some(open) = rest.find(['(', '[']) {
        let inside = &rest[open + 1..];
        let guests = NAMES.iter().any(|name| {
            inside
                .get(..name.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(name))
                && inside[name.len()..].starts_with(|c: char| c.is_ascii_whitespace())
        });
        match inside.find([')', ']']).filter(|_| guests) {
            Some(close) => {
                kept.push_str(rest[..open].trim_end_matches(|c: char| c.is_ascii_whitespace()));
                rest = &inside[close + 1..];
            }
            None => {
                kept.push_str(&rest[..=open]);
                rest = inside;
            }
        }
    }
    kept.push_str(rest);
    let kept = kept.trim();
    if kept.is_empty() { title } else { kept }.to_owned()
}

/// `3:20`, the price column. A song whose length was never stored prints as dashes.
fn clock(seconds: i64) -> String {
    if seconds <= 0 {
        "--:--".to_owned()
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// `3:17:23`, the hours always shown.
fn total(seconds: i64) -> String {
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// 32-bit FNV-1a over Kotlin's characters, so that one list of songs is one number in both apps.
fn fnv1a(text: &str) -> u32 {
    text.encode_utf16().fold(0x811c_9dc5, |hash, unit| {
        (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193)
    })
}

/// Bars one to four units wide, each a unit apart, some three in five of them drawn. It is no real code.
fn barcode(seed: u32, width: i32) -> Vec<(i32, i32)> {
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state % 1000) as f32 / 1000.
    };
    let mut bars = Vec::new();
    let mut x = 0;
    while x < width {
        let bar = 1 + (next() * 3.2) as i32;
        if next() > 0.42 {
            bars.push((x, bar));
        }
        x += bar + 1;
    }
    bars
}

/// The real receipt, shrunk and coming out of a dark slot like paper out of a till.
#[derive(IntoElement)]
pub struct ReceiptSlot(pub Receipt);

struct Slip {
    receipt: Receipt,
    scale: f32,
    image: Arc<RenderImage>,
}

impl RenderOnce for ReceiptSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let slip = window.use_keyed_state("receipt-slip", cx, |_, _| None::<Slip>);
        let scale = window.scale_factor();
        let current = slip
            .read(cx)
            .as_ref()
            .filter(|slip| slip.receipt == self.0 && slip.scale == scale)
            .map(|slip| slip.image.clone());
        let image = current.unwrap_or_else(|| {
            let mut pixels = self
                .0
                .print(WIDTH, window, cx)
                .raster(scale * SLIP, cx)
                .paint();
            to_window(&mut pixels);
            let image = Arc::new(RenderImage::new([Frame::new(pixels)]));
            let fresh = Slip {
                receipt: self.0,
                scale,
                image: image.clone(),
            };
            // Nothing else asks for it again: this very frame draws the new one.
            let old = slip.update(cx, |slip, _| slip.replace(fresh));
            if let Some(old) = old {
                cx.drop_image(old.image, Some(window));
            }
            image
        });
        let size = image.size(0);
        let side = |pixels: DevicePixels| px(pixels.0 as f32 / scale);
        div()
            .size_full()
            .relative()
            .bg(rgb(SLOT))
            .flex()
            .justify_center()
            .child(
                img(image)
                    .mt(px(8.))
                    .flex_shrink_0()
                    .w(side(size.width))
                    .h(side(size.height)),
            )
    }
}

fn to_window(pixels: &mut RgbaImage) {
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::{Receipt, ReceiptLine, barcode, clock, fnv1a, total, without_guests};
    use jiff::civil::date;

    fn receipt(rows: &[(&str, i64, i64)]) -> Receipt {
        Receipt::new(
            "Last 30 days",
            12,
            None,
            date(2026, 12, 23),
            rows.iter().map(|(title, plays, seconds)| {
                (
                    (*title).to_owned(),
                    ReceiptLine::new(*plays, title, "Someone", *seconds),
                )
            }),
        )
    }

    #[test]
    fn the_total_is_plays_times_length() {
        let receipt = receipt(&[("A", 3, 200), ("B", 2, 0), ("C", 10, 3600)]);
        assert_eq!(receipt.items(), 15);
        assert_eq!(receipt.total_seconds(), 600 + 36_000);
        assert_eq!(total(receipt.total_seconds()), "10:10:00");
        assert_eq!([clock(200), clock(0), clock(61)], ["3:20", "--:--", "1:01"]);
    }

    #[test]
    fn ten_songs_are_printed_and_only_they_make_the_code() {
        let rows: Vec<_> = (0..12)
            .map(|n| ["a", "b", "c", "d"][n % 4])
            .map(|title| (title, 1, 60))
            .collect();
        let long = receipt(&rows);
        assert_eq!(long.items(), 10);
        assert_eq!(long, receipt(&rows[..10]));
        assert_ne!(long.auth_code(), receipt(&rows[..9]).auth_code());
        assert_eq!(long.auth_code().len(), 6);
    }

    #[test]
    fn the_marks_are_the_kotlin_apps() {
        // FNV-1a's own test vectors; a character outside ASCII counts once, as a Kotlin Char does.
        assert_eq!(
            [fnv1a(""), fnv1a("a"), fnv1a("foobar")],
            [0x811c_9dc5, 0xe40c_292c, 0xbf9c_f968]
        );
        assert_eq!(
            fnv1a("ư"),
            (0x811c_9dc5_u32 ^ 0x1b0).wrapping_mul(0x0100_0193)
        );
        let bars = barcode(fnv1a("a|b"), 210);
        assert_eq!(bars, barcode(fnv1a("a|b"), 210));
        assert!(
            bars.iter()
                .all(|(x, bar)| (0..210).contains(x) && (1..=4).contains(bar))
        );
        assert!(
            bars.windows(2)
                .all(|pair| pair[1].0 > pair[0].0 + pair[0].1)
        );
    }

    #[test]
    fn guests_leave_the_title() {
        for (title, kept) in [
            ("Song (feat. A, B & C)", "Song"),
            ("Song [Ft. A] (Live)", "Song (Live)"),
            ("Song (FEATURING A)", "Song"),
            ("Feather (feather light)", "Feather (feather light)"),
            ("Song (feat. A", "Song (feat. A"),
            ("(feat. A)", "(feat. A)"),
        ] {
            assert_eq!(without_guests(title), kept);
        }
        assert_eq!(ReceiptLine::new(1, "Song", " ", 1).item, "Song");
    }
}

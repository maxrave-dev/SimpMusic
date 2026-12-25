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

use super::on_card;
use crate::{
    components::{
        Act,
        button::Clickable,
        crossfade::{crossfade, stacked},
        text::Text,
    },
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};

/// The share of the card's width they have to themselves.
const WIDTH: f32 = 0.78;
const LINE_HEIGHT: f32 = 1.75; // of the text's size
/// What stays free between the strips of two lines, and how far a strip reaches past both ends of its line.
const GAP: f32 = 3.;
const REACH: f32 = 6.;
const FADE: u64 = 300;

/// Text on black strips, one a line and only as wide as that line, so that a title of several lines reads as a stack of
/// them. While the song is paused they give way to plain text.
#[derive(IntoElement)]
pub struct Label {
    text: SharedString,
    role: Role,
    size: f32,
    lines: usize,
    strip: f32,
    quiet: bool,
}

impl Label {
    pub fn new(text: impl Into<SharedString>, strip: f32) -> Self {
        Self {
            text: text.into(),
            role: Role::LabelMedium,
            size: 16.,
            lines: 1,
            strip,
            quiet: false,
        }
    }

    pub fn height(cx: &App) -> f32 {
        16. * LINE_HEIGHT * Theme::current(cx).appearance.text_scale
    }

    fn title(text: SharedString, strip: f32) -> Self {
        Self {
            role: Role::TitleMedium,
            lines: 3,
            ..Self::new(text, strip)
        }
    }

    fn artists(text: SharedString, strip: f32) -> Self {
        Self {
            role: Role::BodyMedium,
            size: 14.,
            lines: 2,
            quiet: true,
            ..Self::new(text, strip)
        }
    }
}

/// Where each line of a text laid out starts and ends, without the space it was broken at.
fn extents(layout: &TextLayout) -> Vec<(Pixels, Pixels)> {
    let text = layout.text();
    let mut before = 0;
    let mut lines = Vec::new();
    for line in layout.line_layouts() {
        let glyphs: Vec<_> = line
            .unwrapped_layout
            .runs
            .iter()
            .flat_map(|run| {
                run.glyphs
                    .iter()
                    .map(|glyph| (glyph.index, glyph.position.x))
            })
            .collect();
        let starts = line.wrap_boundaries.iter().map(|boundary| {
            let runs = &line.unwrapped_layout.runs;
            runs[..boundary.run_ix]
                .iter()
                .map(|run| run.glyphs.len())
                .sum::<usize>()
                + boundary.glyph_ix
        });
        let mut from = 0;
        for to in starts.chain([glyphs.len()]) {
            let blank =
                |glyph: &(usize, Pixels)| text[before + glyph.0..].starts_with(char::is_whitespace);
            let mut last = to;
            while last > from && blank(&glyphs[last - 1]) {
                last -= 1;
            }
            let x = |at: usize| {
                glyphs
                    .get(at)
                    .map_or(line.unwrapped_layout.width, |glyph| glyph.1)
            };
            lines.push((x(from), x(last) - x(from)));
            from = to;
        }
        before += line.len() + 1;
    }
    lines
}

impl RenderOnce for Label {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let ink = if self.quiet {
            theme.scheme.on_surface_variant
        } else {
            theme.scheme.on_surface
        };
        let mut style = self.role.resolve(&theme, Some(self.size), Some(ink));
        style.custom_line_height(style.size * LINE_HEIGHT);
        let from_right = LayoutDirection::global(cx).is_rtl();
        let words = StyledText::new(self.text.clone());
        let layout = words.layout().clone();
        let strip = theme.scheme.surface_container_lowest.opacity(self.strip);
        let lines = self.lines;
        let strips = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                if strip.a <= 0. {
                    return;
                }
                let (place, high) = (layout.bounds(), layout.line_height());
                for (index, (_, width)) in extents(&layout).into_iter().take(lines).enumerate() {
                    let left = if from_right {
                        place.right() - width
                    } else {
                        place.left()
                    };
                    let top = place.top() + high * index as f32 + px(GAP / 2.);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(left - px(REACH), top),
                            size(width + px(2. * REACH), high - px(GAP)),
                        ),
                        strip,
                    ));
                }
            },
        )
        .absolute()
        .inset_0();
        let words = style
            .style(div().min_w_0(), &self.text, window, cx)
            .text_align(if from_right {
                TextAlign::Right
            } else {
                TextAlign::Left
            })
            .map(|el| {
                if lines == 1 {
                    el.truncate()
                } else {
                    el.line_clamp(lines).text_ellipsis()
                }
            })
            .child(words);
        div()
            .relative()
            .max_w_full()
            .px(px(REACH))
            .child(strips)
            .child(words)
    }
}

/// 48000 as "48K", 1234 as "1.2K" and 1500000 as "1.5M", the same in every language.
fn compact(count: i64) -> String {
    let (unit, mark) = match count {
        1_000_000.. => (1_000_000., "M"),
        1_000.. => (1_000., "K"),
        _ => return count.to_string(),
    };
    let value = count as f64 / unit;
    let tenths = (value * 10.).round() as i64;
    if value >= 10. || tenths % 10 == 0 {
        format!("{}{mark}", tenths / 10)
    } else {
        format!("{}.{}{mark}", tenths / 10, tenths % 10)
    }
}

/// What plays, in the corner of the card where reading starts: the title, who it is by and how often it was played.
#[derive(IntoElement)]
pub struct Labels {
    pub title: SharedString,
    pub artists: SharedString,
    /// Not there until the song's info has arrived.
    pub plays: Option<i64>,
    /// How much of the strips there is.
    pub strip: f32,
    /// How wide the place between the paddings of the card is.
    pub width: f32,
    pub open_artist: Act,
    pub open_info: Act,
}

impl RenderOnce for Labels {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let colors = Theme::current(cx).scheme;
        let strip = self.strip;
        let layers = crossfade("cloud-plays-shown", self.plays, FADE, window, cx);
        let mut press = |id: &'static str, label: SharedString, face: Div, act: Act| {
            Clickable {
                id: id.into(),
                label,
                face: face.relative(),
                ink: colors.on_surface,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(on_card(act)),
            }
            .render(window, cx)
            .max_w_full()
        };
        let artists = Label::artists(self.artists.clone(), strip);
        let artists = press(
            "player-artist",
            self.artists,
            div().max_w_full().child(artists),
            self.open_artist,
        );
        // One on its way out keeps its own count, and is no button any more.
        let plays = stacked(layers, |plays| {
            let row = div().flex().when(rtl, |row| row.flex_row_reverse());
            let leaving = plays != self.plays;
            row.children(plays.map(|plays| {
                let words: SharedString = t!(soundcloud_play_count_info, compact(plays)).into();
                let face = div()
                    .px(px(REACH))
                    .py(px(2.))
                    .bg(colors.surface_container_lowest.opacity(strip))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(icon(Icon::PlayArrow, 14., colors.on_surface))
                    .child(
                        Text::new(words.clone())
                            .role(Role::BodyMedium)
                            .size(12.)
                            .color(colors.on_surface)
                            .lines(1),
                    );
                let chip = if leaving {
                    face.into_any_element()
                } else {
                    let act = self.open_info.clone();
                    press("cloud-plays", words, face, act).into_any_element()
                };
                div().mt(px(6.)).child(chip)
            }))
        });
        div()
            .w(px(self.width * WIDTH))
            .flex()
            .flex_col()
            .when(rtl, |column| column.items_end())
            .when(!rtl, |column| column.items_start())
            .child(Label::title(self.title, strip))
            .child(artists)
            .child(plays)
    }
}

#[cfg(test)]
mod tests {
    use super::compact;

    #[::core::prelude::v1::test]
    fn a_count_is_told_in_as_few_figures_as_the_app_tells_it() {
        for (count, told) in [
            (999, "999"),
            (1_000, "1K"),
            (1_234, "1.2K"),
            (9_990, "10K"),
            (48_960, "49K"),
            (1_500_000, "1.5M"),
            (12_345_678, "12M"),
        ] {
            assert_eq!(compact(count), told);
        }
    }
}

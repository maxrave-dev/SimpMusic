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

use super::{Area, Drawing, Mark, bar, dash_pieces};
use gpui_kit::*;

impl Drawing {
    pub(crate) fn view(&self) -> Div {
        let drawing = self.clone();
        div()
            .flex_shrink_0()
            .w(px(self.size.0))
            .h(px(self.size.1))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| drawing.paint(bounds.origin, window, cx),
                )
                .size_full(),
            )
    }

    pub(crate) fn paint(&self, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let place = |area: Area| {
            Bounds::new(
                origin + point(px(area.x), px(area.y)),
                size(px(area.w), px(area.h)),
            )
        };
        let spot = |&(x, y): &(f32, f32)| origin + point(px(x), px(y));
        for mark in self.marks.iter() {
            match mark {
                Mark::Fill {
                    area,
                    radius,
                    color,
                } => window.paint_quad(fill(place(*area), *color).corner_radii(px(*radius))),
                Mark::Shade {
                    area,
                    radius,
                    stops,
                } => shade(place(*area), *radius, stops, window),
                Mark::Picture {
                    area,
                    whole,
                    radius,
                    image,
                } => {
                    let corners = Corners::all(px(*radius));
                    let _ = window.paint_image(
                        place(*area),
                        place(*whole),
                        corners,
                        image.clone(),
                        0,
                        false,
                    );
                }
                Mark::Shape { points, color } => polygon(points.iter().map(spot), *color, window),
                Mark::Stroke {
                    points,
                    closed,
                    width,
                    color,
                    dash,
                } => {
                    if let Some(dash) = dash {
                        for (from, to) in dash_pieces(points, *closed, *dash) {
                            polygon(bar(from, to, *width).iter().map(spot), *color, window);
                        }
                        continue;
                    }
                    let mut path = PathBuilder::stroke(px(*width)).with_style(PathStyle::Stroke(
                        StrokeOptions {
                            line_width: *width,
                            line_cap: LineCap::Round,
                            line_join: LineJoin::Round,
                            ..StrokeOptions::default()
                        },
                    ));
                    let points: Vec<_> = points.iter().map(spot).collect();
                    path.add_polygon(&points, *closed);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, *color);
                    }
                }
                Mark::Symbol { name, area, color } => {
                    let _ = window.paint_svg(
                        place(*area),
                        (*name).into(),
                        None,
                        TransformationMatrix::unit(),
                        *color,
                        cx,
                    );
                }
                Mark::Text { line, x, baseline } => {
                    // Painted in a box that is only as high as the letters, so its top is the baseline less them.
                    let (up, down) = (line.shaped.ascent, line.shaped.descent);
                    let at = origin + point(px(*x), px(*baseline) - up);
                    let edge = px(line.edge);
                    let copies: &[(f32, f32)] = if line.edge > 0. {
                        &[(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (0., 0.)]
                    } else {
                        &[(0., 0.)]
                    };
                    let mask = line.cut.map(|cut| ContentMask {
                        bounds: Bounds::new(at, size(px(cut), up + down)),
                    });
                    window.with_content_mask(mask, |window| {
                        for (dx, dy) in copies {
                            let _ = line.shaped.paint(
                                at + point(edge * *dx, edge * *dy),
                                up + down,
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                        }
                    });
                }
            }
        }
    }
}

fn polygon(points: impl Iterator<Item = Point<Pixels>>, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.add_polygon(&points.collect::<Vec<_>>(), true);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn shade(bounds: Bounds<Pixels>, radius: f32, stops: &[(f32, Hsla)], window: &mut Window) {
    if let [(_, from), (_, to)] = stops {
        let blend = linear_gradient(
            180.,
            linear_color_stop(*from, 0.),
            linear_color_stop(*to, 1.),
        );
        window.paint_quad(fill(bounds, blend).corner_radii(px(radius)));
        return;
    }
    // Bands that meet between two device pixels show a line where they overlap.
    let scale = window.scale_factor();
    let edge = |t: f32| {
        let y = f32::from(bounds.top() + bounds.size.height * t);
        px((y * scale).round() / scale)
    };
    for pair in stops.windows(2) {
        let ((top, from), (bottom, to)) = (pair[0], pair[1]);
        window.paint_quad(fill(
            Bounds::from_corners(
                point(bounds.left(), edge(top)),
                point(bounds.right(), edge(bottom)),
            ),
            linear_gradient(180., linear_color_stop(from, 0.), linear_color_stop(to, 1.)),
        ));
    }
}

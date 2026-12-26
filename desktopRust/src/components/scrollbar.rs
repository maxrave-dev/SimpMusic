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

use super::Anchor;
use crate::theme::{color::NEUTRAL_GRAY, motion::tween};
use gpui_kit::{
    base::{
        AxisExt as _, Scrollbar as Behavior, ScrollbarHandle, ScrollbarMode, ScrollbarStyles,
        motion::transition,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{cell::Cell, rc::Rc, time::Duration};

const WIDTH: Pixels = px(4.); // Scrollbar.jvm.kt:60–66
const MINIMUM: Pixels = px(8.);

/// What scrolls, told as if its viewport were the bar's own track: a page's bar ends clear of what floats over it.
#[derive(Clone)]
struct Handle {
    scrolls: Rc<dyn ScrollbarHandle>,
    track: Option<Bounds<Pixels>>,
}
impl Handle {
    /// The length of the track against that of the viewport.
    fn scale(&self) -> f32 {
        let viewport = self.scrolls.viewport_bounds().size.height;
        match self.track {
            Some(track) if viewport > px(0.) => track.size.height / viewport,
            _ => 1.,
        }
    }
}
impl ScrollbarHandle for Handle {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.track.unwrap_or_else(|| self.scrolls.viewport_bounds())
    }
    fn content_size(&self) -> Size<Pixels> {
        let content = self.scrolls.content_size();
        size(content.width, content.height * self.scale())
    }
    fn offset(&self) -> Point<Pixels> {
        let offset = self.scrolls.offset();
        point(offset.x, offset.y * self.scale())
    }
    fn set_offset(&self, offset: Point<Pixels>) {
        self.scrolls
            .set_offset(point(offset.x, offset.y / self.scale()));
    }
    fn start_drag(&self) {
        self.scrolls.start_drag();
    }
    fn end_drag(&self) {
        self.scrolls.end_drag();
    }
}

#[derive(IntoElement)]
pub struct Scrollbar {
    id: ElementId,
    handle: Handle,
    axis: Axis,
}
impl Scrollbar {
    pub fn vertical<H: ScrollbarHandle>(id: impl Into<ElementId>, handle: H) -> Self {
        Self {
            id: id.into(),
            handle: Handle {
                scrolls: Rc::new(handle),
                track: None,
            },
            axis: Axis::Vertical,
        }
    }
    pub fn horizontal<H: ScrollbarHandle>(id: impl Into<ElementId>, handle: H) -> Self {
        Self {
            axis: Axis::Horizontal,
            ..Self::vertical(id, handle)
        }
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = Hsla::from(rgb(NEUTRAL_GRAY));
        let axis = self.axis;
        let mut handle = self.handle;
        #[cfg(feature = "hot")]
        if axis.is_vertical() {
            crate::hot::scrolled(&self.id, &handle.scrolls, window);
        }
        let track = window
            .use_keyed_state((self.id.clone(), "track"), cx, |_, _| Anchor::default())
            .read(cx)
            .clone();
        if axis.is_vertical() {
            handle.track = track.bounds().filter(|track| track.size.height > px(0.));
        }
        let paging = window
            .use_keyed_state((self.id.clone(), "paging"), cx, |_, _| {
                Rc::new(Cell::new((0_u64, None::<Pixels>)))
            })
            .read(cx)
            .clone();
        let hovered = window
            .use_keyed_state((self.id.clone(), "hover"), cx, |_, _| {
                Rc::new(Cell::new(false))
            })
            .read(cx)
            .clone();
        let alpha = transition(
            (self.id.clone(), "alpha"),
            if hovered.get() { 0.6_f32 } else { 0.2 },
            tween(300, |t| t),
            window,
            cx,
        );
        let thumb = color.opacity(alpha);
        let behavior = if axis.is_vertical() {
            Behavior::vertical(&handle)
        } else {
            Behavior::horizontal(&handle)
        };
        let behavior =
            behavior
                .id(self.id)
                .mode(ScrollbarMode::Always)
                .styles(|s: ScrollbarStyles| {
                    s.track(|s| s.width(WIDTH))
                        .thumb(|s| {
                            s.width(WIDTH)
                                .min_length(MINIMUM)
                                .inset(px(0.))
                                .radius(px(8.))
                                .bg(thumb)
                        })
                        .thumb_hover(|s| s.bg(thumb))
                        .thumb_active(|s| s.bg(thumb))
                });
        let view = window.current_view();
        let page_layer = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hit, window, _| {
                let hover_handle = handle.clone();
                let hover_hit = hit.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase.capture() {
                        let over = bounds.contains(&event.position)
                            && hover_hit.is_hovered(window)
                            && hover_handle.content_size().along(axis)
                                > hover_handle.viewport_bounds().size.along(axis);
                        if hovered.replace(over) != over {
                            cx.notify(view);
                        }
                    }
                });
                let hold = paging.clone();
                let pager = handle.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if !phase.capture()
                        || event.button != MouseButton::Left
                        || !hit.is_hovered(window)
                    {
                        return;
                    }
                    let coordinate = |p: Point<Pixels>| if axis.is_vertical() { p.y } else { p.x };
                    let at = coordinate(event.position);
                    if !page(&pager, axis, at) {
                        return;
                    }
                    cx.stop_propagation();
                    let generation = hold.get().0.wrapping_add(1);
                    hold.set((generation, Some(at)));
                    cx.notify(view);
                    // Held weakly: a bar that goes away takes its paging with it.
                    let repeat = Rc::downgrade(&hold);
                    let pager = pager.clone();
                    let executor = cx.background_executor().clone();
                    window
                        .spawn(cx, async move |cx: &mut AsyncWindowContext| {
                            // Scrollbar.skiko.kt:1179,1185 (one page, then autorepeat).
                            executor.timer(Duration::from_millis(300)).await;
                            while let Some((active, Some(at))) =
                                repeat.upgrade().map(|hold| hold.get())
                                && active == generation
                            {
                                let Ok(keep_going) = cx.update(|_, cx| {
                                    let moved = page(&pager, axis, at);
                                    if moved {
                                        cx.notify(view);
                                    }
                                    moved
                                }) else {
                                    break;
                                };
                                if !keep_going {
                                    break;
                                }
                                executor.timer(Duration::from_millis(100)).await;
                            }
                        })
                        .detach();
                });
                let release = paging.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() && event.button == MouseButton::Left {
                        let (generation, active) = release.get();
                        if active.is_some() {
                            release.set((generation, None));
                            cx.notify(view);
                        }
                    }
                });
            },
        )
        .absolute()
        .when(axis.is_vertical(), |el| {
            el.top_0().bottom_0().right_0().w(WIDTH)
        })
        .when(axis.is_horizontal(), |el| {
            el.bottom_0().left_0().right_0().h(WIDTH)
        });
        // Scrollbar.jvm.kt RightEdgeScrollbar: a vertical bar stands 2dp off the edge.
        div()
            .absolute()
            .inset_0()
            .when(axis.is_vertical(), |el| {
                el.right(px(2.)).child(track.measure())
            })
            .child(page_layer)
            .child(behavior)
    }
}

fn page(handle: &Handle, axis: Axis, position: Pixels) -> bool {
    let bounds = handle.viewport_bounds();
    let visible = bounds.size.along(axis);
    let total = handle.content_size().along(axis);
    if total <= visible || visible <= px(0.) {
        return false;
    }
    let mut offset = handle.offset();
    let (current, origin) = if axis.is_vertical() {
        (&mut offset.y, bounds.top())
    } else {
        (&mut offset.x, bounds.left())
    };
    let extent = total - visible;
    let length = (visible / total * visible).max(MINIMUM).min(visible);
    let start = (-*current / extent).clamp(0., 1.) * (visible - length) + origin;
    let next = if position < start {
        *current + visible
    } else if position >= start + length {
        *current - visible
    } else {
        return false;
    };
    let next = next.clamp(-extent, px(0.));
    if *current == next {
        return false;
    }
    *current = next;
    handle.set_offset(offset);
    true
}

#[cfg(test)]
mod tests {
    use super::{Handle, page};
    use gpui_kit::{Axis, Bounds, Pixels, Point, Size, base::ScrollbarHandle, point, px, size};
    use std::{cell::Cell, rc::Rc};

    #[derive(Clone)]
    struct Page(Rc<Cell<Point<Pixels>>>);
    impl ScrollbarHandle for Page {
        fn viewport_bounds(&self) -> Bounds<Pixels> {
            Bounds::new(point(px(300.), px(0.)), size(px(1000.), px(800.)))
        }
        fn content_size(&self) -> Size<Pixels> {
            size(px(1000.), px(3200.))
        }
        fn offset(&self) -> Point<Pixels> {
            self.0.get()
        }
        fn set_offset(&self, offset: Point<Pixels>) {
            self.0.set(offset);
        }
    }

    #[test]
    fn a_track_shorter_than_the_page_still_covers_all_of_it() {
        let offset = Rc::new(Cell::new(point(px(0.), px(-1200.))));
        let track = Bounds::new(point(px(1296.), px(64.)), size(px(4.), px(600.)));
        let bar = Handle {
            scrolls: Rc::new(Page(offset.clone())),
            track: Some(track),
        };
        // A quarter of the page is in sight, and half of the way down is behind it.
        assert_eq!(bar.viewport_bounds(), track);
        assert_eq!(bar.content_size().height, px(2400.));
        assert_eq!(bar.offset().y, px(-900.));
        // A press under the thumb goes on by what is in sight, not by the length of the track.
        assert!(page(&bar, Axis::Vertical, px(660.)));
        assert_eq!(offset.get().y, px(-2000.));
        bar.set_offset(point(px(0.), px(-1800.)));
        assert_eq!(offset.get().y, px(-2400.));
    }
}

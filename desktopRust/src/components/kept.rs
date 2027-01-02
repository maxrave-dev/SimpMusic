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

use crate::artwork::Artwork;
use gpui_kit::{prelude::*, *};
use std::{cell::Cell, rc::Rc};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Where a list stood when it was drawn last.
#[derive(Default)]
pub struct Stood(Cell<ListOffset>);

impl Stood {
    /// Whether `list` has scrolled since this was asked last, which is once a frame.
    pub fn moved(&self, list: &ListState) -> bool {
        let top = list.logical_scroll_top();
        self.0.replace(top) != top
    }
}

/// How something is kept.
pub struct Keep<'a> {
    pub artwork: &'a Entity<Artwork>,
    /// How wide it is. As wide as the list without one.
    pub width: Option<f32>,
    /// Whether what holds it has scrolled since it was drawn last. While it has not, text that runs inside is drawn by
    /// itself, which cannot be done in something that moves.
    pub moving: bool,
}

/// Something in a list or a row that keeps what it drew: while that scrolls it is moved along rather than built again,
/// which is most of what a frame costs. `build` runs again when `made_from` is no longer what it was, when what it
/// built asks for it, or when the pointer comes or goes. Whatever else `build` depends on belongs in `made_from`.
pub fn kept<T: PartialEq + 'static>(
    id: impl Into<ElementId>,
    keep: Keep,
    made_from: T,
    window: &mut Window,
    cx: &mut App,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> AnyElement {
    let build: Build = Rc::new(build);
    let (first, artwork) = (build.clone(), keep.artwork.clone());
    let item = window.use_keyed_state(id, cx, |_, _| Kept {
        artwork,
        build: first,
        made_from: None,
        height: None,
    });
    let height = item.update(cx, |item, _| {
        if item.made_from.as_ref() != Some(&made_from) {
            item.made_from = Some(made_from);
            item.height = None;
        }
        item.build = build;
        item.height
    });
    let place = match keep.width {
        Some(width) => div().w(px(width)),
        None => div().w_full(),
    };
    let place = place.flex_none();
    match height {
        // What is kept is laid out without being asked how tall it is, so it is asked once before.
        None => place.child(item).into_any_element(),
        Some(height) => {
            let item = item.cached(place.h(height).style().clone());
            if keep.moving { item.movable() } else { item }.into_any_element()
        }
    }
}

struct Kept<T> {
    artwork: Entity<Artwork>,
    build: Build,
    made_from: Option<T>,
    height: Option<Pixels>,
}

impl<T: 'static> Render for Kept<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        let item = cx.weak_entity();
        div()
            .relative()
            .w_full()
            .child((self.build)(window, cx))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let height = bounds.size.height;
                        let grown = item.update(cx, |item, _| {
                            // It grew or shrank by itself, inside the height it had.
                            item.height.replace(height).is_some_and(|was| was != height)
                        });
                        if grown.unwrap_or(false) {
                            let item = item.clone();
                            window.defer(cx, move |_, cx| {
                                let _ = item.update(cx, |_, cx| cx.notify());
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
    }
}

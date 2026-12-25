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

//! Pictures made small and drawn over a whole page: what a cover is blurred or taken apart into.

use crate::theme::motion::fast_out_slow_in;
use gpui_kit::*;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// A picture with the song it was made from, which tells a new one from the same at a new size.
pub(super) type Page = (SharedString, Arc<RenderImage>);

/// What a page made from the cover shows while the song changes (BlurredPicture.kt, AppleMusicMeshBackdrop.kt).
#[derive(Default)]
struct Fading {
    shown: Option<Page>,
    incoming: Option<(Page, Instant)>,
}

impl Fading {
    /// Takes what there is to show now. The page before it stays until the new one is there.
    fn take(&mut self, page: Option<Page>, now: Instant, fade: Duration) {
        if let Some((page, _)) = self
            .incoming
            .take_if(|(_, since)| now.saturating_duration_since(*since) >= fade)
        {
            self.shown = Some(page);
        }
        let Some(page) = page else { return };
        match (&mut self.shown, &mut self.incoming) {
            (_, Some((incoming, _))) if incoming.0 == page.0 => incoming.1 = page.1,
            (Some(shown), None) if shown.0 == page.0 => shown.1 = page.1,
            (None, _) => self.shown = Some(page),
            _ => {
                // What was fading in has been on screen a while, so it is what the new one fades from.
                if let Some((incoming, _)) = self.incoming.take() {
                    self.shown = Some(incoming);
                }
                self.incoming = Some((page, now));
            }
        }
    }
}

/// `page` stretched over the whole of its place, a new song's fading in over the one before.
pub(super) fn stretched(
    id: &'static str,
    page: Option<Page>,
    fade: Duration,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let now = cx.background_executor().now();
    let still = cx.reduce_motion();
    let state = window.use_keyed_state(id, cx, |_, _| Fading::default());
    let (shown, incoming) = state.update(cx, |state, _| {
        state.take(page, now, if still { Duration::ZERO } else { fade });
        (
            state.shown.as_ref().map(|page| page.1.clone()),
            state
                .incoming
                .as_ref()
                .map(|(page, since)| (page.1.clone(), *since)),
        )
    });
    if incoming.is_some() {
        window.request_animation_frame();
    }
    let paint = |image: Arc<RenderImage>| {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
            },
        )
        .size_full()
    };
    let over = || div().absolute().inset_0();
    div()
        .absolute()
        .inset_0()
        .children(shown.map(|image| over().child(paint(image))))
        .children(incoming.map(|(image, since)| {
            let along = now.saturating_duration_since(since).as_secs_f32() / fade.as_secs_f32();
            over()
                .opacity(fast_out_slow_in(along.min(1.)).max(0.000_01))
                .child(paint(image))
        }))
}

#[cfg(test)]
mod tests {
    use super::{Fading, Page};
    use crate::artwork::render_image;
    use image::RgbaImage;
    use std::time::{Duration, Instant};

    const FADE: Duration = Duration::from_millis(900);

    fn page(song: &'static str) -> Page {
        (song.into(), render_image(RgbaImage::new(1, 1)))
    }
    fn songs(fading: &Fading) -> (Option<&str>, Option<&str>) {
        (
            fading.shown.as_ref().map(|page| page.0.as_ref()),
            fading.incoming.as_ref().map(|(page, _)| page.0.as_ref()),
        )
    }

    #[::core::prelude::v1::test]
    fn a_new_song_fades_in_over_what_is_on_screen_and_a_new_size_does_not() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut fading = Fading::default();
        fading.take(None, start, FADE);
        fading.take(Some(page("a")), start, FADE);
        assert_eq!(songs(&fading), (Some("a"), None), "nothing to fade from");
        let resized = page("a");
        fading.take(Some(resized.clone()), at(10), FADE);
        assert_eq!(songs(&fading), (Some("a"), None));
        assert_eq!(fading.shown.as_ref().unwrap().1.id, resized.1.id);
        fading.take(Some(page("b")), at(20), FADE);
        // The next one is not read yet.
        fading.take(None, at(300), FADE);
        assert_eq!(songs(&fading), (Some("a"), Some("b")));
        fading.take(Some(page("c")), at(400), FADE);
        assert_eq!(
            songs(&fading),
            (Some("b"), Some("c")),
            "from the one that was coming"
        );
        fading.take(Some(page("c")), at(1_300), FADE);
        assert_eq!(songs(&fading), (Some("c"), None));
    }
}

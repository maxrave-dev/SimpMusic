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

use super::{
    Click,
    button::{Clickable, swelling},
    progress::Progress,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        motion::{Motion, compose_tween, smoothstep, tween},
    },
};
use gpui_kit::{
    base::motion::{spring, transition},
    *,
};
use std::time::{Duration, Instant};

/// Adds the song to YouTube's Liked music: a plus that becomes a tick (YouTubeLikedGlyph.kt).
///
/// The request takes a round trip to YouTube, so the tap has an answer of its own: the glyph shrinks and dims under
/// a spinning ring. Once the request has changed something for the song it was made for, the new glyph pops in.
#[derive(IntoElement)]
pub struct YouTubeLike {
    id: ElementId,
    song: SharedString,
    liked: bool,
    pending: bool,
    look: Look,
    click: Option<Click>,
}

/// What the glyph stands on.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Bare,
    /// It grows under the finger, as every button of the Apple Music style does.
    Swelling,
    /// The Material 3 Expressive style's circle.
    Tonal,
    /// The SoundCloud style's.
    Glass,
}

#[derive(Default)]
struct Asked {
    /// The song and the state the request started from.
    from: Option<(SharedString, bool)>,
    popped: Option<Instant>,
}

impl YouTubeLike {
    pub fn new(
        id: impl Into<ElementId>,
        song: impl Into<SharedString>,
        liked: bool,
        pending: bool,
    ) -> Self {
        Self {
            id: id.into(),
            song: song.into(),
            liked,
            pending,
            look: Look::Bare,
            click: None,
        }
    }
    pub(super) fn swells(mut self) -> Self {
        self.look = Look::Swelling;
        self
    }
    pub(super) fn tonal(mut self) -> Self {
        self.look = Look::Tonal;
        self
    }
    pub(super) fn glass(mut self) -> Self {
        self.look = Look::Glass;
        self
    }
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }
}

impl RenderOnce for YouTubeLike {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SIZE: f32 = 24.;
        let colors = Theme::current(cx).scheme;
        let (across, ink) = match self.look {
            Look::Bare | Look::Swelling => (SIZE, white()),
            Look::Tonal => (48., colors.on_surface),
            Look::Glass => (40., colors.on_surface),
        };
        let now = cx.background_executor().now();
        let asked = window.use_keyed_state((self.id.clone(), "asked"), cx, |_, _| Asked::default());
        let popped = asked.update(cx, |asked, _| {
            if self.pending {
                asked
                    .from
                    .get_or_insert_with(|| (self.song.clone(), self.liked));
            } else if let Some((song, liked)) = asked.from.take()
                && song == self.song
                && liked != self.liked
            {
                asked.popped = Some(now);
            }
            asked.popped = asked
                .popped
                .filter(|&at| now.saturating_duration_since(at) < Duration::from_millis(900));
            asked.popped
        });
        let pop = popped.filter(|_| !cx.reduce_motion()).map_or(1., |at| {
            window.request_animation_frame();
            0.6 + 0.4 * Motion::Pop.sample(now.saturating_duration_since(at))
        });
        let mut fade = |slot: &'static str, target: f32| {
            let id = (self.id.clone(), slot);
            transition(id, target, compose_tween(150), window, cx)
        };
        let ring = fade("ring", if self.pending { 1. } else { 0. });
        let dim = fade("dim", if self.pending { 0.45 } else { 1. });
        let scale = spring(
            (self.id.clone(), "scale"),
            if self.pending { 0.72_f32 } else { 1. },
            Motion::Bouncy.spring(),
            window,
            cx,
        );
        let tick = transition(
            (self.id.clone(), "tick"),
            f32::from(self.liked),
            tween(300, smoothstep),
            window,
            cx,
        );
        let glyphs = [
            (Icon::AddCircleOutline, 1. - tick),
            (Icon::CheckCircle, tick),
        ];
        let glyph = div()
            .relative()
            .size(px(SIZE))
            .children((ring > 0.).then(|| {
                div().absolute().inset_0().opacity(ring).child(
                    Progress::circular((self.id.clone(), "waiting"), t!(loading))
                        .extent(SIZE)
                        .stroke(2.)
                        .color(ink),
                )
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .layer_scale((scale * pop).max(0.01))
                    .layer_opacity(dim)
                    .children(glyphs.into_iter().filter(|(_, alpha)| *alpha > 0.).map(
                        |(glyph, alpha)| {
                            div()
                                .absolute()
                                .inset_0()
                                .opacity(alpha)
                                .child(icon(glyph, SIZE, ink))
                        },
                    )),
            );
        let mut face = div()
            .relative()
            .size(px(across))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center();
        if self.look == Look::Tonal {
            face = face.bg(colors.surface_container_high);
        }
        let id = self.id.clone();
        let control = Clickable {
            id: self.id,
            label: t!(liked).into(),
            face: face.child(glyph),
            ink,
            radius: across / 2.,
            dense: true,
            disabled: false,
            glass: self.look == Look::Glass,
            checked: Some(self.liked),
            click: self.click,
        }
        .render(window, cx);
        if self.look == Look::Swelling {
            swelling(&id, 1.35, control, window, cx)
        } else {
            div().child(control)
        }
    }
}

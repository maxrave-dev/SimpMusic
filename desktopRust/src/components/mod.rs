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

pub mod agent;
pub mod agent_mark;
pub mod app_log;
pub mod apple;
pub mod artist;
pub mod badge;
pub mod button;
pub mod capsule;
pub mod category_card;
pub mod charts;
pub mod checkbox;
pub mod chip;
pub mod collection;
pub mod color_picker;
pub mod comment;
pub mod crash;
pub mod credits;
pub mod crop;
pub mod crossfade;
pub mod crossfade_label;
pub mod date_range;
pub mod description;
#[cfg(feature = "hot")]
pub mod dev_tools;
pub mod dialog;
pub mod divider;
pub mod downloads;
pub mod drawing;
pub mod dropdown;
pub mod effect_controls;
pub mod entry_card;
pub mod equalizer;
pub mod equalizer_presets;
pub mod expressive;
pub mod glow;
pub mod grid;
pub mod handover;
pub mod headphones;
pub mod heart;
pub mod hero_carousel;
pub mod home_header;
pub mod icon_button;
pub mod kept;
pub mod launch;
pub mod libraries;
pub mod library_cards;
pub mod listening_calendar;
pub mod local_playlist;
pub mod lyrics;
pub mod markdown;
pub mod media_card;
pub mod media_row;
pub mod menu;
pub mod menu_parts;
pub mod mini_window;
pub mod mosaic;
pub mod notice;
pub mod now_playing;
pub mod output;
mod overlay;
pub use overlay::Anchor;
pub(crate) use overlay::open_layers;
pub mod option_list;
pub mod page_bar;
pub mod pager;
pub mod pages;
pub mod pet;
pub mod playback;
pub mod played_line;
pub mod podcast;
pub mod popup;
pub mod progress;
pub mod queue;
pub mod quick_pick;
pub mod radio;
pub mod radio_builder;
pub mod ranked_row;
pub mod refresh;
pub mod release;
pub mod reorder;
pub mod reveal;
pub mod rich_text;
pub mod room;
pub mod scrollbar;
pub mod search_row;
pub mod section_header;
pub mod setting;
pub mod share;
pub mod sheet;
mod sheet_drag;
pub mod sheet_lists;
pub mod sidebar;
pub mod sign_in;
pub mod sleep_options;
pub mod slider;
pub mod song_cards;
pub mod song_info;
pub mod soundcloud;
pub mod speed_dial;
pub mod states;
pub mod stats;
mod stretched;
pub mod strip;
pub mod surface;
mod swipe;
pub mod switch;
pub mod sync;
pub mod taste;
pub mod text;
pub mod text_field;
pub mod tip;
pub mod toast;
pub mod top_bar;
pub mod video;
pub mod window_bar;
pub mod wrapped;
mod youtube_like;

use gpui_kit::*;
use std::rc::Rc;

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Change = Box<dyn Fn(bool, &mut Window, &mut App)>;
/// What a control that may be drawn more than once does.
pub type Act = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;
/// The same for one that has something to say: which button it was, or how far it went.
type On<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
pub(crate) type Follow = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Set while one click is handed out, once a control has taken it.
#[derive(Default)]
struct Taken(bool);
impl Global for Taken {}

/// Keeps the click for the control that has it. Stopping the event would leave the press waiting in the controls
/// around it, and the engine would fire them at the next click anywhere.
pub(crate) fn take_click(cx: &mut App) {
    cx.set_global(Taken(true));
    cx.defer(|cx| cx.set_global(Taken(false)));
}

/// A control over a picture that takes presses itself: one of the control is not one of the picture. The wheel still
/// turns the page.
fn over_picture(control: impl IntoElement) -> Div {
    div().block_mouse_except_scroll().child(control)
}

fn click_taken(cx: &App) -> bool {
    cx.try_global::<Taken>().is_some_and(|taken| taken.0)
}

/// One click is one control's: neither the one around it nor one under it gets it too.
fn guard(click: Click) -> Click {
    Box::new(move |event, window, cx| {
        if !click_taken(cx) {
            take_click(cx);
            click(event, window, cx);
        }
    })
}

/// Follows a drag that began here wherever the pointer goes. `moved` gets None when the button came up unheard,
/// outside the window; `up` runs before anything under the pointer is clicked.
fn follow_drag(
    moved: impl Fn(Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    up: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase.capture() {
                    let held = event.pressed_button == Some(MouseButton::Left);
                    moved(held.then_some(event.position), window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase.capture() && event.button == MouseButton::Left {
                    up(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// Padding by where reading starts and ends (PaddingValues' start and end).
pub fn pad_inline<E: Styled>(el: E, start: f32, end: f32, rtl: bool) -> E {
    let (left, right) = if rtl { (end, start) } else { (start, end) };
    el.pl(px(left)).pr(px(right))
}

const TOUCH: f32 = 48.; // InteractiveComponentSize.kt:93

fn state_shape(radius: f32) -> Div {
    div().absolute().inset_0().rounded(px(radius))
}

fn circle(x: f32, y: f32, diameter: f32) -> Div {
    div()
        .absolute()
        .left(px(x - diameter / 2.))
        .top(px(y - diameter / 2.))
        .size(px(diameter))
        .rounded_full()
}

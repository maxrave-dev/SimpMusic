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

use super::{Gallery, Page};
use gpui_kit::{prelude::*, *};
use simpmusic_desktop::{
    components::{
        badge::Badge,
        button::{Button, ButtonKind},
        checkbox::Checkbox,
        chip::{Chip, ExpandableChip},
        divider::Divider,
        icon_button::{IconButton, IconButtonKind},
        progress::Progress,
        radio::Radio,
        scrollbar::Scrollbar,
        slider::Slider,
        surface::{Card, Surface},
        switch::Switch,
        text::Text,
    },
    icons::Icon,
    theme::{Theme, typography::Role},
};
use std::time::Duration;

pub(super) struct Controls {
    pub selected: bool,
    pub expanded: bool,
    pub picked: Option<usize>,
    pub switch: bool,
    pub check: bool,
    pub radio: bool,
    pub slider: f32,
    pub vertical: ScrollHandle,
    pub horizontal: ScrollHandle,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            selected: false,
            expanded: false,
            picked: None,
            switch: false,
            check: false,
            radio: false,
            slider: 0.5,
            vertical: ScrollHandle::new(),
            horizontal: ScrollHandle::new(),
        }
    }
}

fn label(text: impl Into<SharedString>) -> Text {
    Text::new(text).role(Role::LabelLarge)
}

pub(super) fn page(gallery: &Gallery, theme: &Theme, cx: &Context<Gallery>) -> Div {
    let state = &gallery.components;
    let row = || div().flex().items_center().gap(px(24.));
    let column = div().flex().flex_col().items_start().gap(px(24.));
    let demo_click = {
        let view = cx.entity();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.components.selected = !this.components.selected;
                cx.notify();
            });
        }
    };
    let picture = || {
        div()
            .relative()
            .w(px(450.))
            .h(px(100.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                img(gallery.artwork.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
    };
    match gallery.page {
        Page::Buttons => {
            let mut root = column
                .child(
                    row().children(
                        [
                            ButtonKind::Filled,
                            ButtonKind::Tonal,
                            ButtonKind::Outlined,
                            ButtonKind::Text,
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, kind)| {
                            Button::new(format!("button-{i}"), "Save")
                                .kind(kind)
                                .on_click(demo_click.clone())
                        }),
                    ),
                )
                .child(
                    row().children(
                        [
                            ButtonKind::Filled,
                            ButtonKind::Tonal,
                            ButtonKind::Outlined,
                            ButtonKind::Text,
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, kind)| {
                            Button::new(format!("button-off-{i}"), "Save")
                                .kind(kind)
                                .disabled(true)
                        }),
                    ),
                );
            root = root
                .child(
                    row()
                        .child(
                            Button::new("leading", "Save")
                                .leading_icon(Icon::Favorite)
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            IconButton::new("search", Icon::Search, "Search")
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            IconButton::new("tonal-icon", Icon::Search, "Search")
                                .kind(IconButtonKind::Tonal)
                                .selected(state.selected)
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            IconButton::new("small-icon", Icon::Favorite, "Favorite")
                                .size(36.)
                                .fill()
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            IconButton::new("disabled-icon", Icon::Search, "Search").disabled(true),
                        ),
                )
                .child(
                    picture().child(
                        IconButton::new("glass-icon", Icon::Search, "Search")
                            .glass()
                            .on_click(demo_click.clone()),
                    ),
                );
            root
        }
        Page::Chips => {
            let demo = cx.entity();
            let picking = demo.clone();
            let mood = |id| ExpandableChip::new(id, "Mood", ["Relax", "Sleep", "Energize"]);
            column
                .child(
                    row()
                        .child(Chip::new("songs", "Songs").on_click(demo_click.clone()))
                        .child(
                            Chip::new("playlists", "Playlists")
                                .selected(!state.selected)
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            Chip::new("artists", "Artists")
                                .compact()
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            Chip::new("albums", "Albums")
                                .compact()
                                .selected(true)
                                .on_click(demo_click.clone()),
                        )
                        .child(
                            Chip::new("loading", "Loading")
                                .selected(true)
                                .animated(true)
                                .on_click(demo_click.clone()),
                        ),
                )
                .child(
                    row()
                        .child(
                            mood("mood")
                                .expanded(state.expanded)
                                .selected(state.picked)
                                .on_expanded_change(move |expanded, _, cx| {
                                    demo.update(cx, |this, cx| {
                                        this.components.expanded = expanded;
                                        cx.notify();
                                    })
                                })
                                .on_select(move |picked, _, cx| {
                                    picking.update(cx, |this, cx| {
                                        this.components.picked = Some(picked);
                                        this.components.expanded = false;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(mood("mood-open").expanded(true).on_select({
                            let view = cx.entity();
                            move |picked, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.components.picked = Some(picked);
                                    this.components.expanded = false;
                                    cx.notify();
                                })
                            }
                        }))
                        .child(mood("mood-folded").selected(Some(1)).on_expanded_change({
                            let view = cx.entity();
                            move |expanded, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.components.expanded = expanded;
                                    cx.notify();
                                })
                            }
                        })),
                )
                .child(
                    picture().child(
                        Chip::new("glass-chip", "Songs")
                            .over_content()
                            .on_click(demo_click),
                    ),
                )
        }
        Page::Controls => {
            let switch = cx.entity();
            let check = cx.entity();
            let radio = cx.entity();
            let slider = cx.entity();
            let volume = slider.clone();
            let c = &theme.scheme;
            column
                .child(
                    row()
                        .child(
                            Switch::new("switch-off", "Switch")
                                .checked(state.switch)
                                .on_change(move |value, _, cx| {
                                    switch.update(cx, |this, cx| {
                                        this.components.switch = value;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(Switch::new("switch-on", "On").checked(true))
                        .child(Switch::new("switch-disabled", "Disabled").disabled(true))
                        .child(
                            Switch::new("switch-on-disabled", "On, disabled")
                                .checked(true)
                                .disabled(true),
                        ),
                )
                .child(
                    row()
                        .child(
                            Checkbox::new("checkbox-off", "Checkbox")
                                .checked(state.check)
                                .on_change(move |value, _, cx| {
                                    check.update(cx, |this, cx| {
                                        this.components.check = value;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(Checkbox::new("checkbox-on", "Checked").checked(true))
                        .child(
                            Checkbox::new("checkbox-disabled", "Disabled")
                                .checked(true)
                                .disabled(true),
                        )
                        .child(
                            Radio::new("radio-off", "Radio")
                                .checked(state.radio)
                                .on_change(move |value, _, cx| {
                                    radio.update(cx, |this, cx| {
                                        this.components.radio = value;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(Radio::new("radio-on", "Selected").checked(true))
                        .child(
                            Radio::new("radio-disabled", "Disabled")
                                .checked(true)
                                .disabled(true),
                        ),
                )
                .child(
                    row()
                        .child(
                            Slider::new("slider", "Playback position", state.slider).on_change(
                                move |value, _, cx| {
                                    slider.update(cx, |this, cx| {
                                        this.components.slider = value;
                                        cx.notify();
                                    })
                                },
                            ),
                        )
                        .child(
                            Slider::new("slider-disabled", "Disabled slider", 0.5).disabled(true),
                        )
                        .child(
                            Slider::new("volume", "Volume", state.slider)
                                .length(96.)
                                .vertical()
                                .dense()
                                .track(4., c.on_surface, c.on_surface.opacity(0.3), 2.)
                                .thumb(None)
                                .on_change(move |value, _, cx| {
                                    volume.update(cx, |this, cx| {
                                        this.components.slider = value;
                                        cx.notify();
                                    })
                                }),
                        ),
                )
                .child(
                    row()
                        .child(
                            div()
                                .relative()
                                .w(px(210.))
                                .h(px(100.))
                                .bg(c.surface_container)
                                .child(
                                    div()
                                        .id("v-content")
                                        .size_full()
                                        .overflow_y_scroll()
                                        .track_scroll(&state.vertical)
                                        .children((1..=16).map(|i| {
                                            div()
                                                .h(px(24.))
                                                .px(px(12.))
                                                .child(label(format!("Song {i}")))
                                        })),
                                )
                                .child(Scrollbar::vertical(
                                    "vertical-scroll",
                                    state.vertical.clone(),
                                )),
                        )
                        .child(
                            div()
                                .relative()
                                .w(px(280.))
                                .h(px(100.))
                                .bg(c.surface_container)
                                .child(
                                    div()
                                        .id("h-content")
                                        .size_full()
                                        .overflow_x_scroll()
                                        .track_scroll(&state.horizontal)
                                        .flex()
                                        .children((1..=8).map(|i| {
                                            div()
                                                .w(px(105.))
                                                .flex_shrink_0()
                                                .px(px(12.))
                                                .child(label(format!("Album {i}")))
                                        })),
                                )
                                .child(Scrollbar::horizontal(
                                    "horizontal-scroll",
                                    state.horizontal.clone(),
                                )),
                        ),
                )
        }
        Page::Progress => column
            .child(
                row()
                    .child(
                        Progress::linear("linear", "Progress")
                            .extent(240.)
                            .progress(0.4),
                    )
                    .child(Progress::circular("circular", "Progress").progress(0.4)),
            )
            .child(
                row()
                    .child(Progress::linear("linear-indeterminate", "Loading").extent(240.))
                    .child(Progress::circular("circular-indeterminate", "Loading")),
            )
            .child(
                row().child(
                    Progress::linear("linear-idle", "Idle")
                        .extent(240.)
                        .progress(0.),
                ),
            ),
        Page::Surfaces => column
            .child(
                row()
                    .child(Card::new().size(180., 80.).child(label("Filled")))
                    .child(
                        Card::new()
                            .size(180., 80.)
                            .elevated()
                            .child(label("Elevated")),
                    )
                    .child(
                        Card::new()
                            .size(180., 80.)
                            .elevated()
                            .child(label("Clickable"))
                            .on_click("click-card", "Clickable card", demo_click),
                    )
                    .child(
                        Surface::new()
                            .size(180., 80.)
                            .radius(12.)
                            .border(1., theme.scheme.outline_variant)
                            .child(label("Outlined")),
                    ),
            )
            .child(
                row()
                    .child(Badge::Explicit)
                    .child(Badge::Live)
                    .child(Badge::Ai),
            )
            .child(Divider::horizontal().length(380.))
            .child(Divider::horizontal().length(380.).thickness(0.5))
            .child(Divider::vertical().length(44.)),
        Page::Marquee => {
            let title = "Nghe Như Tình Yêu — a title long enough to scroll";
            let sample = |id: &'static str, text, width, iterations| {
                div().w(px(width)).bg(theme.scheme.surface_container).child(
                    Text::new(text).role(Role::TitleLarge).marquee(
                        id,
                        iterations,
                        Duration::from_millis(1200),
                    ),
                )
            };
            let mut off = theme.clone();
            off.appearance.title_marquee = false;
            column
                .child(label("Fits: no motion"))
                .child(sample("fits", "SimpMusic", 220., 3))
                .child(label("Three iterations"))
                .child(sample("three", title, 220., 3))
                .child(label("Infinite"))
                .child(sample("infinite", title, 280., u32::MAX))
                .child(label("Setting off"))
                .child(simpmusic_desktop::theme::scoped(
                    off,
                    sample("off", title, 200., 3),
                ))
        }
        _ => unreachable!("not a component page"),
    }
}

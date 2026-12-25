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

use super::context;
use anyhow::{Result, ensure};
use gpui_kit::{
    base::TestSupportExt as _,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::{
    artwork::Picture,
    components::{
        description::{DescriptionView, ExpandableText},
        heart::HeartCheckBox,
        hero_carousel::{HeroCarousel, HeroItem, HeroScroll},
        media_card::{CardKind, MediaCard},
        media_row::{MediaRow, RowKind, Selection},
        quick_pick::QuickPick,
        section_header::{SectionHeader, SectionHeaderButton},
        setting::{SettingGroup, SettingItem},
        states::{LoadingIndicator, OfflineErrorState},
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};

#[derive(Default)]
struct Actions {
    opens: Cell<usize>,
    plays: Cell<usize>,
    last_hero: Cell<Option<usize>>,
    row_selected: Cell<bool>,
}

struct Fixtures {
    actions: Rc<Actions>,
    scroll: HeroScroll,
    selected: bool,
    measurement: Rc<Cell<[f32; 2]>>,
}

impl Render for Fixtures {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.actions.clone();
        let play = self.actions.clone();
        let action = self.actions.clone();
        let items = (0..8)
            .map(move |i| {
                let action = action.clone();
                HeroItem::new(
                    format!("Track {i}"),
                    "Artist",
                    Picture::None,
                    move |_, _, _| action.last_hero.set(Some(i)),
                )
            })
            .collect();
        let rows = div().w(px(200.)).child(
            MediaRow::new(
                "test-row",
                RowKind::Song,
                "Long title fits on a single line",
            )
            .subtitle("Long long artist")
            .selection(
                if self.selected {
                    Selection::Selected
                } else {
                    Selection::Selecting
                },
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected = !this.selected;
                    this.actions.row_selected.set(this.selected);
                    cx.notify();
                }),
            ),
        );
        let measurement = self.measurement.clone();
        let group = div()
            .relative()
            .w(px(200.))
            .child(
                SettingGroup::new("Playback")
                    .query("nothing")
                    .row(SettingItem::new("test-setting", "Title", "Subtitle")),
            )
            .child(
                canvas(
                    move |b, _, _| {
                        let mut heights = measurement.get();
                        heights[0] = f32::from(b.size.height);
                        measurement.set(heights);
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        let measurement = self.measurement.clone();
        div()
            .tab_group()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(
                MediaCard::new("test-card", CardKind::Song, "Track")
                    .on_open(move |_, _, _| open.opens.set(open.opens.get() + 1))
                    .on_play(move |_, _, _| play.plays.set(play.plays.get() + 1)),
            )
            .child(HeroCarousel::new(
                "test-hero",
                520.,
                items,
                self.scroll.clone(),
            ))
            .child(
                div().relative().child(rows).child(
                    canvas(
                        move |b, _, _| {
                            let mut heights = measurement.get();
                            heights[1] = f32::from(b.size.height);
                            measurement.set(heights);
                        },
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                ),
            )
            .child(group)
    }
}

pub fn run() -> Result<()> {
    let mut app = context();
    let actions = Rc::<Actions>::default();
    let state = actions.clone();
    let measures = Rc::new(Cell::new([0., 0.]));
    let measure = measures.clone();
    let scroll = HeroScroll::default();
    let carousel = scroll.clone();
    let handle = app
        .open_window(size(px(640.), px(760.)), move |_, cx| {
            cx.new(|_| Fixtures {
                actions: state,
                scroll: carousel,
                selected: false,
                measurement: measure,
            })
        })?
        .into();
    app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
    ensure!(
        measures.get()[0] == 0.,
        "A filtered-out setting group reserves height"
    );
    let row_height = measures.get()[1];
    ensure!(row_height == 60., "Song row height is {row_height}");
    let click = |w: &mut Window, cx: &mut App, pos| {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: pos,
                ..Default::default()
            }),
            cx,
        );
        for event in [
            PlatformInput::MouseDown(MouseDownEvent {
                position: pos,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                position: pos,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
        ] {
            w.dispatch_event(event, cx);
        }
        w.render_frame(cx);
    };
    let button = point(px(140.), px(136.));
    app.update_window(handle, |_, w, cx| click(w, cx, button))?;
    ensure!(
        actions.opens.get() == 1 && actions.plays.get() == 0,
        "The hidden play action intercepted the card ({}, {})",
        actions.opens.get(),
        actions.plays.get()
    );
    app.update_window(handle, |_, w, cx| {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: button,
                ..Default::default()
            }),
            cx,
        );
        w.render_frame(cx);
    })?;
    // Half way in, its shadow goes on past the square the round button takes.
    app.advance_clock(Duration::from_millis(50));
    app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
    let image = app.capture_screenshot(handle)?;
    let light = |x: u32, y: u32| {
        let pixel = image.get_pixel(2 * x, 2 * y).0;
        pixel[..3].iter().map(|&c| u32::from(c)).sum::<u32>()
    };
    let (beside, far) = (light(164, 148), light(30, 148));
    ensure!(
        beside + 2 < far,
        "The shadow of the play button ends at its edge while it fades in: {beside} beside it, {far} far from it"
    );
    app.advance_clock(Duration::from_millis(200));
    app.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        click(w, cx, button);
    })?;
    ensure!(
        actions.opens.get() == 1 && actions.plays.get() == 1,
        "The revealed play action passed its click to the card ({}, {})",
        actions.opens.get(),
        actions.plays.get()
    );
    app.update_window(handle, |_, w, cx| click(w, cx, point(px(443.), px(300.))))?;
    ensure!(
        actions.last_hero.get().is_none(),
        "A small hero started playback"
    );
    app.advance_clock(Duration::from_millis(350));
    app.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        click(w, cx, point(px(240.), px(320.)));
    })?;
    ensure!(
        actions.last_hero.get() == Some(1),
        "The small item did not become the hero: {:?}",
        actions.last_hero.get()
    );
    actions.last_hero.set(None);
    app.update_window(handle, |_, w, cx| {
        let at = |x: f32| point(px(x), px(320.));
        w.pointer_down(at(240.), MouseButton::Left, cx);
        w.pointer_move(at(215.), Some(MouseButton::Left), cx);
        w.pointer_up(at(215.), MouseButton::Left, cx);
    })?;
    ensure!(
        actions.last_hero.get().is_none(),
        "dragging the hero played what it was dragged by"
    );
    app.advance_clock(Duration::from_millis(700));
    app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
    app.update_window(handle, |_, w, cx| click(w, cx, point(px(40.), px(608.))))?;
    ensure!(
        actions.row_selected.get(),
        "The selecting row did not toggle"
    );
    ensure!(
        measures.get()[1] == row_height,
        "Selecting a song changed its line's vertical layout"
    );
    app.update_window(handle, |_, w, _| w.remove_window())?;
    actions_of_pieces(&mut app)?;

    let narrow = app
        .open_window(size(px(300.), px(710.)), move |_, cx| cx.new(|_| Narrow))?
        .into();
    app.update_window(narrow, |_, w, cx| w.render_frame(cx))?;
    app.capture_screenshot(narrow)?;
    app.update_window(narrow, |_, w, _| w.remove_window())?;
    println!(
        "Checked hidden and isolated card play, small hero navigation, row selection height, filtered settings and narrow layout"
    );
    Ok(())
}

#[derive(Clone, Default)]
struct Pieces {
    played: Rc<Cell<usize>>,
    picked: Rc<Cell<usize>>,
    queued: Rc<Cell<usize>>,
    opened: Rc<Cell<usize>>,
    menus: Rc<Cell<usize>>,
    links: Rc<Cell<usize>>,
    started: Rc<Cell<usize>>,
    title: Rc<Cell<usize>>,
    playing: Rc<Cell<bool>>,
}

impl Render for Pieces {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let count = |cell: &Rc<Cell<usize>>| {
            let cell = cell.clone();
            move || cell.set(cell.get() + 1)
        };
        let (menu, link) = (count(&self.menus), count(&self.links));
        let (play, pick, open) = (
            count(&self.played),
            count(&self.picked),
            count(&self.opened),
        );
        let row = |id: &'static str, playing: bool| {
            let (queue, start) = (count(&self.queued), count(&self.started));
            MediaRow::new(id, RowKind::Song, "Song")
                .playing(playing)
                .on_open(move |_, _, _| start())
                .on_swipe(false, move |_, _| queue())
        };
        div()
            .size_full()
            .child(
                MediaCard::new(
                    ("card", self.title.get()),
                    CardKind::Collection,
                    format!("Playlist {}", self.title.get()),
                )
                .on_menu(move |_, _, _| menu())
                .on_open(move |_, _, _| open())
                .on_play(move |_, _, _| play()),
            )
            .child(
                SettingGroup::new("Quality").row(
                    SettingItem::new("choice", "High", "")
                        .radio(false)
                        .on_click(move |_, _, _| pick()),
                ),
            )
            .child(row("resting-row", self.playing.get()))
            .child(row("playing-row", true))
            .child(
                div().relative().id("words").test_support().child(
                    DescriptionView::new(
                        "description",
                        "Read https://example.org/Queen_(band) now",
                        150.,
                    )
                    .on_url(move |_, _, _| link()),
                ),
            )
    }
}

/// The keyboard reaches a card's play button, a radio picks its row, and only a whole swipe of a row at rest queues it.
fn actions_of_pieces(app: &mut HeadlessAppContext) -> Result<()> {
    let pieces = Pieces::default();
    let view = pieces.clone();
    let handle = app
        .open_window(size(px(640.), px(560.)), move |w, cx| {
            let view = cx.new(|_| view);
            cx.new(|cx| gpui_kit::base::Root::new(view, w, cx))
        })?
        .into();
    let pass = |app: &mut HeadlessAppContext| -> Result<()> {
        for ms in [0, 400] {
            app.advance_clock(Duration::from_millis(ms));
            app.update_window(handle, |_, w, cx| {
                w.refresh();
                w.render_frame(cx);
            })?;
        }
        Ok(())
    };
    let key = |app: &mut HeadlessAppContext, key: &str| {
        app.update_window(handle, |_, w, cx| w.press(key, cx))
    };
    pass(app)?;
    for _ in 0..2 {
        key(app, "tab")?;
        pass(app)?;
    }
    key(app, "enter")?;
    ensure!(
        pieces.played.get() == 1,
        "the keyboard could not press a card's play button"
    );

    // A press on the play button is over with it: the next click elsewhere opens nothing.
    let press = |app: &mut HeadlessAppContext, at| -> Result<()> {
        app.update_window(handle, |_, w, cx| w.pointer_move(at, None, cx))?;
        pass(app)?;
        app.update_window(handle, |_, w, cx| w.pointer_down(at, MouseButton::Left, cx))?;
        app.update_window(handle, |_, w, cx| w.pointer_up(at, MouseButton::Left, cx))?;
        pass(app)
    };
    press(app, point(px(140.), px(140.)))?;
    press(app, point(px(500.), px(40.)))?;
    ensure!(
        pieces.played.get() == 2 && pieces.opened.get() == 0,
        "played {} times, opened {}",
        pieces.played.get(),
        pieces.opened.get()
    );

    app.update_window(handle, |_, w, cx| {
        let row = w.try_find("choice").expect("setting").bounds();
        let at = point(row.right() - px(40.), row.center().y);
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
        w.pointer_up(at, MouseButton::Left, cx);
    })?;
    ensure!(
        pieces.picked.get() == 1,
        "a radio picked its row {} times",
        pieces.picked.get()
    );
    pass(app)?;
    key(app, "space")?;
    ensure!(
        pieces.picked.get() == 2,
        "a focused radio did not answer the keyboard"
    );

    // Held on one item, let go on the one that took its place.
    let card = app.update_window(handle, |_, w, _| {
        w.try_find(("card", 0_usize)).expect("card").bounds()
    })?;
    let title = card.bottom_left() + point(px(20.), px(-40.));
    for replaced in [true, false] {
        app.update_window(handle, |_, w, cx| {
            w.pointer_move(title, None, cx);
            w.pointer_down(title, MouseButton::Left, cx);
        })?;
        // Another item the first time round, the same one the second.
        pieces.title.set(1);
        app.update_window(handle, |_, w, cx| {
            w.refresh();
            w.render_frame(cx);
        })?;
        app.advance_clock(Duration::from_millis(600));
        app.run_until_parked();
        ensure!(
            pieces.menus.get() == usize::from(!replaced),
            "a long press opened {} menus (replaced: {replaced})",
            pieces.menus.get()
        );
        let opened = pieces.opened.get();
        app.update_window(handle, |_, w, cx| {
            w.pointer_up(title, MouseButton::Left, cx)
        })?;
        ensure!(
            pieces.opened.get() == opened,
            "a press opened an item it did not begin on, or after its menu (replaced: {replaced})"
        );
        pass(app)?;
    }

    // The end of an address that wrapped is as good a link as its start.
    let words = app.update_window(handle, |_, w, _| {
        w.try_find("words").expect("words").bounds()
    })?;
    let line = f32::from(words.size.height) / 4.;
    press(app, words.origin + point(px(6.), px(line * 1.4)))?;
    press(app, words.origin + point(px(6.), px(line * 2.4)))?;
    ensure!(
        pieces.links.get() == 2,
        "a wrapped link answered {} of 2 clicks",
        pieces.links.get()
    );

    let scale = app.update_window(handle, |_, w, _| w.scale_factor())?;
    for (id, share, queued) in [
        ("resting-row", 0.9, 0),
        ("resting-row", 1.1, 1),
        ("playing-row", 1.1, 1),
    ] {
        app.update_window(handle, |_, w, cx| {
            let start = w.try_find(id).expect("row").bounds().origin + point(px(100.), px(20.));
            let end = start + point(px(360. / scale * share), px(2.));
            w.pointer_move(start, None, cx);
            w.pointer_down(start, MouseButton::Left, cx);
            w.pointer_move(end, Some(MouseButton::Left), cx);
            w.pointer_up(end, MouseButton::Left, cx);
        })?;
        pass(app)?;
        ensure!(
            pieces.queued.get() == queued,
            "{id} swiped {share} of the way: queued {} times",
            pieces.queued.get()
        );
    }
    let start = app.update_window(handle, |_, w, _| {
        w.try_find("resting-row").expect("row").bounds().origin
    })? + point(px(100.), px(20.));
    let whole = start + point(px(360. / scale * 1.1), px(0.));
    let queued = pieces.queued.get();
    app.update_window(handle, |_, w, cx| {
        w.pointer_move(start, None, cx);
        w.pointer_down(start, MouseButton::Left, cx);
        w.pointer_move(whole, Some(MouseButton::Left), cx);
        for back in [whole.x, start.x + px(50.)] {
            let below = point(back, start.y + px(150.));
            w.pointer_move(below, Some(MouseButton::Left), cx);
        }
        let below = point(start.x + px(50.), start.y + px(150.));
        w.pointer_up(below, MouseButton::Left, cx);
    })?;
    pass(app)?;
    ensure!(
        pieces.queued.get() == queued,
        "a swipe taken back below its row still queued it"
    );
    let end = start + point(px(60.), px(0.));
    let before = pieces.started.get();
    app.update_window(handle, |_, w, cx| {
        w.pointer_move(start, None, cx);
        w.pointer_down(start, MouseButton::Left, cx);
        w.pointer_move(end, Some(MouseButton::Left), cx);
        w.pointer_up(end, MouseButton::Left, cx);
    })?;
    pass(app)?;
    ensure!(
        pieces.started.get() == before,
        "a short swipe played the row"
    );
    // A press does not bring the keyboard along, or the next Space would play the row again.
    key(app, "enter")?;
    ensure!(
        pieces.started.get() == before,
        "a press left the keyboard on the row"
    );
    for _ in 0..12 {
        key(app, "tab")?;
        pass(app)?;
        key(app, "enter")?;
        if pieces.started.get() != before {
            break;
        }
    }
    ensure!(
        pieces.started.get() == before + 1,
        "after a swipe the row ignored the keyboard"
    );
    // It starts playing in the middle of a swipe.
    app.update_window(handle, |_, w, cx| {
        w.pointer_down(start, MouseButton::Left, cx);
        w.pointer_move(end, Some(MouseButton::Left), cx);
    })?;
    pieces.playing.set(true);
    pass(app)?;
    pass(app)?;
    let left = app.update_window(handle, |_, w, _| {
        w.try_find("resting-row").expect("row").bounds().left()
    })?;
    ensure!(
        left == px(0.),
        "a row that began to play stayed at {left:?}"
    );
    app.update_window(handle, |_, w, _| w.remove_window())
}

struct Narrow;
impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let title = "Nắng ấm xa dần / 夏の夜の星 / A long recording title";
        div().w(px(260.)).children([
            SectionHeader::new("narrow-header", title)
                .button(SectionHeaderButton::new(
                    "narrow-more",
                    simpmusic_desktop::t!(more),
                    |_, _, _| {},
                ))
                .into_any_element(),
            QuickPick::new("narrow-pick", 190., title, title, |_, _, _| {})
                .explicit(true)
                .live(true)
                .into_any_element(),
            MediaRow::new("narrow-row", RowKind::Song, title)
                .subtitle(title)
                .explicit(true)
                .downloaded(true)
                .live(true)
                .draggable(true)
                .into_any_element(),
            SettingGroup::new(title)
                .row(SettingItem::new("narrow-settings", title, title).switch(true, |_, _, _| {}))
                .into_any_element(),
            DescriptionView::new(
                "narrow-desc",
                "At 0:30, see https://example.org/long/path/for/wrapping",
                130.,
            )
            .on_url(|_, _, _| {})
            .into_any_element(),
            ExpandableText::new("narrow-expand", title, 130.).into_any_element(),
            LoadingIndicator::new("narrow-loading").into_any_element(),
            HeartCheckBox::new("narrow-heart", false).into_any_element(),
            div()
                .w(px(220.))
                .h(px(260.))
                .child(OfflineErrorState::new(
                    "narrow-offline",
                    true,
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .into_any_element(),
        ])
    }
}

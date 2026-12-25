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

//! When the music is to stop: SleepTimerBottomSheet.

use super::{Me, Menu, ask, end, facts, post, show};
use crate::{
    api::{self, menu::SleepChoice},
    components::{
        menu_parts::SheetGrip,
        sheet::Sheet,
        sleep_options::{
            CUSTOM, END_OF_SONG, MinutesField, OptionButton, SLEEP_MINUTES, SetButton, SongSteps,
            option_row,
        },
        text::Text,
    },
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
    ui::session,
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

const SONGS: std::ops::RangeInclusive<u32> = 2..=99; // ModalBottomSheet.kt:387–388

#[derive(Clone, Copy, Debug, PartialEq)]
enum Preset {
    Minutes(u32),
    EndOfSong,
    QueueEnd,
    Songs,
    Custom,
}

/// What is picked on the sheet, and what that makes the timer.
#[derive(Clone, Debug, PartialEq)]
struct Picks {
    preset: Option<Preset>,
    songs: u32,
    minutes: String,
}

impl Default for Picks {
    fn default() -> Self {
        Self {
            preset: None,
            songs: 3,
            minutes: String::new(),
        }
    }
}

impl Picks {
    fn pick(&mut self, preset: Preset) {
        self.preset = Some(preset);
        if preset != Preset::Custom {
            self.minutes.clear();
        }
    }

    /// Four digits at most, and nothing but digits.
    fn type_minutes(&mut self, typed: &str) {
        if typed.chars().all(|c| c.is_ascii_digit()) && typed.len() <= 4 {
            typed.clone_into(&mut self.minutes);
        }
    }

    fn choice(&self) -> Option<SleepChoice> {
        Some(match self.preset? {
            Preset::Minutes(minutes) => SleepChoice::Minutes(minutes),
            Preset::EndOfSong => SleepChoice::Songs(1),
            Preset::QueueEnd => SleepChoice::QueueEnd,
            Preset::Songs => SleepChoice::Songs(self.songs),
            Preset::Custom => SleepChoice::Minutes(self.minutes.parse().ok().filter(|&m| m > 0)?),
        })
    }
}

/// Sets the timer or switches it off. What it says then comes with the server's own event.
pub(super) fn set(choice: SleepChoice, cx: &mut App) {
    post(
        |client| api::menu::sleep(client, choice),
        cx,
        move |cx| {
            if choice == SleepChoice::Off {
                session::toast(t!(sleep_timer_off_done), cx);
            }
        },
    );
}

struct SleepSheet {
    me: Me,
    picks: Picks,
}

pub(super) fn open(cx: &mut App) {
    show(cx, |me, _| SleepSheet {
        me,
        picks: Picks::default(),
    });
    ask(cx);
}

impl SleepSheet {
    fn option(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        preset: Preset,
        cx: &mut Context<Self>,
    ) -> OptionButton {
        OptionButton::new(
            id,
            label,
            self.picks.preset == Some(preset),
            cx.listener(move |this, _, _, cx| {
                this.picks.pick(preset);
                cx.notify();
            }),
        )
    }
}

impl Menu for SleepSheet {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet.flat_radius(16.)
    }
}

impl Render for SleepSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let facts = facts(cx);
        let content = Theme::current(cx).sheet_colors().content;
        let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();
        let (step, typed) = (cx.weak_entity(), cx.weak_entity());
        let minutes = SLEEP_MINUTES.chunks(3).map(|row| {
            option_row(cx)
                .mb(px(8.))
                .children(row.iter().map(|&(label, minutes)| {
                    let preset = Preset::Minutes(minutes);
                    self.option(("sleep-minutes", minutes), label, preset, cx)
                }))
        });
        let minutes: Vec<_> = minutes.collect();
        let album = facts.queue.album;
        div()
            .id("sleep-menu")
            .px(px(16.))
            .child(SheetGrip::new(40., 8., 16.).faint())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .mb(px(16.))
                    .when(rtl, |el| el.flex_row_reverse())
                    .child(icon(Icon::AccessAlarm, 20., Theme::seed()))
                    .child(
                        Text::new(t!(sleep_timer_off))
                            .role(Role::TitleMedium)
                            .color(content),
                    ),
            )
            .children(minutes)
            .child(
                option_row(cx)
                    .mb(px(8.))
                    .child(
                        self.option("sleep-end-of-song", END_OF_SONG, Preset::EndOfSong, cx)
                            .tall(),
                    )
                    .child(
                        self.option(
                            "sleep-end-of-queue",
                            if album {
                                t!(sleep_end_of_album)
                            } else {
                                t!(sleep_end_of_queue)
                            },
                            Preset::QueueEnd,
                            cx,
                        )
                        .tall()
                        .refused(facts.queue_never_ends().then(|| t!(sleep_radio_never_ends))),
                    ),
            )
            .child(
                option_row(cx)
                    .child(
                        self.option("sleep-songs", t!(songs), Preset::Songs, cx)
                            .tall(),
                    )
                    .child(
                        self.option("sleep-custom", CUSTOM, Preset::Custom, cx)
                            .tall(),
                    ),
            )
            .child(SongSteps {
                open: self.picks.preset == Some(Preset::Songs),
                count: self.picks.songs,
                range: SONGS,
                step: Rc::new(move |by, _, cx| {
                    let _ = step.update(cx, |this, cx| {
                        this.picks.songs = this
                            .picks
                            .songs
                            .saturating_add_signed(by)
                            .clamp(*SONGS.start(), *SONGS.end());
                        cx.notify();
                    });
                }),
            })
            .child(MinutesField {
                open: self.picks.preset == Some(Preset::Custom),
                value: self.picks.minutes.clone().into(),
                change: Rc::new(move |value, _, cx| {
                    let _ = typed.update(cx, |this, cx| {
                        this.picks.type_minutes(&value);
                        cx.notify();
                    });
                }),
            })
            .child(div().mt(px(16.)).mb(px(8.)).child(SetButton::new(
                "sleep-set",
                self.picks.choice().is_none(),
                cx.listener(|this, _, _, cx| {
                    if let Some(choice) = this.picks.choice() {
                        set(choice, cx);
                        this.me.close(cx);
                    }
                }),
            )))
            .child(end())
    }
}

#[cfg(test)]
mod tests {
    use super::{Picks, Preset, SleepChoice};

    #[test]
    fn picks_become_the_timer_they_name() {
        let mut picks = Picks::default();
        assert_eq!(picks.choice(), None);
        for (preset, choice) in [
            (Preset::Minutes(45), Some(SleepChoice::Minutes(45))),
            (Preset::EndOfSong, Some(SleepChoice::Songs(1))),
            (Preset::QueueEnd, Some(SleepChoice::QueueEnd)),
            (Preset::Songs, Some(SleepChoice::Songs(3))),
            (Preset::Custom, None),
        ] {
            picks.pick(preset);
            assert_eq!(picks.choice(), choice, "{preset:?}");
        }
        for (typed, kept) in [
            ("0", "0"),
            ("90", "90"),
            ("90m", "90"),
            ("12345", "90"),
            ("", ""),
        ] {
            picks.type_minutes(typed);
            assert_eq!(picks.minutes, kept);
        }
        picks.type_minutes("0");
        assert_eq!(picks.choice(), None);
        picks.type_minutes("90");
        assert_eq!(picks.choice(), Some(SleepChoice::Minutes(90)));
        picks.pick(Preset::Minutes(5));
        picks.pick(Preset::Custom);
        assert_eq!(picks.choice(), None, "a preset clears what was typed");
    }
}

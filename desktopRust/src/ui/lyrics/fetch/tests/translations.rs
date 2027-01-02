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

//! What becomes of a translation, and of the lyrics the user picks, types and deletes.

use super::{Fake, SONG, by_word, community, kept, lines, said, song};
use crate::{
    models::lyrics::{Lyrics, Source},
    ui::lyrics::{
        fetch::{Shown, Write, add, automatic, delete, out_of_step, pick, take_down},
        read::{Provider, tests::lyrics},
    },
};

#[test]
fn the_communitys_own_lyrics_are_translated_by_it_and_can_be_voted_on() {
    let world = Fake::with(&["simpmusic"])
        .set(|settings| {
            settings.ai_translation = true;
            settings.contributes = true;
        })
        .has("simpmusic", community(lines("lyrics"), "l1"));
    *world.0.community.borrow_mut() = Some(community(lines("bản dịch"), "t1"));
    world.run();
    assert_eq!(world.translation(), said("bản dịch", Source::SimpMusic));
    assert!(world.0.ai_given.borrow().is_empty());
    let board = world.0.board.borrow();
    let votes = [&board.vote, &board.translation_vote];
    let ids = votes.map(|vote| vote.as_ref().map(|vote| (vote.id.as_str(), vote.count)));
    assert_eq!(ids, [Some(("l1", 4)), Some(("t1", 4))]);
    // Its own do not go back to it.
    drop(board);
    assert_eq!(world.contributions(), 0);
}

#[test]
fn an_ai_translates_line_by_line_and_once_only() {
    let world = Fake::with(&["lrclib"])
        .set(|settings| {
            settings.ai_translation = true;
            settings.contributes = true;
        })
        .has("lrclib", by_word("<00:01.00>Hello <00:02.00>there"));
    // Its times are its own business.
    let made = lyrics("LINE_SYNCED", &[(90_000, "Xin chào")]);
    *world.0.ai.borrow_mut() = Some(made.clone());
    world.run();
    assert_eq!(
        world.0.ai_given.borrow()[..],
        [lyrics("LINE_SYNCED", &[(1_000, "Hello there")])]
    );
    assert_eq!(world.translation(), Some(("Xin chào".into(), Provider::Ai)));
    assert!(world.wrote(&Write::SaveTranslation(
        SONG.into(),
        "vi".into(),
        made.clone()
    )));
    assert!(world.wrote(&Write::ContributeTranslation(
        SONG.into(),
        "vi".into(),
        made
    )));
    world.run();
    assert_eq!(
        world.0.ai_given.borrow().len(),
        1,
        "the translation kept was not used"
    );
    assert_eq!(world.translation(), Some(("Xin chào".into(), Provider::Ai)));
}

#[test]
fn nothing_is_translated_with_the_ai_off() {
    let world = Fake::with(&["lrclib"]).has("lrclib", lines("Hello"));
    *world.0.ai.borrow_mut() = Some(lines("Xin chào"));
    world.run();
    assert_eq!(world.translation(), None);
    assert!(world.0.ai_given.borrow().is_empty());
}

#[test]
fn a_translation_by_the_word_goes_down_and_an_ai_makes_one() {
    let world = Fake::with(&["simpmusic"])
        .set(|settings| settings.ai_translation = true)
        .has("simpmusic", community(lines("Hello"), "l1"));
    *world.0.community.borrow_mut() = Some(community(by_word("Xin"), "t1"));
    *world.0.ai.borrow_mut() = Some(lines("Xin chào"));
    world.run();
    assert_eq!(world.translation(), Some(("Xin chào".into(), Provider::Ai)));
    let down = Write::Vote {
        id: "t1".into(),
        translated: true,
        up: false,
    };
    assert!(world.wrote(&down));
}

#[test]
fn a_translation_out_of_step_with_the_lyrics_is_refused_and_made_again() {
    let sheet = |shift: i64, late: usize| {
        let line = |at: usize| {
            (
                at as i64 * 10_000 + if at < late { shift } else { 0 },
                "line",
            )
        };
        lyrics("LINE_SYNCED", &(0..8).map(line).collect::<Vec<_>>())
    };
    // Two of eight are a quarter, which passes; three are too many.
    for (late, refused) in [(2, false), (3, true)] {
        let world = Fake::with(&["simpmusic"])
            .set(|settings| settings.ai_translation = true)
            .has("simpmusic", community(sheet(0, 0), "l1"));
        *world.0.community.borrow_mut() = Some(community(sheet(1_001, late), "t1"));
        *world.0.ai.borrow_mut() = Some(lines("made"));
        world.run();
        let provider = world.translation().unwrap().1;
        assert_eq!(provider == Provider::Ai, refused, "{late} late lines");
        let forget = Write::ForgetTranslations(SONG.into(), Some("vi".into()));
        assert_eq!(world.wrote(&forget), refused);
        let down = Write::Vote {
            id: "t1".into(),
            translated: true,
            up: false,
        };
        assert_eq!(world.wrote(&down), refused);
    }
}

#[test]
fn a_translation_of_another_length_is_judged_by_the_nearest_free_lines() {
    let all = lyrics(
        "LINE_SYNCED",
        &[(0, "a"), (5_000, "b"), (10_000, "c"), (15_000, "d")],
    );
    let near = lyrics(
        "LINE_SYNCED",
        &[
            (15_400, "D"),
            (300, "A"),
            (4_600, "B"),
            (10_900, "C"),
            (99_000, "E"),
        ],
    );
    assert_eq!(out_of_step(&all, &near), (0, 4));
    // One line cannot stand under two.
    let few = lyrics("LINE_SYNCED", &[(100, "A"), (5_100, "B")]);
    assert_eq!(out_of_step(&all, &few), (2, 4));
}

#[test]
fn a_slow_translation_of_deleted_lyrics_is_dropped() {
    let world = Fake::with(&["lrclib"])
        .set(|settings| settings.ai_translation = true)
        .has(
            "lrclib",
            Lyrics {
                id: Some("copy".into()),
                ..lines("Hello")
            },
        );
    world.0.ai_waits.set(true);
    *world.0.ai.borrow_mut() = Some(lines("Xin chào"));
    world.run();
    let gone = world.0.board.borrow().shown.clone().unwrap();
    assert!(take_down(&mut world.0.board.borrow_mut(), &gone));
    assert!(world.0.board.borrow().missing);
    world.poll(&mut world.job(|host| async move { delete(&host, gone).await }));
    assert!(world.wrote(&Write::Delete(
        SONG.into(),
        vec![(Source::Lrclib, "copy".into())]
    )));
    world.0.ai_waits.set(false);
    world.poll_translations();
    assert!(
        world.0.translations.borrow().is_empty(),
        "the translation was kept"
    );
    assert_eq!(world.shown(), None);
}

#[test]
fn a_song_skipped_while_it_is_translated_keeps_its_translation() {
    let world = Fake::with(&["lrclib"])
        .set(|settings| settings.ai_translation = true)
        .has("lrclib", lines("Hello"));
    world.0.ai_waits.set(true);
    *world.0.ai.borrow_mut() = Some(lines("Xin chào"));
    world.run();
    {
        let mut board = world.0.board.borrow_mut();
        board.playing = Some("next".into());
        board.shown = Some(Shown {
            id: "next".into(),
            lyrics: lines("Other"),
            provider: Provider::Offline,
            picked: false,
            translation: None,
        });
    }
    world.0.ai_waits.set(false);
    world.poll_translations();
    assert!(world.0.translations.borrow().contains_key("song/vi"));
    assert_eq!(world.translation(), None, "it was shown under another song");
}

#[test]
fn the_communitys_lyrics_are_withdrawn_or_voted_down_when_deleted() {
    for allowed in [true, false] {
        let world = Fake::with(&["simpmusic"]).has("simpmusic", community(lines("Hello"), "l1"));
        *world.0.community.borrow_mut() = Some(community(lines("Xin chào"), "t1"));
        world.0.may_withdraw.set(allowed);
        world.run();
        let gone = world.0.board.borrow().shown.clone().unwrap();
        world.poll(&mut world.job(|host| async move { delete(&host, gone).await }));
        let copies = vec![
            (Source::SimpMusic, "l1".into()),
            (Source::SimpMusic, "t1".into()),
        ];
        assert!(world.wrote(&Write::Delete(SONG.into(), copies)));
        for (id, translated) in [("l1", false), ("t1", true)] {
            let down = Write::Vote {
                id: id.into(),
                translated,
                up: false,
            };
            assert_eq!(world.wrote(&down), !allowed);
        }
    }
}

#[test]
fn deleting_the_copy_kept_remembers_no_source() {
    let world = Fake::with(&[]).keeps(kept(lines("kept")));
    world.run();
    let gone = world.0.board.borrow().shown.clone().unwrap();
    world.poll(&mut world.job(|host| async move { delete(&host, gone).await }));
    assert!(world.wrote(&Write::Delete(SONG.into(), Vec::new())));
}

#[test]
fn lyrics_that_have_changed_meanwhile_stay_on_screen() {
    let world = Fake::with(&["lrclib"]).has("lrclib", lines("new"));
    world.run();
    let old = Shown {
        lyrics: lines("old"),
        ..world.0.board.borrow().shown.clone().unwrap()
    };
    assert!(!take_down(&mut world.0.board.borrow_mut(), &old));
    assert_eq!(world.shown(), said("new", Source::Lrclib));
}

#[test]
fn a_pick_is_kept_shown_and_shared_and_goes_back_to_automatic() {
    let world = Fake::with(&["lrclib"])
        .set(|settings| settings.contributes = true)
        .has("lrclib", lines("automatic"));
    world.run();
    let choose = |host: Fake| async move {
        pick(&host, song(), Source::KuGou, by_word("picked")).await;
    };
    world.poll(&mut world.job(choose));
    assert_eq!(world.shown(), said("picked", Source::KuGou));
    assert!(world.wrote(&Write::Contribute(song(), by_word("picked"))));
    world.run();
    assert_eq!(
        world.asked(),
        ["lrclib"],
        "a source was asked for a picked song"
    );

    let mut playing = world.job(|host| async move {
        assert!(automatic(&host, SONG).await);
    });
    world.poll(&mut playing);
    assert_eq!(world.shown(), None);
    world.run();
    assert_eq!(world.shown(), said("automatic", Source::Lrclib));
}

#[test]
fn typed_lyrics_are_kept_for_a_song_that_has_ended_and_shown_for_one_that_plays() {
    for playing in [true, false] {
        let world = Fake::with(&[]).set(|settings| settings.contributes = true);
        world.0.board.borrow_mut().playing = Some(if playing { SONG } else { "next" }.into());
        world.poll(&mut world.job(|host| async move { add(&host, song(), lines("typed")).await }));
        assert!(world.wrote(&Write::Save(SONG.into(), lines("typed"))));
        assert_eq!(
            world.shown(),
            playing.then(|| ("typed".into(), Provider::Offline))
        );
        assert_eq!(world.contributions(), usize::from(playing));
    }
}

#[test]
fn various_artists_are_nobody_to_ask_for() {
    let mut song = song();
    assert_eq!(song.artist(), "One");
    song.credit = "Who plays".into();
    song.artists = vec!["Various Artists".into()];
    assert_eq!(song.artist(), "Who plays");
    song.artists.clear();
    assert_eq!(song.artist(), "Who plays");
}

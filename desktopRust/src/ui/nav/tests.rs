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

use super::{Route, Selected, Stack};
use std::rc::Rc;

#[test]
fn back_after_tab_switch_returns_home_not_to_the_preceding_tab() {
    let mut stack = Stack::new(0);
    stack.select(Route::Search, || Some(1));
    stack.push(Route::Settings, 2);
    stack.select(Route::Library, || Some(3));
    assert_eq!(stack.current().0, Route::Library);
    stack.back();
    assert_eq!(stack.current().0, Route::Home);
    assert!(!stack.back());
    assert_eq!(stack.selected, Route::Library);
    stack.select(Route::Search, || {
        panic!("should restore Search's existing entries")
    });
    assert_eq!(*stack.current(), (Route::Settings, 2));
    assert!(stack.back());
    assert_eq!(*stack.current(), (Route::Search, 1));
}

#[test]
fn active_tab_reloads_its_top_entry_or_pushes_a_new_one() {
    let mut stack = Stack::new(0);
    assert!(matches!(
        stack.select(Route::Home, || panic!("Home already exists")),
        Selected::Reload
    ));
    stack.push(Route::Settings, 1);
    assert!(matches!(
        stack.select(Route::Home, || Some(2)),
        Selected::Changed
    ));
    assert_eq!(*stack.current(), (Route::Home, 2));
    assert!(stack.back());
    assert_eq!(*stack.current(), (Route::Settings, 1));
    assert!(stack.back());
    assert_eq!(*stack.current(), (Route::Home, 0));
}

#[test]
fn an_unavailable_tab_does_not_touch_selection_or_history() {
    let mut stack = Stack::new(0);
    stack.push(Route::Settings, 1);
    assert!(matches!(
        stack.select(Route::Search, || None),
        Selected::Ignored
    ));
    assert_eq!(*stack.current(), (Route::Settings, 1));
    assert_eq!(stack.selected, Route::Home);
    assert!(stack.back());
    assert!(!stack.back());
}

#[test]
fn saved_tab_keeps_page_entities_and_back_releases_them() {
    let mut stack = Stack::new(Rc::new(0));
    stack.select(Route::Search, || Some(Rc::new(1)));
    let page = Rc::new(2);
    let page_lifetime = Rc::downgrade(&page);
    stack.push(Route::Settings, page);
    stack.select(Route::Library, || Some(Rc::new(3)));
    assert!(page_lifetime.upgrade().is_some());
    stack.select(Route::Search, || panic!("saved Search must not be rebuilt"));
    assert!(Rc::ptr_eq(
        &stack.current().1,
        &page_lifetime.upgrade().unwrap()
    ));
    stack.back();
    assert!(page_lifetime.upgrade().is_none());
}

#[test]
fn switching_home_restores_its_saved_detail_without_duplicate_home() {
    let mut stack = Stack::new(0);
    stack.push(Route::Settings, 1);
    stack.select(Route::Search, || Some(2));
    stack.select(Route::Home, || panic!("Home already exists"));
    assert_eq!(*stack.current(), (Route::Settings, 1));
    stack.back();
    assert!(!stack.back());
    assert_eq!(*stack.current(), (Route::Home, 0));
}

#[test]
fn a_page_put_in_the_place_of_another_leaves_back_to_the_one_before_both() {
    let mut stack = Stack::new(0);
    stack.push(Route::RadioBuilder, 1);
    stack.replace(Route::Settings, 2);
    assert_eq!(*stack.current(), (Route::Settings, 2));
    assert!(stack.back());
    assert_eq!(*stack.current(), (Route::Home, 0));
    assert!(!stack.back());
}

#[test]
fn forward_goes_on_to_what_back_has_left_until_another_page_is_opened() {
    let mut stack = Stack::new(0);
    stack.push(Route::Settings, 1);
    stack.push(Route::Notifications, 2);
    assert!(!stack.forward(|_| panic!("nothing has been left")));
    assert!(stack.back() && stack.back());
    assert!(stack.forward(|route| (*route == Route::Settings).then_some(3)));
    assert_eq!(*stack.current(), (Route::Settings, 3));
    assert!(stack.forward(|route| (*route == Route::Notifications).then_some(4)));
    assert_eq!(*stack.current(), (Route::Notifications, 4));
    stack.back();
    stack.push(Route::Library, 5);
    assert!(!stack.forward(|_| panic!("another page was opened")));
}

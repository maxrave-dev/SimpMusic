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

use super::instance::Running;
use block2::RcBlock;
use gpui_kit::{App, Bounds, Hsla, Pixels, Rgba, Window};
use objc2::{
    MainThreadMarker, class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Bool, Imp, NSObjectProtocol, ProtocolObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSColor, NSView, NSWindow, NSWindowDidExitFullScreenNotification,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSNotificationCenter;
use objc2_quartz_core::{CALayer, CATransaction};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{cell::Cell, mem, ptr::NonNull, rc::Rc, sync::OnceLock, time::Duration};

/// How long a second start waits for the link it was started with, which the system sends once it runs.
const LINK_WAIT: Duration = Duration::from_secs(3);

type Observer = Retained<ProtocolObject<dyn NSObjectProtocol>>;

pub(crate) fn window_of(window: &Window) -> Option<Retained<NSWindow>> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        // SAFETY: the view lives as long as the window it was asked of, and this is the main thread.
        RawWindowHandle::AppKit(handle) => {
            unsafe { handle.ns_view.cast::<NSView>().as_ref() }.window()
        }
        _ => None,
    }
}

fn view_of(window: &Window) -> Option<Retained<NSView>> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        // SAFETY: the view is alive, and this is the main thread.
        RawWindowHandle::AppKit(handle) => unsafe {
            Retained::retain(handle.ns_view.as_ptr().cast())
        },
        _ => None,
    }
}

/// A line the system draws over the window by itself, between two frames of GPUI's as well.
pub(crate) struct SystemLine {
    view: Retained<NSView>,
    layer: Retained<CALayer>,
    ink: Cell<Option<Hsla>>,
}

impl SystemLine {
    pub(crate) fn new(window: &Window) -> Option<Self> {
        let view = view_of(window)?;
        let layer = CALayer::new();
        layer.setHidden(true);
        view.layer()?.addSublayer(&layer);
        Some(Self {
            view,
            layer,
            ink: Cell::default(),
        })
    }

    pub(crate) fn place(&self, at: Bounds<Pixels>, ink: Hsla) {
        let [x, y, width, height] =
            [at.origin.x, at.origin.y, at.size.width, at.size.height].map(f64::from);
        let y = if self.view.isFlipped() {
            y
        } else {
            self.view.bounds().size.height - y - height
        };
        at_once(|| {
            self.layer
                .setFrame(CGRect::new(CGPoint::new(x, y), CGSize::new(width, height)));
            self.layer.setCornerRadius(height.min(width) / 2.);
            if self.ink.replace(Some(ink)) != Some(ink)
                && let Some(window) = self.view.window()
            {
                self.layer.setContentsScale(window.backingScaleFactor());
                let color = Rgba::from(ink);
                let parts = [color.r, color.g, color.b, color.a].map(f64::from);
                // In the colors of the screen itself, as the window's own are.
                let color = window.colorSpace().map(|space| unsafe {
                    // SAFETY: four parts, as many as the call is told of, for a space of three and the alpha.
                    NSColor::colorWithColorSpace_components_count(
                        &space,
                        NonNull::from(&parts).cast(),
                        4,
                    )
                });
                self.layer
                    .setBackgroundColor(color.map(|color| color.CGColor()).as_deref());
            }
            self.layer.setHidden(false);
        });
    }

    pub(crate) fn hide(&self) {
        if !self.layer.isHidden() {
            at_once(|| self.layer.setHidden(true));
        }
    }
}

impl Drop for SystemLine {
    fn drop(&mut self) {
        self.layer.removeFromSuperlayer();
    }
}

pub(crate) fn voice_over() -> bool {
    // SAFETY: both are there on every macOS the app runs on, and take and give what is said here.
    unsafe {
        let workspace: Retained<AnyObject> = msg_send![class!(NSWorkspace), sharedWorkspace];
        msg_send![&workspace, isVoiceOverEnabled]
    }
}

/// Without this the system takes a quarter of a second over each change.
fn at_once(change: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    change();
    CATransaction::commit();
}

/// AppKit tells GPUI of every change at once, so what changes a window runs after GPUI is done with it.
fn later(cx: &App, work: impl FnOnce() + 'static) {
    cx.foreground_executor()
        .spawn(async move { work() })
        .detach();
}

pub fn hide(window: &Window, cx: &App) -> bool {
    if let Some(window) = window_of(window) {
        later(cx, move || {
            if !window.styleMask().contains(NSWindowStyleMask::FullScreen) {
                return window.orderOut(None);
            }
            // Hidden in full screen it would leave a black Space behind.
            let center = NSNotificationCenter::defaultCenter();
            let observer: Rc<Cell<Option<Observer>>> = Rc::default();
            let left = RcBlock::new({
                let (window, center, observer) = (window.clone(), center.clone(), observer.clone());
                move |_| {
                    window.orderOut(None);
                    if let Some(observer) = observer.take() {
                        // SAFETY: it is what the center gave for this very observation.
                        unsafe { center.removeObserver(observer.as_ref()) };
                    }
                }
            });
            // SAFETY: the block runs on the main thread, where the notification is posted.
            observer.set(Some(unsafe {
                center.addObserverForName_object_queue_usingBlock(
                    Some(NSWindowDidExitFullScreenNotification),
                    Some(&window),
                    None,
                    &left,
                )
            }));
            window.toggleFullScreen(None);
        });
    }
    true
}

pub fn show(window: &Window, cx: &App) {
    if let Some(window) = window_of(window) {
        later(cx, move || {
            if window.isMiniaturized() {
                window.deminiaturize(None);
            }
        });
    }
}

type Reopen = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject, Bool) -> Bool;
static GPUI_REOPEN: OnceLock<Imp> = OnceLock::new();

extern "C-unwind" fn reopen(delegate: &AnyObject, name: Sel, app: *mut AnyObject, _: Bool) -> Bool {
    let Some(&original) = GPUI_REOPEN.get() else {
        return Bool::YES;
    };
    // SAFETY: the implementation GPUI registered under this selector, which has this signature.
    let original = unsafe { mem::transmute::<Imp, Reopen>(original) };
    original(delegate, name, app, Bool::NO)
}

/// GPUI passes a click on the Dock icon on only while no window is on screen. With the mini player open the app's
/// own window could not be brought back that way.
pub fn integrate() {
    let Some(delegate) =
        MainThreadMarker::new().and_then(|main| NSApplication::sharedApplication(main).delegate())
    else {
        return;
    };
    let delegate: &AnyObject = delegate.as_ref();
    if let Some(method) = delegate
        .class()
        .instance_method(sel!(applicationShouldHandleReopen:hasVisibleWindows:))
    {
        let _ = GPUI_REOPEN.set(method.implementation());
        // SAFETY: the same signature as the method it takes the place of.
        unsafe { method.set_implementation(mem::transmute::<Reopen, Imp>(reopen)) };
    }
}

/// The system starts a second SimpMusic when a link belongs to another copy of the app, and hands it the link only
/// once it runs, never as an argument.
pub fn hand_over(running: Running, link: Option<&str>) {
    if link.is_some() {
        running.ask(link);
        return;
    }
    let (app, _) = crate::theme::application();
    let running = Rc::new(running);
    app.on_open_urls({
        let running = running.clone();
        move |links| {
            running.ask(links.first().map(String::as_str));
            std::process::exit(0);
        }
    });
    app.run(move |cx| {
        let wait = cx.background_executor().timer(LINK_WAIT);
        cx.spawn(async move |cx| {
            wait.await;
            running.ask(None);
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

#[cfg(feature = "hot")]
pub(crate) fn is_minimized(window: &Window) -> bool {
    window_of(window).is_some_and(|window| window.isMiniaturized())
}

/// Has `window` stand `at` from the upper left corner of `other`, and when `joined` go wherever that one goes. Where
/// the screen ends before that it stands over the other's own edge.
///
/// What comes back does it, to be called when no update is under way: during one GPUI does not hear that the window has
/// come to a screen of another scale, and goes on drawing for the one before.
#[cfg(feature = "hot")]
pub(crate) fn stand_by(
    window: &Window,
    other: &Window,
    at: gpui_kit::Point<Pixels>,
    joined: bool,
) -> Option<impl FnOnce() + use<>> {
    let (own, other) = (window_of(window)?, window_of(other)?);
    Some(move || stand(&own, &other, at, joined))
}

#[cfg(feature = "hot")]
fn stand(own: &NSWindow, other: &NSWindow, at: gpui_kit::Point<Pixels>, joined: bool) {
    let place = other.frame();
    let left = place.origin.x + f64::from(at.x);
    // SAFETY: plain calls of NSWindow and NSScreen, with the types AppKit declares, on the main thread.
    unsafe {
        let screen: Option<Retained<AnyObject>> = msg_send![other, screen];
        let room = screen.is_none_or(|screen| {
            let seen: CGRect = msg_send![&*screen, visibleFrame];
            left >= seen.origin.x
        });
        let x = if room { left } else { place.origin.x + 8. };
        let y = place.origin.y + place.size.height - f64::from(at.y);
        let _: () = msg_send![own, setFrameTopLeftPoint: CGPoint::new(x, y)];
        // The system would draw one, and a line, round the empty part of the window too.
        let _: () = msg_send![own, setHasShadow: Bool::NO];
        let parent: Option<Retained<AnyObject>> = msg_send![own, parentWindow];
        if joined && parent.is_none() {
            // Not over other apps, as a pop-up of GPUI's is.
            let _: () = msg_send![own, setLevel: 0_isize];
            let _: () = msg_send![own, setCollectionBehavior: 0_usize];
            let _: () = msg_send![other, addChildWindow: own, ordered: 1_isize];
        }
    }
}

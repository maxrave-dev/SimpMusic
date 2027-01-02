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

pub mod color;
pub mod metrics;
pub mod motion;
pub mod typography;

use self::color::{
    DESKTOP_PANEL_DARK, DESKTOP_WINDOW_DARK, DESKTOP_WINDOW_LIGHT, SEED, Scheme, Style,
};
use gpui_kit::*;
use std::{borrow::Cow, cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    System,
    #[default]
    Dark,
    Light,
    Amoled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub mode: Mode,
    pub seed: u32,
    pub text_scale: f32,
    pub system_font: bool,
    pub title_marquee: bool,
    pub liquid_glass: bool,
    pub tint: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            mode: Mode::Dark,
            seed: SEED,
            text_scale: 1.,
            system_font: false,
            title_marquee: true,
            liquid_glass: false,
            tint: 0.5,
        }
    }
}

#[derive(Clone)]
pub struct Theme {
    pub scheme: Rc<Scheme>,
    /// What text and icons without a colour of their own take, Compose's LocalContentColor.
    pub content: Hsla,
    pub dark: bool,
    pub amoled: bool,
    pub force_dark_text: bool,
    pub sheet_over_dark: bool,
    pub(crate) sheet_container: Option<Hsla>,
    /// The surface what is drawn in it stands on, for the tips (LocalTipLayer).
    pub(crate) tip_layer: u64,
    pub appearance: Appearance,
    app: Rc<Scheme>,
    forced: Rc<Scheme>,
    app_dark: bool,
}

impl Global for Theme {}
thread_local! { static SCOPES: RefCell<Vec<Theme>> = const { RefCell::new(Vec::new()) }; }

impl Theme {
    pub fn new(settings: Appearance, system: WindowAppearance) -> Self {
        let amoled = settings.mode == Mode::Amoled;
        let dark = match settings.mode {
            Mode::System => matches!(
                system,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            Mode::Dark | Mode::Amoled => true,
            Mode::Light => false,
        };
        let scheme = Scheme::from_seed(settings.seed, dark, Style::TonalSpot);
        let scheme = Rc::new(if amoled {
            scheme.amoled()
        } else if !dark {
            scheme.with_neutral_light_surfaces()
        } else {
            scheme
        });
        let forced = if dark {
            scheme.clone()
        } else {
            Rc::new(Scheme::from_seed(settings.seed, true, Style::TonalSpot))
        };
        Self {
            app: scheme.clone(),
            forced,
            content: scheme.on_surface_variant,
            scheme,
            dark,
            amoled,
            force_dark_text: false,
            sheet_over_dark: false,
            sheet_container: None,
            tip_layer: 0,
            appearance: settings,
            app_dark: dark,
        }
    }

    pub fn current(cx: &App) -> Self {
        SCOPES
            .with_borrow(|stack| stack.last().cloned())
            .unwrap_or_else(|| cx.global::<Self>().clone())
    }

    pub fn apply(settings: Appearance, system: WindowAppearance, cx: &mut App) {
        let current = cx.global::<Self>();
        let system_dark = matches!(
            system,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        if current.appearance != settings
            || settings.mode == Mode::System && current.dark != system_dark
        {
            cx.set_global(Self::new(settings, system));
            cx.refresh_windows();
        }
    }

    /// The glass as it would look with this much tint, before that is stored: everything glass follows the slider.
    pub fn preview_tint(tint: f32, cx: &mut App) {
        let mut theme = cx.global::<Self>().clone();
        if theme.appearance.tint != tint {
            theme.appearance.tint = tint;
            cx.set_global(theme);
            cx.refresh_windows();
        }
    }

    pub fn observe_window(window: &Window) -> Subscription {
        window.observe_window_appearance(|window, cx| {
            Self::apply(cx.global::<Self>().appearance, window.appearance(), cx);
        })
    }

    pub fn force_dark(&self) -> Self {
        Self {
            scheme: self.forced.clone(),
            content: self.forced.on_surface_variant,
            dark: true,
            force_dark_text: true,
            ..self.clone()
        }
    }

    pub fn sheet(&self) -> Self {
        if !self.force_dark_text {
            return self.clone();
        }
        Self {
            scheme: self.app.clone(),
            content: self.app.on_surface_variant,
            dark: self.app_dark,
            force_dark_text: false,
            sheet_over_dark: true,
            ..self.clone()
        }
    }

    /// Only the scheme changes: text keeps the colours of the screen around it.
    pub fn from_artwork(&self, seed: u32) -> Self {
        // Whoever draws in it asks at each frame, and mostly for the one it had.
        thread_local! { static LAST: RefCell<Option<(u32, Rc<Scheme>)>> = const { RefCell::new(None) }; }
        let scheme = LAST.with_borrow_mut(|last| match last {
            Some((of, scheme)) if *of == seed => scheme.clone(),
            _ => {
                let scheme = Rc::new(Scheme::from_seed(seed, true, Style::Vibrant));
                *last = Some((seed, scheme.clone()));
                scheme
            }
        });
        Self {
            scheme,
            dark: true,
            ..self.clone()
        }
    }

    /// The app's own colour, the same in every theme.
    pub fn seed() -> Hsla {
        rgb(SEED).into()
    }

    pub fn player_active(&self) -> Hsla {
        if self.dark {
            rgb(SEED).into()
        } else {
            self.scheme.primary
        }
    }

    /// The title of a card or a row in a list: plain white on a page that is dark in every theme.
    pub fn item_title(&self) -> Hsla {
        if self.force_dark_text {
            rgb(0xffffff).into()
        } else {
            self.scheme.on_surface
        }
    }

    pub fn favorite_red(&self) -> Hsla {
        rgb(color::FAVORITE_RED).into()
    }

    pub fn downloaded(&self) -> Hsla {
        rgb(color::DOWNLOADED).into()
    }

    pub fn window_bg(&self) -> Hsla {
        rgb(if self.dark {
            DESKTOP_WINDOW_DARK
        } else {
            DESKTOP_WINDOW_LIGHT
        })
        .into()
    }

    pub fn panel_bg(&self) -> Hsla {
        if self.dark {
            rgb(if self.amoled {
                DESKTOP_WINDOW_DARK
            } else {
                DESKTOP_PANEL_DARK
            })
            .into()
        } else {
            self.scheme.surface_container
        }
    }

    pub fn sheet_colors(&self) -> SheetColors {
        let s = &self.scheme;
        if self.force_dark_text {
            SheetColors {
                container: rgb(0x242424).into(),
                handle: rgb(0x474545).into(),
                content: rgb(0xffffff).into(),
                subtitle: rgb(0xb0b0a0).into(),
                disabled: rgb(0x888888).into(),
            }
        } else {
            SheetColors {
                container: s.surface_container_low,
                handle: s.outline_variant,
                content: s.on_surface,
                subtitle: s.on_surface_variant,
                disabled: s.on_surface_variant.opacity(0.38),
            }
        }
    }
}

pub struct SheetColors {
    pub container: Hsla,
    pub handle: Hsla,
    pub content: Hsla,
    pub subtitle: Hsla,
    pub disabled: Hsla,
}

struct FontMetricsSource(Arc<dyn PlatformTextSystem>);
impl Global for FontMetricsSource {}

/// What turns glyphs into pixels, for pictures drawn without a window.
pub(crate) fn glyph_source(cx: &App) -> Arc<dyn PlatformTextSystem> {
    cx.global::<FontMetricsSource>().0.clone()
}

pub fn application() -> (Application, Arc<dyn PlatformTextSystem>) {
    let platform = gpui_platform::current_platform(false);
    let text_system = platform.text_system();
    (Application::with_platform(platform), text_system)
}

pub fn install(cx: &mut App, text_system: Arc<dyn PlatformTextSystem>) {
    gpui_kit::base::init(cx);
    cx.set_global(FontMetricsSource(text_system));
    let fonts = [typography::POPPINS, typography::SPACE_MONO];
    let flags = cfg!(windows).then_some(typography::FLAGS);
    cx.text_system()
        .add_fonts(fonts.into_iter().chain(flags).map(Cow::Borrowed).collect())
        .expect("embedded fonts");
    cx.set_global(Theme::new(Appearance::default(), cx.window_appearance()));
}

/// Whether the pointer last went down over a page that is dark in every theme. A menu opens from a handler, outside
/// every scope, and the glass of its sheet has to know (Theme.kt LocalSheetOverDarkScreen).
struct Pressed(bool);
impl Global for Pressed {}

pub(crate) fn pressed_over_dark(cx: &App) -> bool {
    cx.try_global::<Pressed>().is_some_and(|pressed| pressed.0)
}

/// The window hears a press before the scopes in it do.
pub(crate) fn press_window(cx: &mut App) {
    cx.set_global(Pressed(false));
}

pub fn scoped(theme: Theme, child: impl IntoElement) -> ThemeScope {
    ThemeScope {
        theme,
        child: child.into_any_element(),
    }
}

/// Runs what reads the theme before there is an element to scope.
pub fn within<R>(theme: Theme, work: impl FnOnce() -> R) -> R {
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            SCOPES.with_borrow_mut(|stack| {
                stack.pop();
            });
        }
    }
    SCOPES.with_borrow_mut(|stack| stack.push(theme));
    let _pop = Pop;
    work()
}

pub struct ThemeScope {
    theme: Theme,
    child: AnyElement,
}

impl ThemeScope {
    fn run<R>(&mut self, f: impl FnOnce(&mut AnyElement) -> R) -> R {
        within(self.theme.clone(), || f(&mut self.child))
    }
}

impl Element for ThemeScope {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.run(|c| c.request_layout(w, cx)), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        self.run(|c| {
            c.prepaint(w, cx);
        });
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        let dark = self.theme.force_dark_text || self.theme.sheet_over_dark;
        w.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase.capture() && bounds.contains(&event.position) {
                cx.set_global(Pressed(dark));
            }
        });
        self.run(|c| c.paint(w, cx));
    }
}

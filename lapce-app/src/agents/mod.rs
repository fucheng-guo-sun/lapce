//! The Agents window, for work with coding agents. There is one at most. It is no editor window, and
//! [`AppData::windows`] does not hold it. What is in it has a crate of its own.

mod keys;
mod look;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use floem::{
    Application, IntoView, View,
    event::listener,
    kurbo::{Point, Size},
    reactive::{Effect, Memo, RwSignal, Scope, SignalGet, SignalUpdate},
    views::Decorators,
    window::{Window, WindowConfig, WindowId},
};
use lapce_agents::{AgentsView, Bar, Given, Sidebar};
use serde::{Deserialize, Serialize};

use self::{keys::AgentsKeys, look::look_from};
use crate::{
    app::AppData, db::LapceDb, keypress::KeyPressData, quit::ask_in_front,
    window_frame::resize_edges,
};

const TITLE: &str = "Agents - Lapce";

const FIRST_SIZE: Size = Size::new(1280.0, 800.0);

const SMALLEST: Size = Size::new(480.0, 360.0);

/// Of the first of the three buttons of macOS. With it their middle is 24 from the top, the middle
/// of the bar: macOS draws them a point above the middle of their own height.
const MAC_BUTTONS: (f64, f64) = (18.0, 17.0);

/// What the next start has of the window.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptAgents {
    is_open: bool,
    size: Size,
    /// None till the system tells it.
    pos: Option<Point>,
    sidebar: Sidebar,
}

impl Default for KeptAgents {
    fn default() -> Self {
        Self {
            is_open: false,
            size: FIRST_SIZE,
            pos: None,
            sidebar: Sidebar::default(),
        }
    }
}

#[derive(Clone, Copy, Default)]
enum Now {
    #[default]
    Closed,
    /// Its view is not made yet.
    Opens,
    Open(Window),
}

/// The one Agents window, open or not.
#[derive(Clone)]
pub struct Agents(Rc<State>);

struct State {
    now: Cell<Now>,
    has_keys: Cell<bool>,
    kept: RefCell<KeptAgents>,
}

impl Agents {
    pub(crate) fn new(db: &LapceDb) -> Self {
        Self(Rc::new(State {
            now: Cell::default(),
            has_keys: Cell::default(),
            kept: RefCell::new(db.get_agents_window()),
        }))
    }

    /// None while it is closed.
    pub fn window(&self) -> Option<WindowId> {
        match self.0.now.get() {
            Now::Open(window) => window.id(),
            _ => None,
        }
    }

    pub(crate) fn has_keys(&self) -> bool {
        self.0.has_keys.get()
    }

    /// Writes nothing if that is how it was.
    fn keep(&self, change: impl FnOnce(&mut KeptAgents)) {
        let before = *self.0.kept.borrow();
        let mut kept = before;
        change(&mut kept);
        if kept != before {
            *self.0.kept.borrow_mut() = kept;
            LapceDb::global().save_agents_window(kept);
        }
    }
}

impl AppData {
    /// Opens the window with the last windows, if it is noted as open.
    pub(crate) fn open_last_agents(&self, app: Application) -> Application {
        if !self.agents.0.kept.borrow().is_open {
            return app;
        }
        self.agents.0.now.set(Now::Opens);
        let data = self.clone();
        app.open_window(
            move |window| data.agents_view(window),
            Some(self.agents_config()),
        )
    }

    /// Opens the window, or brings it in front.
    pub(crate) fn open_agents(&self) {
        match self.agents.0.now.get() {
            Now::Closed => {
                self.agents.0.now.set(Now::Opens);
                let data = self.clone();
                Window::open(
                    move |window| data.agents_view(window),
                    self.agents_config(),
                );
            }
            Now::Opens => {}
            Now::Open(window) => {
                if window.is_minimized() {
                    window.set_minimized(false);
                }
                ask_in_front(window);
            }
        }
    }

    fn agents_config(&self) -> WindowConfig {
        let kept = *self.agents.0.kept.borrow();
        let config = self
            .default_window_config()
            .title(TITLE)
            .size(kept.size)
            .min_size(SMALLEST);
        let config = match kept.pos {
            Some(pos) => config.position(pos),
            None => config,
        };
        let has_own_title = cfg!(target_os = "macos")
            || self.config.get_untracked().core.custom_titlebar;
        config
            .show_titlebar(!has_own_title)
            .mac_os_config(|mac| mac.traffic_lights_offset(MAC_BUTTONS))
    }

    fn agents_view(&self, window: Window) -> impl View + use<> {
        let agents = self.agents.clone();
        agents.0.now.set(Now::Open(window));
        agents.keep(|kept| kept.is_open = true);

        let config = self.config.read_only();
        let scale = self.window_scale;
        let is_full_screen = RwSignal::new(false);
        let has_own_title = config.get_untracked().core.custom_titlebar;
        let given = Given {
            look: Memo::new(move |_| look_from(&config.get(), scale.get())),
            sidebar: agents.0.kept.borrow().sidebar,
            keep_sidebar: {
                let agents = agents.clone();
                Rc::new(move |sidebar| agents.keep(|kept| kept.sidebar = sidebar))
            },
            bar: match cfg!(target_os = "macos") {
                true => Bar::Mac {
                    is_full_screen: Memo::new(move |_| is_full_screen.get()),
                },
                false => Bar::Logo {
                    has_buttons: has_own_title,
                },
            },
            edges: resize_edges(config).into_any(),
        };
        let view = AgentsView::new(given);

        let keys = RwSignal::new(KeyPressData::new(
            Scope::current(),
            &config.get_untracked(),
        ));
        Effect::new(move |_| {
            let config = config.get();
            keys.update(|keys| keys.update_keymaps(&config));
        });
        let focus = AgentsKeys::new(self.clone(), window);

        #[cfg(target_os = "macos")]
        let view = {
            let app = self.clone();
            view.window_menu(move || {
                app.menu_without_an_editor(&keys.get(), Some(window))
            })
        };
        let app = self.clone();
        let [resized, moved, gained, lost] = std::array::from_fn(|_| agents.clone());
        view.window_scale(move || scale.get())
            .on_event_stop(listener::KeyDown, move |cx, key| {
                let keys = keys.get_untracked();
                if keys.key_down(key, &focus).handled {
                    cx.prevent_default();
                }
            })
            .on_event_stop(listener::WindowResized, move |_, size| {
                resized.keep(|kept| kept.size = *size);
                is_full_screen.set(is_in_full_screen());
            })
            .on_event_stop(listener::WindowMoved, move |_, pos| {
                moved.keep(|kept| kept.pos = Some(*pos));
            })
            .on_event_stop(listener::WindowGainedFocus, move |_, _| {
                gained.0.has_keys.set(true);
            })
            .on_event_stop(listener::WindowLostFocus, move |_, _| {
                lost.0.has_keys.set(false);
            })
            .on_event_stop(listener::WindowClosed, move |_, _| {
                app.agents_closed(window);
            })
    }

    fn agents_closed(&self, window: Window) {
        // It can be open again.
        if self.agents.window() == window.id() {
            self.agents.0.now.set(Now::Closed);
            self.agents.0.has_keys.set(false);
        }
        // As Lapce ends it is closed too, and comes back.
        if !self.app_terminated.get_untracked() {
            self.agents.keep(|kept| kept.is_open = false);
        }
    }
}

/// Asks AppKit, as floem does not tell it. The size does not: with a menu bar that hides, a maximized
/// window covers the screen too. Such a window goes to full screen without an event of floem, and
/// keeps the room for the three buttons there.
#[cfg(target_os = "macos")]
fn is_in_full_screen() -> bool {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSWindowStyleMask};

    let Some(main_thread) = MainThreadMarker::new() else {
        return false;
    };
    NSApplication::sharedApplication(main_thread)
        .windows()
        .iter()
        .any(|window| {
            window.title().to_string() == TITLE
                && window.styleMask().contains(NSWindowStyleMask::FullScreen)
        })
}

#[cfg(not(target_os = "macos"))]
fn is_in_full_screen() -> bool {
    false
}

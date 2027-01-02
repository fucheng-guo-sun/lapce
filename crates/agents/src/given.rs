//! What Lapce gives the window: how it is to look, and what only Lapce can do for it.

use std::rc::Rc;

use floem::{AnyView, peniko::Color, reactive::Memo};
use floem_store::Store;
use serde::{Deserialize, Serialize};

/// The colours by what they are for, the font and the icons, of the theme and the settings as they
/// are now.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub text: Color,
    pub dim: Color,
    pub icon: Color,
    /// The ground of what is around a page.
    pub frame: Color,
    pub page: Color,
    /// The line between two grounds.
    pub line: Color,
    /// The ground of the chosen row.
    pub chosen: Color,
    pub hovered: Color,
    pub pressed: Color,
    /// The ring of what has the keys.
    pub focus: Color,
    /// What the pointer drags.
    pub dragged: Color,
    pub tip: Color,
    pub tip_text: Color,
    /// As CSS has it. None for the one of the system.
    pub font_family: Option<String>,
    pub icons: Icons,
}

/// Each as the text of its SVG.
#[derive(Clone, Debug, PartialEq)]
pub struct Icons {
    pub sidebar: String,
    pub sidebar_folded: String,
    pub overview: String,
    pub pull_requests: String,
    pub reviews: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Store)]
pub struct Sidebar {
    /// In points at zoom 1.
    pub width: f64,
    pub is_folded: bool,
}

impl Sidebar {
    pub const NARROWEST: f64 = 220.0;
    pub const WIDEST: f64 = 480.0;
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            width: 304.0,
            is_folded: false,
        }
    }
}

/// What the window is made with.
pub struct Given {
    pub look: Memo<Look>,
    /// As it was kept.
    pub sidebar: Sidebar,
    /// Called with each change of it.
    pub keep_sidebar: Rc<dyn Fn(Sidebar)>,
    /// The room at the left of the title bar for the buttons of the system.
    pub system_buttons: f64,
    /// Those that minimize, maximize and close the window, for the right of the title bar.
    pub buttons: AnyView,
    /// What resizes the window, to lie over all of it.
    pub edges: AnyView,
}

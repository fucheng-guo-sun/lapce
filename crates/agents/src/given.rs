//! What Lapce gives the window: how it is to look, and what only Lapce can do for it.

use std::rc::Rc;

use floem::{AnyView, peniko::Color, reactive::Memo};
use floem_store::Store;
use serde::{Deserialize, Serialize};

/// The colours by what they are for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    /// The ground of the title bar and the sidebar.
    pub frame: Color,
    pub page: Color,
    /// The line between two grounds.
    pub line: Color,
    /// Of the icons too.
    pub text: Color,
    pub dim: Color,
    /// The ground of the chosen row, and of what the pointer is over.
    pub chosen: Color,
    /// The ground of the icon on an empty page.
    pub tile: Color,
    /// The ring of what has the keys, and the line that is dragged.
    pub focus: Color,
    /// The wide part of the ring.
    pub focus_soft: Color,
    pub tip: Color,
    pub tip_text: Color,
    pub logo: Color,
    /// The ground of the button that closes the window, with the pointer over it.
    pub close: Color,
    pub close_icon: Color,
}

const fn rgb(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_rgb8(r, g, b)
}

impl Colors {
    pub const DARK: Self = Self {
        frame: rgb(0x21252B),
        page: rgb(0x282C34),
        line: rgb(0x3B404B),
        text: rgb(0xD7DAE0),
        dim: rgb(0xA9B0BD),
        chosen: rgb(0x33373D),
        tile: rgb(0x383C43),
        focus: rgb(0x61AFEF),
        focus_soft: rgb(0x416A8D),
        tip: rgb(0xD7DAE0),
        tip_text: rgb(0x282C34),
        logo: rgb(0x61AFEF),
        close: rgb(0x48363C),
        close_icon: rgb(0xE37981),
    };

    pub const LIGHT: Self = Self {
        frame: rgb(0xF0F0F1),
        page: rgb(0xFAFAFA),
        line: rgb(0xDFDFE1),
        text: rgb(0x383A42),
        dim: rgb(0x646772),
        chosen: rgb(0xDEDEE0),
        tile: rgb(0xF0F0F1),
        focus: rgb(0x4078F2),
        focus_soft: rgb(0x98B4F1),
        tip: rgb(0x383A42),
        tip_text: rgb(0xFAFAFA),
        logo: rgb(0x3C71E3),
        close: rgb(0xEBC7C4),
        close_icon: rgb(0xD52111),
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub colors: Colors,
    /// As CSS has it. None for the one of the system.
    pub font_family: Option<String>,
    /// The scale that the window is drawn with.
    pub zoom: f64,
}

impl Look {
    /// The width of a line that the zoom leaves as it is.
    pub(crate) fn thin(&self) -> f64 {
        1.0 / self.zoom
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Store)]
pub struct Sidebar {
    /// In points at zoom 1.
    pub width: f64,
    pub is_folded: bool,
}

impl Sidebar {
    pub const USUAL: f64 = 304.0;
    pub const NARROWEST: f64 = 220.0;
    pub const WIDEST: f64 = 480.0;
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            width: Self::USUAL,
            is_folded: false,
        }
    }
}

/// What the title bar has beside the button of the sidebar.
#[derive(Clone, Copy)]
pub enum Bar {
    /// Room for the three buttons of macOS, which are gone in full screen.
    Mac { is_full_screen: Memo<bool> },
    /// The logo, and the buttons of the window where the system gives it none.
    Logo { has_buttons: bool },
}

/// What the window is made with.
pub struct Given {
    pub look: Memo<Look>,
    /// As it was kept.
    pub sidebar: Sidebar,
    /// Called with each change of it.
    pub keep_sidebar: Rc<dyn Fn(Sidebar)>,
    pub bar: Bar,
    /// What resizes the window, to lie over all of it.
    pub edges: AnyView,
}

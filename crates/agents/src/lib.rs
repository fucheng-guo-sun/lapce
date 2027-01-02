//! What is in the Agents window of Lapce, for work with coding agents. Lapce opens it and keeps its
//! place.

mod given;
mod icon_button;
mod page;
mod sidebar;
mod title_bar;
mod view;

use floem::{style::Style, unit::LineHeightValue};
use floem_store::Store;

pub use given::{Given, Icons, Look, Sidebar};
pub use page::Page;
pub use view::AgentsView;

/// What the window shows.
#[derive(Clone, Debug, Store)]
struct Shown {
    page: Page,
    sidebar: Sidebar,
}

/// One line of text, cut where there is no room.
fn text(s: Style, size: f32, line: f32) -> Style {
    s.font_size(size)
        .line_height(LineHeightValue::Pt(line))
        .min_width(0.0)
        .text_ellipsis()
        .selectable(false)
}

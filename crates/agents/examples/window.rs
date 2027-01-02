//! Opens the window without Lapce. The button at the right changes between dark and light.

use std::rc::Rc;

use floem::{
    Application, IntoView, ParentView,
    peniko::Color,
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate},
    views::{Button, Decorators, Empty, Stack},
    window::WindowConfig,
};
use lapce_agents::{AgentsView, Given, Icons, Look, Sidebar};

fn main() {
    Application::new()
        .open_window(
            |_| example(),
            Some(
                WindowConfig::default()
                    .size((1280.0, 800.0))
                    .title("Agents")
                    .apply_default_theme(false),
            ),
        )
        .run();
}

fn example() -> impl IntoView {
    let is_light = RwSignal::new(false);
    let buttons = Button::new()
        .children("Dark / Light")
        .on_click(move |_| is_light.update(|is_light| *is_light = !*is_light))
        .style(|s| s.margin_right(12.0));
    let window = AgentsView::new(Given {
        look: Memo::new(move |_| match is_light.get() {
            true => light(),
            false => dark(),
        }),
        sidebar: Sidebar::default(),
        keep_sidebar: Rc::new(|_| {}),
        system_buttons: 0.0,
        buttons: buttons.into_any(),
        edges: Empty::new().style(|s| s.hide()).into_any(),
    });
    Stack::new().children(window).style(|s| s.size_full())
}

fn rgb(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_rgb8(r, g, b)
}

fn icons() -> Icons {
    macro_rules! icon {
        ($name:literal) => {
            include_str!(concat!("../../../icons/codicons/", $name, ".svg")).into()
        };
    }
    Icons {
        sidebar: icon!("layout-sidebar-left"),
        sidebar_folded: icon!("layout-sidebar-left-off"),
        overview: icon!("home"),
        pull_requests: icon!("git-pull-request"),
        reviews: icon!("code-review"),
    }
}

fn dark() -> Look {
    Look {
        text: rgb(0xABB2BF),
        dim: rgb(0x5C6370),
        icon: rgb(0xABB2BF),
        frame: rgb(0x21252B),
        page: rgb(0x282C34),
        line: rgb(0x000000),
        chosen: rgb(0x2C313A),
        hovered: rgb(0x343A45),
        pressed: rgb(0x5C6370),
        focus: rgb(0xCCCCCC),
        dragged: rgb(0x528BFF),
        tip: rgb(0x21252B),
        tip_text: rgb(0xABB2BF),
        font_family: None,
        icons: icons(),
    }
}

fn light() -> Look {
    Look {
        text: rgb(0x383A42),
        dim: rgb(0xA0A1A7),
        icon: rgb(0x383A42),
        frame: rgb(0xEAEAEB),
        page: rgb(0xFAFAFA),
        line: rgb(0xB4B4B4),
        chosen: rgb(0xDBDBDC),
        hovered: rgb(0xCBCBCB),
        pressed: rgb(0xA0A1A7),
        focus: rgb(0x000000),
        dragged: rgb(0x526FFF),
        tip: rgb(0xEAEAEB),
        tip_text: rgb(0x383A42),
        font_family: None,
        icons: icons(),
    }
}

//! Opens the window without Lapce. The button at the right changes between dark and light.
//!
//! With `--pictures <folder>` it opens none, and writes pictures of it to that folder instead.

use std::{
    fs,
    path::{Path, PathBuf},
    pin::pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    thread,
};

use floem::{
    AnyView, Application, IntoView, ParentView,
    headless::HeadlessHarness,
    peniko::Color,
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate},
    views::{Button, Decorators, Empty, Stack},
    window::WindowConfig,
};
use lapce_agents::{AgentsView, Given, Icons, Look, Sidebar};

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--pictures") {
        let folder = args.next().expect("the folder for the pictures");
        return write_pictures(&PathBuf::from(folder));
    }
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
    let look = Memo::new(move |_| match is_light.get() {
        true => light(),
        false => dark(),
    });
    window(look, Sidebar::default(), buttons.into_any())
}

fn window(look: Memo<Look>, sidebar: Sidebar, buttons: AnyView) -> impl IntoView {
    let window = AgentsView::new(Given {
        look,
        sidebar,
        keep_sidebar: Rc::new(|_| {}),
        system_buttons: 0.0,
        buttons,
        edges: Empty::new().style(|s| s.hide()).into_any(),
    });
    Stack::new().children(window).style(|s| s.size_full())
}

fn write_pictures(folder: &Path) {
    fs::create_dir_all(folder).expect("the folder is made");
    let usual = Sidebar::default();
    let folded = Sidebar {
        is_folded: true,
        ..usual
    };
    let wide = |width| Sidebar { width, ..usual };
    let first = (1280.0, 800.0);
    for (name, look, sidebar, size) in [
        ("dark", dark(), usual, first),
        ("light", light(), usual, first),
        ("dark-folded", dark(), folded, first),
        ("light-folded", light(), folded, first),
        ("dark-sidebar-220", dark(), wide(Sidebar::NARROWEST), first),
        ("dark-sidebar-480", dark(), wide(Sidebar::WIDEST), first),
        ("dark-narrow-window", dark(), usual, (520.0, 800.0)),
    ] {
        let path = folder.join(name).with_extension("png");
        write_picture(&path, look, sidebar, size);
        println!("{}", path.display());
    }
}

/// With two pixels to a point.
fn write_picture(path: &Path, look: Look, sidebar: Sidebar, size: (f64, f64)) {
    let mut harness = HeadlessHarness::open(
        |_| {
            let look = Memo::new(move |_| look.clone());
            window(look, sidebar, Empty::new().into_any())
        },
        size,
    );
    harness.set_scale(2.0);
    harness.settle().expect("it comes to rest");
    // Only another thread can ask for it.
    let (handle, id) = (harness.automation_handle(), harness.window_id());
    let asked = thread::spawn(move || {
        let mut picture = pin!(handle.screenshot(id));
        loop {
            let mut cx = Context::from_waker(Waker::noop());
            match picture.as_mut().poll(&mut cx) {
                Poll::Ready(picture) => return picture,
                Poll::Pending => thread::yield_now(),
            }
        }
    });
    while !asked.is_finished() {
        harness.serve_automation();
    }
    let picture = asked.join().expect("it is asked for");
    let picture = picture.expect("the window is drawn");
    let file = fs::File::create(path).expect("the picture is made");
    let mut png = png::Encoder::new(file, picture.width, picture.height);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let mut png = png.write_header().expect("the picture is written");
    png.write_image_data(&picture.data)
        .expect("the picture is written");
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

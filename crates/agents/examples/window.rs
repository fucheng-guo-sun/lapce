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
    time::Duration,
};

use floem::{
    Application, IntoView, ParentView,
    headless::HeadlessHarness,
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate},
    ui_events::keyboard::{Code, Key, Modifiers, NamedKey},
    views::{Button, Decorators, Empty, Stack},
    window::WindowConfig,
};
use lapce_agents::{AgentsView, Bar, Colors, Given, Look, Sidebar};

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
    let change = Button::new()
        .children("Dark / Light")
        .on_click(move |_| is_light.update(|is_light| *is_light = !*is_light))
        .style(|s| s.absolute().inset_right(12.0).inset_top(10.0).z_index(4));
    let look = Memo::new(move |_| look(is_light.get()));
    let window = window(look, Sidebar::default(), System::Mac);
    Stack::new()
        .children((window, change))
        .style(|s| s.size_full())
}

/// What the system has of the title bar.
#[derive(Clone, Copy)]
enum System {
    Mac,
    Other,
}

fn look(is_light: bool) -> Look {
    Look {
        colors: match is_light {
            true => Colors::LIGHT,
            false => Colors::DARK,
        },
        font_family: None,
        zoom: 1.0,
    }
}

fn window(look: Memo<Look>, sidebar: Sidebar, system: System) -> impl IntoView {
    let window = AgentsView::new(Given {
        look,
        sidebar,
        keep_sidebar: Rc::new(|_| {}),
        bar: match system {
            System::Mac => Bar::Mac {
                is_full_screen: Memo::new(|_| false),
            },
            System::Other => Bar::Logo { has_buttons: true },
        },
        edges: Empty::new().style(|s| s.hide()).into_any(),
    });
    Stack::new().children(window).style(|s| s.size_full())
}

/// The middle of the first row, from the top.
const ROWS: f64 = 72.0;

/// What is done in the window before its picture.
type Does = fn(&mut HeadlessHarness);

fn write_pictures(folder: &Path) {
    fs::create_dir_all(folder).expect("the folder is made");
    let usual = Sidebar::default();
    let folded = Sidebar {
        is_folded: true,
        ..usual
    };
    let first = (1280.0, 800.0);
    let rests: Does = |_| {};
    for (name, sidebar, system, size, does) in [
        ("overview", usual, System::Mac, first, rests),
        ("prs", usual, System::Mac, first, |h| press_row(h, 1.0)),
        ("rev", usual, System::Mac, first, |h| press_row(h, 2.0)),
        ("folded", folded, System::Mac, first, rests),
        ("linux", usual, System::Other, first, rests),
        ("narrow", usual, System::Mac, (520.0, 800.0), rests),
    ]
        as [(&str, Sidebar, System, (f64, f64), Does); 6]
    {
        for (theme, is_light) in [("dark", false), ("light", true)] {
            let path = folder.join(format!("{name}-{theme}.png"));
            write_picture(&path, look(is_light), sidebar, system, size, does);
        }
    }
    for (name, does) in [
        ("focus-fold", |h| press_tab(h, 1)),
        ("focus-row", |h| press_tab(h, 2)),
        ("focus-line", |h| press_tab(h, 3)),
        ("tip", |h| {
            h.pointer_move(100.0, 24.0);
            h.advance_clock(Duration::from_millis(500));
        }),
    ] as [(&str, Does); 4]
    {
        let path = folder.join(format!("{name}-dark.png"));
        write_picture(&path, look(false), usual, System::Mac, first, does);
    }
}

fn press_row(harness: &mut HeadlessHarness, row: f64) {
    harness.click(100.0, ROWS + 32.0 * row);
    // Away from the row.
    harness.pointer_move(700.0, 700.0);
}

fn press_tab(harness: &mut HeadlessHarness, times: usize) {
    for _ in 0..times {
        let tab = Key::Named(NamedKey::Tab);
        harness.key_press(tab, Code::Tab, Modifiers::empty());
        harness.settle().expect("it comes to rest");
    }
}

/// With two pixels to a point.
fn write_picture(
    path: &Path,
    look: Look,
    sidebar: Sidebar,
    system: System,
    size: (f64, f64),
    does: Does,
) {
    let mut harness = HeadlessHarness::open(
        |_| {
            let look = Memo::new(move |_| look.clone());
            window(look, sidebar, system)
        },
        size,
    );
    harness.set_scale(2.0);
    harness.settle().expect("it comes to rest");
    does(&mut harness);
    for _ in 0..3 {
        harness.settle().expect("it comes to rest");
        // What comes and goes slowly is there.
        harness.advance_clock(Duration::from_millis(300));
    }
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

//! The window for work with coding agents: when it is there, what is kept of it, and what Lapce does
//! beside it. What is in it has its tests in `crates/agents`.

use std::path::PathBuf;

use floem::{
    menu::items::MenuItemKind,
    reactive::{SignalGet, SignalWith},
    window::WindowId,
};
use lapce_app::{
    app::AppCommand,
    test_support::{asked_in_front, wait_until_stored},
};
use winit::{dpi::PhysicalSize, event::WindowEvent};

#[cfg(target_os = "macos")]
use crate::no_folder::change_keymaps;
use crate::{
    driver::{Lapce, find_node, has_node, nodes},
    no_folder::{new_window, type_in_new, unsaved},
    quit::{KEPT, assert_question, ended},
    tests::{open_confirmed, two_files, type_unsaved},
};

const COMMAND: &str = "Open Agents Window (Experimental)";

fn agents(lapce: &Lapce) -> Option<WindowId> {
    lapce.with_app(|app| app.agents.window())
}

fn editor_windows(lapce: &Lapce) -> Vec<WindowId> {
    lapce.with_app(|app| {
        app.windows
            .with_untracked(|all| all.keys().copied().collect())
    })
}

/// Opens it with the command, and sends the next keys and presses to it.
fn open(lapce: &mut Lapce) -> WindowId {
    lapce.settle();
    lapce.run_command(COMMAND);
    lapce.wait_until_app("the window opens", |lapce| agents(lapce).is_some());
    lapce.settle();
    go_to(lapce)
}

/// Sends the next keys and presses to it.
fn go_to(lapce: &mut Lapce) -> WindowId {
    let window = agents(lapce).expect("the Agents window");
    lapce.switch_to_window(window.into_raw() as u64);
    window
}

fn go_to_an_editor(lapce: &mut Lapce) -> WindowId {
    let window = editor_windows(lapce)[0];
    lapce.switch_to_window(window.into_raw() as u64);
    window
}

fn send(lapce: &mut Lapce, window: WindowId, event: WindowEvent) {
    lapce.with_headless(move |lapce| lapce.app.send_window_event(window, event));
    if !ended(lapce) {
        lapce.settle();
    }
}

/// Gives `window` the keys, or a window of another program.
fn give_keys(lapce: &mut Lapce, window: Option<WindowId>) {
    let all = lapce.with_headless(|lapce| lapce.app.windows());
    for other in all.into_iter().filter(|other| Some(*other) != window) {
        send(lapce, other, WindowEvent::Focused(false));
    }
    if let Some(window) = window {
        send(lapce, window, WindowEvent::Focused(true));
    }
}

/// Closes it, and goes to a window that is left.
fn close(lapce: &mut Lapce, window: WindowId) {
    lapce.with_headless(move |lapce| {
        lapce
            .app
            .send_window_event(window, WindowEvent::CloseRequested)
    });
    if ended(lapce) {
        return;
    }
    let left = lapce.with_headless(|lapce| lapce.app.windows());
    assert!(!left.contains(&window));
    if let Some(window) = left.first() {
        lapce.switch_to_window(window.into_raw() as u64);
        lapce.settle();
    }
}

fn kept_files(lapce: &Lapce) -> Vec<String> {
    wait_until_stored();
    let files = std::fs::read_dir(db(lapce)).unwrap();
    let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<_> = names.collect();
    names.sort();
    names
}

fn db(lapce: &Lapce) -> PathBuf {
    lapce.fixture.profile().join("config").join("db")
}

/// The end of a Lapce.
#[derive(Clone, Copy, Debug)]
enum End {
    /// The system or a person ends it.
    Quit,
    /// The process is gone with no word.
    Crash,
}

/// The next start, on the folder or with the windows that Lapce had.
fn start_again(lapce: Lapce, end: End, has_path: bool) -> Lapce {
    let fixture = lapce.fixture.clone();
    let file = db(&lapce).join("agents_window");
    wait_until_stored();
    let as_it_was = std::fs::read(&file);
    match end {
        End::Quit => lapce.with_app(|app| app.will_terminate()),
        End::Crash => {}
    }
    drop(lapce);
    // The headless Lapce closes its windows as it is dropped.
    if let (End::Crash, Ok(kept)) = (end, as_it_was) {
        std::fs::write(&file, kept).unwrap();
    }
    let mut lapce = Lapce::start(match has_path {
        true => fixture.opens(""),
        false => fixture.opens_the_last_windows(),
    });
    lapce.settle();
    lapce
}

pub fn without_the_agents_window_nothing_is_kept_of_it() {
    let mut lapce = Lapce::start(two_files());
    lapce.settle();
    assert_eq!(lapce.windows().len(), 1);
    let before = kept_files(&lapce);
    assert!(before.iter().any(|name| name == "review_tree"));
    let mut lapce = start_again(lapce, End::Quit, false);
    assert_eq!(lapce.windows().len(), 1);
    assert_eq!(agents(&lapce), None);
    let after = kept_files(&lapce);
    let of_it = |name: &&String| name.contains("agents");
    assert_eq!(before.iter().chain(&after).find(of_it), None);

    open(&mut lapce);
    assert_eq!(kept_files(&lapce).iter().filter(of_it).count(), 1);
}

pub fn the_agents_window_is_there_again_at_the_next_start() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    for end in [End::Quit, End::Crash, End::Quit] {
        lapce = start_again(lapce, end, false);
        assert!(agents(&lapce).is_some(), "after {end:?}");
        assert_eq!(editor_windows(&lapce).len(), 1);
    }
}

pub fn a_start_with_a_folder_leaves_the_agents_window_for_the_next() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    for end in [End::Quit, End::Crash] {
        lapce = start_again(lapce, End::Quit, true);
        assert_eq!(agents(&lapce), None);
        lapce = start_again(lapce, end, false);
        assert!(agents(&lapce).is_some(), "after {end:?}");
    }
}

pub fn the_agents_window_that_was_closed_stays_closed() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    let before = editor_windows(&lapce);
    close(&mut lapce, window);
    assert_eq!(agents(&lapce), None);
    assert_eq!(editor_windows(&lapce), before);
    assert!(!ended(&lapce));
    let mut lapce = start_again(lapce, End::Quit, false);
    assert_eq!(agents(&lapce), None);

    lapce.settle();
    go_to_an_editor(&mut lapce);
    assert_ne!(open(&mut lapce), window, "it opens again");
}

pub fn the_command_opens_one_agents_window_and_brings_it_in_front() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    let editor = go_to_an_editor(&mut lapce);
    give_keys(&mut lapce, Some(editor));
    lapce.run_command(COMMAND);
    lapce.settle();
    assert_eq!(lapce.windows().len(), 2);
    assert_eq!(agents(&lapce), Some(window));
    assert_eq!(asked_in_front(), Some(window));
}

pub fn the_agents_window_stays_as_the_last_editor_window_closes() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    let editor = editor_windows(&lapce)[0];
    close(&mut lapce, editor);
    assert!(!ended(&lapce));
    assert_eq!(editor_windows(&lapce), []);
    assert!(agents(&lapce).is_some());
    let lapce = start_again(lapce, End::Quit, false);
    assert!(agents(&lapce).is_some());
    let folder = lapce.with_app(|app| {
        let tab = app.active_window_tab().expect("the editor window");
        tab.workspace.path.clone()
    });
    let workspace = lapce.fixture.workspace().canonicalize().unwrap();
    assert_eq!(folder.unwrap().canonicalize().unwrap(), workspace);
}

/// Where its close ends Lapce, it comes back as any last window does.
pub fn the_agents_window_closed_last_comes_back_if_that_ends_lapce() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    let editor = editor_windows(&lapce)[0];
    close(&mut lapce, editor);
    close(&mut lapce, window);
    let ends = !cfg!(target_os = "macos");
    assert_eq!(ended(&lapce), ends);
    // Nothing is left to be told of the end.
    let lapce = start_again(lapce, End::Crash, false);
    assert_eq!(agents(&lapce).is_some(), ends);
    assert_eq!(editor_windows(&lapce).len(), 1);
}

fn sidebar(lapce: &mut Lapce) -> Option<f64> {
    let outline = lapce.snapshot();
    let list = find_node(&outline, "ListBox \"Pages\"")?;
    // The line at its right is one of its points.
    crate::driver::bounds(list).map(|(_, _, width, _)| width + 1.0)
}

pub fn the_agents_window_keeps_its_place_and_its_sidebar() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    assert_eq!(picture(&mut lapce).size, (1280, 800));
    send(
        &mut lapce,
        window,
        WindowEvent::SurfaceResized(PhysicalSize::new(1000, 700)),
    );
    send(&mut lapce, window, WindowEvent::Moved((60, 90).into()));
    lapce.pointer_down("primary", 304.0, 300.0);
    lapce.pointer_up("primary", 404.0, 300.0);
    lapce.settle();
    assert_eq!(sidebar(&mut lapce), Some(404.0));

    let mut lapce = start_again(lapce, End::Quit, false);
    go_to(&mut lapce);
    assert_eq!(picture(&mut lapce).size, (1000, 700));
    assert_eq!(sidebar(&mut lapce), Some(404.0));
    lapce.click_node("Button \"Hide Sidebar\"");
    lapce.settle();
    wait_until_stored();
    let file = std::fs::read(db(&lapce).join("agents_window")).unwrap();
    let kept: serde_json::Value = serde_json::from_slice(&file).unwrap();
    assert_eq!(kept["pos"], serde_json::json!({ "x": 60.0, "y": 90.0 }));

    let mut lapce = start_again(lapce, End::Crash, false);
    go_to(&mut lapce);
    assert_eq!(sidebar(&mut lapce), None);
    lapce.click_node("Button \"Show Sidebar\"");
    lapce.settle();
    assert_eq!(sidebar(&mut lapce), Some(404.0));
}

/// Quits by the key that the keymap has for it.
fn quit_by_key(lapce: &mut Lapce) {
    lapce.press_key_closing_window("F8", &[]);
    if !ended(lapce) {
        lapce.settle();
    }
}

fn with_keys(keys: &[(&str, &str)]) -> String {
    let all = keys.iter().map(|(key, command)| {
        format!("[[keymaps]]\nkey = \"{key}\"\ncommand = \"{command}\"\n")
    });
    all.collect()
}

pub fn a_quit_from_the_agents_window_asks_in_the_editor_window() {
    let keys = with_keys(&[("F8", "quit")]);
    let mut lapce = Lapce::start(two_files().keymaps(&keys));
    open_confirmed(&mut lapce, "a.txt");
    type_unsaved(&mut lapce, "MINE ");
    let editor = editor_windows(&lapce)[0];
    give_keys(&mut lapce, Some(editor));
    let window = open(&mut lapce);
    give_keys(&mut lapce, Some(window));
    assert_ne!(asked_in_front(), Some(editor));
    quit_by_key(&mut lapce);
    assert_question(&lapce, "a.txt", KEPT);
    assert_eq!(asked_in_front(), Some(editor));
    assert!(!ended(&lapce));
}

/// What has the keys there is not taken from a person, as before.
pub fn no_editor_window_takes_the_front_from_another_program() {
    let mut lapce = Lapce::start(two_files());
    open_confirmed(&mut lapce, "a.txt");
    type_unsaved(&mut lapce, "MINE ");
    let editor = editor_windows(&lapce)[0];
    give_keys(&mut lapce, Some(editor));
    let window = open(&mut lapce);
    // So that it is the last one that was asked.
    lapce.with_app(|app| app.run_app_command(AppCommand::OpenAgentsWindow));
    give_keys(&mut lapce, Some(window));
    give_keys(&mut lapce, None);
    lapce.with_app(|app| app.run_app_command(AppCommand::Quit));
    lapce.settle();
    assert_question(&lapce, "a.txt", KEPT);
    assert_eq!(asked_in_front(), Some(window));
}

pub fn without_an_editor_window_what_opens_gets_one() {
    let keys = with_keys(&[("F8", "quit"), ("F9", "new_window")]);
    let mut lapce = Lapce::start(two_files().keymaps(&keys));
    open(&mut lapce);
    let close_editors = |lapce: &mut Lapce| {
        for editor in editor_windows(lapce) {
            close(lapce, editor);
        }
        assert_eq!(editor_windows(lapce), []);
        go_to(lapce);
    };
    let opened = |lapce: &mut Lapce, what: &str| {
        lapce.wait_until_app(what, |lapce| editor_windows(lapce).len() == 1);
        lapce.settle();
        assert!(agents(lapce).is_some());
    };
    close_editors(&mut lapce);
    lapce.press_key("F9", &[]);
    opened(&mut lapce, "New Window opens one");

    close_editors(&mut lapce);
    lapce.with_app(|app| {
        app.open_paths_of_another_start(Vec::new());
    });
    opened(&mut lapce, "a second start opens one");

    close_editors(&mut lapce);
    let file = lapce.fixture.workspace().join("a.txt");
    lapce.with_headless(move |lapce| lapce.app.open_files([file]));
    opened(&mut lapce, "a file that the system opens gets one");

    close_editors(&mut lapce);
    quit_by_key(&mut lapce);
    assert!(ended(&lapce));
}

pub fn text_without_a_folder_waits_beside_the_agents_window() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    let first = editor_windows(&lapce)[0];
    new_window(&mut lapce);
    type_in_new(&mut lapce, None, "mine");
    close(&mut lapce, first);
    let last = editor_windows(&lapce)[0];
    close(&mut lapce, last);
    assert_eq!(editor_windows(&lapce), []);
    new_window(&mut lapce);
    let text = ("Untitled-1".to_string(), "mine".to_string());
    assert_eq!(unsaved(&lapce), [[text]]);
}

pub fn text_in_a_folder_waits_beside_the_agents_window() {
    let mut lapce = Lapce::start(two_files());
    open_confirmed(&mut lapce, "a.txt");
    type_unsaved(&mut lapce, "MINE ");
    open(&mut lapce);
    let editor = editor_windows(&lapce)[0];
    close(&mut lapce, editor);
    let mut lapce = start_again(lapce, End::Quit, false);
    lapce.wait_until_app("the text is there", |lapce| {
        lapce.document_text("a.txt").as_deref() == Some("MINE alpha\n")
    });
    assert!(agents(&lapce).is_some());
}

/// The rows as a screen reader has them, and the title of the page.
fn shown(lapce: &mut Lapce) -> (Vec<String>, String) {
    let outline = lapce.snapshot();
    let rows = nodes(&outline).filter(|node| node.starts_with("ListBoxOption"));
    let rows = rows.map(|row| row.split(" #").next().unwrap().to_string());
    let title = find_node(&outline, "Heading").expect("a title");
    let title = title.split('"').nth(1).unwrap().to_string();
    (rows.collect(), title)
}

pub fn a_row_of_the_agents_window_is_chosen_by_a_press_and_by_the_keys() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    let expected = |chosen: &str| {
        let rows = ["Overview", "Pull Requests", "Reviews"].map(|name| {
            let is_chosen = name == chosen;
            format!(
                "ListBoxOption \"{name}\"{}",
                if is_chosen { " selected" } else { "" }
            )
        });
        (rows.to_vec(), chosen.to_string())
    };
    assert_eq!(shown(&mut lapce), expected("Overview"));
    lapce.click_node("ListBoxOption \"Reviews\"");
    lapce.settle();
    assert_eq!(shown(&mut lapce), expected("Reviews"));
    lapce.press_key("ArrowUp", &[]);
    lapce.settle();
    assert_eq!(shown(&mut lapce), expected("Pull Requests"));
    assert!(has_node(
        &lapce.snapshot(),
        "Label value=\"No pull requests yet\""
    ));
}

struct Picture {
    size: (u32, u32),
    /// The ground of the page.
    ground: [u8; 3],
}

fn picture(lapce: &mut Lapce) -> Picture {
    let path = lapce.fixture.profile().join("picture.png");
    lapce.save_screenshot(&path);
    let decoder = png::Decoder::new(std::fs::File::open(&path).unwrap());
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).unwrap();
    let (bytes, width) = (info.color_type.samples(), info.width as usize);
    let at = ((info.height as usize - 20) * width - 20) * bytes;
    Picture {
        size: (info.width, info.height),
        ground: [data[at], data[at + 1], data[at + 2]],
    }
}

pub fn a_change_of_theme_zoom_and_keymap_reaches_the_agents_window() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    let dark = picture(&mut lapce).ground;
    lapce.with_app(|app| {
        let config = lapce_core::directory::Directory::config_directory().unwrap();
        let settings = config.join("settings.toml");
        let text = std::fs::read_to_string(&settings).unwrap();
        let theme = "[core]\ncolor-theme = \"Lapce Light\"\n";
        std::fs::write(&settings, format!("{text}\n{theme}")).unwrap();
        let keys = with_keys(&[("F7", "zoom_in"), ("F6", "close_window")]);
        std::fs::write(config.join("keymaps.toml"), keys).unwrap();
        app.reload_config();
    });
    lapce.settle();
    let light = picture(&mut lapce).ground;
    assert!(dark[0] < 100 && light[0] > 200, "{dark:?} {light:?}");

    lapce.press_key("F7", &[]);
    lapce.settle();
    assert_eq!(lapce.with_app(|app| app.window_scale.get_untracked()), 1.1);
    // It has the points that the zoom leaves it.
    let (.., width, height) = lapce.node_bounds("Window");
    assert_eq!((width.round(), height.round()), (1164.0, 727.0));

    lapce.press_key_closing_window("F6", &[]);
    lapce.wait_until_app("the key closes it", |lapce| agents(lapce).is_none());
}

pub fn a_narrow_agents_window_keeps_320_for_the_page() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    for (width, left) in [(560, 240.0), (300, 0.0), (1280, 304.0)] {
        let size = PhysicalSize::new(width, 600);
        send(&mut lapce, window, WindowEvent::SurfaceResized(size));
        let (x0, ..) = lapce.node_bounds("Heading");
        assert_eq!(x0 - 28.0, left, "{width} wide");
    }
}

#[cfg(target_os = "macos")]
pub fn cmd_w_closes_the_agents_window() {
    let mut lapce = Lapce::start(two_files());
    open(&mut lapce);
    lapce.press_key_closing_window("w", &["meta"]);
    lapce.wait_until_app("it closes", |lapce| agents(lapce).is_none());
    assert_eq!(editor_windows(&lapce).len(), 1);

    go_to_an_editor(&mut lapce);
    open(&mut lapce);
    change_keymaps(&lapce, with_keys(&[("Meta+w", "zoom_in")]));
    lapce.settle();
    lapce.press_key("w", &["meta"]);
    lapce.settle();
    assert!(agents(&lapce).is_some());
    assert_eq!(lapce.with_app(|app| app.window_scale.get_untracked()), 1.1);
}

/// The entries of the menu bar with a window in front, or with none.
#[cfg(target_os = "macos")]
fn menu_bar(lapce: &Lapce, window: Option<WindowId>) -> Vec<String> {
    lapce.with_headless(move |lapce| {
        let menu = match window {
            Some(window) => lapce.app.window_menu(window),
            None => lapce.app.app_menu(),
        };
        let items = menu.expect("a menu").items().into_iter();
        let items = items.flat_map(|item| match item {
            MenuItemKind::Submenu(menu) => menu.items(),
            _ => Vec::new(),
        });
        let names = items.filter_map(|item| match item {
            MenuItemKind::MenuItem(item) => Some(item.text()),
            _ => None,
        });
        names.collect()
    })
}

#[cfg(target_os = "macos")]
pub fn the_menu_bar_of_the_agents_window_closes_it() {
    let mut lapce = Lapce::start(two_files());
    let window = open(&mut lapce);
    let mut expected = menu_bar(&lapce, None);
    expected.push("Close Window".to_string());
    assert_eq!(menu_bar(&lapce, Some(window)), expected);
    lapce.with_headless(move |lapce| {
        let menu = lapce.app.window_menu(window).unwrap();
        let items = menu.items().into_iter().flat_map(|item| match item {
            MenuItemKind::Submenu(menu) => menu.items(),
            _ => Vec::new(),
        });
        let mut items = items.filter_map(|item| match item {
            MenuItemKind::MenuItem(item) => Some((item.text(), item.id().clone())),
            _ => None,
        });
        let close = items.find(|(name, _)| name == "Close Window").unwrap();
        lapce.app.choose_menu_item(&close.1);
    });
    lapce.wait_until_app("it closes", |lapce| agents(lapce).is_none());
    assert_eq!(editor_windows(&lapce).len(), 1);
}

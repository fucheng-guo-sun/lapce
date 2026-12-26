//! Text that is wrapped to the width of its editor.

use floem::{
    kurbo::Vec2,
    reactive::{SignalGet, SignalUpdate},
};
use lapce_app::{editor::EditorData, window_tab::WindowTabData};

use crate::{
    driver::{Fixture, Lapce, bounds, nodes},
    tests::{open_confirmed, read_first_tab, resized_window_layout},
};

const WRAPPED: &str = "[editor]\nwrap-style = \"editor-width\"\n";

fn in_editor<T: Send + 'static>(
    lapce: &Lapce,
    read: impl FnOnce(&EditorData) -> T + Send + 'static,
) -> T {
    read_first_tab(lapce, |tab: &WindowTabData| {
        read(&tab.main_split.active_editor.get_untracked().unwrap())
    })
}

pub fn wrapped_text_does_not_scroll_sideways() {
    let word = "word ".repeat(80);
    let text = format!("{word}\n{}\nshort\n", "x".repeat(400));
    let mut lapce =
        Lapce::start(Fixture::new().file("a.txt", &text).settings(WRAPPED));
    open_confirmed(&mut lapce, "a.txt");
    let left = |lapce: &Lapce| in_editor(lapce, |e| e.viewport().get_untracked().x0);
    for width in (900..960).step_by(7).chain([700, 1200]) {
        resized_window_layout(&mut lapce, width, 700);
        let before = left(&lapce);
        in_editor(&lapce, |editor| {
            editor.scroll_to().set(Some(Vec2::new(1000.0, 0.0)));
        });
        lapce.settle();
        assert_eq!(left(&lapce), before, "{width} wide");
    }
    // The spaces at a row's end hang past the edge, and the caret stays at it.
    lapce.focus_editor();
    lapce.press_key("End", &[]);
    lapce.type_text(&" ".repeat(200));
    lapce.settle();
    in_editor(&lapce, |editor| {
        let view = editor.viewport().get_untracked();
        let caret = caret_x(editor);
        assert_eq!(view.x0, -1.0, "not scrolled");
        // The text begins a pixel right of the view's edge, and ends as far beyond the other.
        let is_in_view = caret > 0.0 && caret <= view.x1 + 1.01;
        assert!(is_in_view, "{caret} in {view:?}");
    });
}

fn caret_x(editor: &EditorData) -> f64 {
    let cursor = editor.cursor().get_untracked();
    let (above, _) = editor
        .editor
        .points_of_offset(cursor.offset(), cursor.affinity());
    above.x
}

/// The commit message's editor has a place of its own, with room around it.
pub fn a_wrapped_commit_message_stays_in_its_box() {
    let fixture = Fixture::new().file("a.txt", "alpha\n").settings(WRAPPED);
    let mut lapce = Lapce::start(fixture);
    lapce.open_source_control();
    lapce.settle();
    let the_box = |lapce: &mut Lapce| {
        let outline = lapce.snapshot();
        let of_message = |node: &&str| node.starts_with("MultilineTextInput");
        nodes(&outline).find(of_message).and_then(bounds).unwrap()
    };
    let (x, y, w, h) = the_box(&mut lapce);
    lapce.click_at(x + w / 2.0, y + h / 2.0);
    lapce.settle();
    // One long word fills its row to the last letter that has room.
    for letters in 1..90 {
        lapce.type_text("m");
        lapce.settle();
        let (caret, wraps_at, shown) = read_first_tab(&lapce, |tab| {
            let editor = &tab.source_control.editor;
            let view = editor.viewport().get_untracked();
            (caret_x(editor), view.width(), view.x0)
        });
        let (_, _, width, _) = the_box(&mut lapce);
        let what = format!(
            "{letters} letters: caret at {caret}, rows of {wraps_at}, {width} wide"
        );
        assert!((wraps_at - width).abs() < 1.0, "{what}");
        assert!(caret > 0.0 && caret <= width, "{what}");
        assert_eq!(shown, 0.0, "{what}, scrolled");
    }
    let rows = read_first_tab(&lapce, |tab| tab.source_control.editor.drawn_rows());
    assert!(rows > 2, "the message is wrapped");
}

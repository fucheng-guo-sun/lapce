use floem::{
    IntoView, ParentView, View,
    event::listener,
    reactive::{Effect, RwSignal, SignalGet, SignalUpdate, SignalWith},
    unit::TextBoxEdge,
    views::{Decorators, Stack},
};
use floem_store::Store;

use crate::{
    Given, Page, Shown, page::PageView, sidebar::SidebarView, tip::TipState,
    title_bar::TitleBar,
};

pub struct AgentsView {
    given: Given,
}

impl AgentsView {
    pub fn new(given: Given) -> Self {
        Self { given }
    }
}

impl IntoView for AgentsView {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Given {
            look,
            sidebar,
            keep_sidebar,
            bar,
            edges,
        } = self.given;
        let shown = Store::new(Shown {
            page: Page::default(),
            sidebar,
        });
        Effect::new(move |_| keep_sidebar(shown.sidebar().get()));
        let room = RwSignal::new(f64::INFINITY);
        let body = Stack::new()
            .children((
                SidebarView::new(shown, room, look),
                PageView::new(shown, look),
            ))
            .on_event_cont(listener::LayoutChanged, move |_, layout| {
                room.set(layout.new_box.width());
            })
            .style(|s| {
                s.flex_grow(1.0f32)
                    .flex_basis(0.0)
                    .min_height(0.0)
                    .width_full()
            });
        let bar = TitleBar::new(shown, bar, TipState::new(), look);
        let tip = bar.tip();
        let view = Stack::new().children((bar, body, tip, edges));
        // For the keys that are for no view in it.
        view.id().request_focus();
        view.style(move |s| {
            look.with(|look| {
                s.flex_col()
                    .size_full()
                    .focusable()
                    .font_size(14.0)
                    .text_center_edge(TextBoxEdge::Cap)
                    .color(look.colors.text)
                    .background(look.colors.page)
                    .apply_opt(look.font_family.clone(), |s, font| {
                        s.font_family(font)
                    })
            })
        })
        .debug_name("Agents Window")
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc, time::Duration};

    use floem::{
        ViewId,
        accessibility::tree_update,
        accesskit::{Node, Role},
        headless::HeadlessHarness,
        kurbo::Rect,
        paint::PaintEntry,
        peniko::{Brush, Color},
        reactive::Memo,
        ui_events::keyboard::{Code, Key, Modifiers, NamedKey},
        views::Empty,
    };

    use super::*;
    use crate::{Bar, Colors, Look, Sidebar};

    /// Each colour is its own, from `first` on.
    fn look(first: u8) -> Look {
        let color = |at: u8| Color::from_rgb8(first + at, 0, 0);
        Look {
            colors: Colors {
                frame: color(FRAME),
                page: color(PAGE),
                line: color(LINE),
                text: color(TEXT),
                dim: color(DIM),
                chosen: color(CHOSEN),
                tile: color(TILE),
                focus: color(FOCUS),
                focus_soft: color(SOFT),
                tip: color(TIP),
                tip_text: color(TIP_TEXT),
                logo: color(LOGO),
                close: color(CLOSE),
                close_icon: color(CLOSE_ICON),
            },
            font_family: None,
            zoom: 1.0,
        }
    }

    const FRAME: u8 = 1;
    const PAGE: u8 = 2;
    const LINE: u8 = 3;
    const TEXT: u8 = 4;
    const DIM: u8 = 5;
    const CHOSEN: u8 = 6;
    const TILE: u8 = 7;
    const FOCUS: u8 = 8;
    const SOFT: u8 = 9;
    const TIP: u8 = 10;
    const TIP_TEXT: u8 = 11;
    const LOGO: u8 = 12;
    const CLOSE: u8 = 13;
    const CLOSE_ICON: u8 = 14;

    /// What is drawn with nothing under the pointer and no ring.
    const AT_REST: [u8; 7] = [FRAME, PAGE, LINE, TEXT, DIM, CHOSEN, TILE];

    struct Opened {
        harness: HeadlessHarness,
        look: RwSignal<Look>,
        is_full_screen: RwSignal<bool>,
        kept: Rc<Cell<Sidebar>>,
    }

    fn open(width: f64, sidebar: Sidebar) -> Opened {
        open_with(width, sidebar, true)
    }

    fn open_with(width: f64, sidebar: Sidebar, is_mac: bool) -> Opened {
        let kept = Rc::new(Cell::new(sidebar));
        let look = RwSignal::new(look(0));
        let is_full_screen = RwSignal::new(false);
        let keeps = kept.clone();
        let harness = HeadlessHarness::open(
            move |_| {
                AgentsView::new(Given {
                    look: Memo::new(move |_| look.get()),
                    sidebar,
                    keep_sidebar: Rc::new(move |sidebar| keeps.set(sidebar)),
                    bar: match is_mac {
                        true => Bar::Mac {
                            is_full_screen: Memo::new(move |_| is_full_screen.get()),
                        },
                        false => Bar::Logo { has_buttons: true },
                    },
                    edges: Empty::new().style(|s| s.hide()).into_any(),
                })
            },
            (width, 800.0),
        );
        let mut opened = Opened {
            harness,
            look,
            is_full_screen,
            kept,
        };
        opened.settle();
        opened
    }

    impl Opened {
        fn settle(&mut self) {
            self.harness.settle().unwrap();
        }

        fn wait(&mut self, ms: u64) {
            self.harness.advance_clock(Duration::from_millis(ms));
            self.settle();
        }

        fn nodes(&self, role: Role) -> Vec<(Rect, Node, bool)> {
            let tree = tree_update(self.harness.root_id());
            let of_role = tree.nodes.into_iter().filter(|(_, n)| n.role() == role);
            let all = of_role.map(|(id, node)| {
                let rect = ViewId::from_accesskit_id(id).unwrap().visual_rect();
                (rect, node, id == tree.focus)
            });
            all.collect()
        }

        /// Each as a screen reader has it, "*" before the chosen one.
        fn rows(&self) -> Vec<String> {
            let rows = self.nodes(Role::ListBoxOption);
            let name = |(_, node, _): &(Rect, Node, bool)| {
                let star = match node.is_selected() {
                    Some(true) => "*",
                    _ => "",
                };
                format!("{star}{}", node.label().unwrap())
            };
            rows.iter().map(name).collect()
        }

        fn buttons(&self) -> Vec<(String, Rect)> {
            let buttons = self.nodes(Role::Button).into_iter();
            buttons
                .map(|(rect, node, _)| (node.label().unwrap().to_string(), rect))
                .collect()
        }

        fn page(&self) -> String {
            let page = &self.nodes(Role::Main)[0];
            page.1.label().unwrap().to_string()
        }

        fn page_left(&self) -> f64 {
            self.nodes(Role::Main)[0].0.x0
        }

        /// The box of a text.
        fn text(&self, text: &str) -> Option<Rect> {
            let labels = self.nodes(Role::Label).into_iter();
            let mut of_it = labels.filter(|(_, node, _)| node.value() == Some(text));
            of_it.next().map(|(rect, ..)| rect)
        }

        fn press(&mut self, key: NamedKey, code: Code) {
            self.harness
                .key_press(Key::Named(key), code, Modifiers::empty());
            self.settle();
        }

        fn drag(&mut self, from: f64, to: f64) {
            self.harness.pointer_move(from, 300.0);
            self.harness.pointer_down(from, 300.0);
            // Two moves between two layouts.
            self.harness.queue_events(true);
            self.harness.pointer_move((from + to) / 2.0, 300.0);
            self.harness.pointer_move(to, 300.0);
            self.harness.queue_events(false);
            self.harness.pointer_up(to, 300.0);
            self.settle();
        }

        fn press_fold(&mut self) {
            let button = self.buttons()[0].1.center();
            self.harness.click(button.x, button.y);
            self.settle();
        }

        fn fold(&mut self) {
            self.press_fold();
            self.wait(200);
        }

        /// Which colours are drawn, by their place in the look.
        fn colors(&mut self) -> Vec<u8> {
            let record = self.harness.paint_record();
            let brushes = record.entries().iter().filter_map(|entry| match entry {
                PaintEntry::Fill { brush, .. }
                | PaintEntry::Stroke { brush, .. }
                | PaintEntry::Glyphs { brush, .. } => Some(brush),
                PaintEntry::Svg { brush, .. } => brush.as_ref(),
                _ => None,
            });
            let mut all: Vec<_> = brushes
                .filter_map(|brush| match brush {
                    Brush::Solid(color) => Some(color.to_rgba8()),
                    _ => None,
                })
                // The ground of every window, which the view lies over.
                .filter(|color| color.a > 0 && color.r != 248)
                .map(|color| color.r)
                .collect();
            all.sort();
            all.dedup();
            all
        }
    }

    const WIDE: f64 = 1280.0;

    #[test]
    fn the_overview_is_first_and_a_press_on_a_row_shows_its_page() {
        let mut window = open(WIDE, Sidebar::default());
        assert_eq!(window.rows(), ["*Overview", "Pull requests", "Reviews"]);
        let nothing = ["No sessions yet", "No pull requests yet", "No reviews yet"];
        for (at, page) in Page::ALL.into_iter().enumerate().rev() {
            let row = window.nodes(Role::ListBoxOption)[at].0;
            window.harness.click(row.center().x, row.center().y);
            window.settle();
            assert_eq!(window.page(), page.name());
            let chosen = window.rows().iter().position(|row| row.starts_with('*'));
            assert_eq!(chosen, Some(at));
            assert!(window.text(nothing[at]).is_some(), "{page:?}");
        }
    }

    #[test]
    fn tab_goes_from_the_button_to_the_rows_and_the_line_and_around() {
        let mut window = open_with(WIDE, Sidebar::default(), false);
        let has_keys = |window: &Opened, role| window.nodes(role)[0].2;
        for role in [Role::Button, Role::ListBox, Role::Splitter, Role::Button] {
            window.press(NamedKey::Tab, Code::Tab);
            assert!(has_keys(&window, role), "{role:?}");
        }
    }

    #[test]
    fn up_and_down_choose_a_row_at_once() {
        let mut window = open(WIDE, Sidebar::default());
        for _ in 0..2 {
            window.press(NamedKey::Tab, Code::Tab);
        }
        for (key, code, page) in [
            (NamedKey::ArrowDown, Code::ArrowDown, "Pull requests"),
            (NamedKey::ArrowDown, Code::ArrowDown, "Reviews"),
            (NamedKey::ArrowDown, Code::ArrowDown, "Reviews"),
            (NamedKey::ArrowUp, Code::ArrowUp, "Pull requests"),
            (NamedKey::Home, Code::Home, "Overview"),
            (NamedKey::ArrowUp, Code::ArrowUp, "Overview"),
            (NamedKey::End, Code::End, "Reviews"),
        ] {
            window.press(key, code);
            assert_eq!(window.page(), page, "{key:?}");
        }
    }

    #[test]
    fn a_press_on_a_row_gives_the_keys_to_the_rows() {
        let mut window = open(WIDE, Sidebar::default());
        let row = window.nodes(Role::ListBoxOption)[1].0.center();
        window.harness.click(row.x, row.y);
        window.settle();
        window.press(NamedKey::ArrowDown, Code::ArrowDown);
        assert_eq!(window.page(), "Reviews");
    }

    #[test]
    fn a_ring_shows_for_the_keyboard_alone() {
        let mut window = open(WIDE, Sidebar::default());
        let row = window.nodes(Role::ListBoxOption)[0].0.center();
        window.harness.click(row.x, row.y);
        window.wait(300);
        assert_eq!(window.colors(), AT_REST, "after a press");
        // The line, the button and the rows.
        for ring in [&[FOCUS][..], &[FOCUS, SOFT], &[FOCUS]] {
            window.press(NamedKey::Tab, Code::Tab);
            window.wait(300);
            assert_eq!(window.colors(), [&AT_REST[..], ring].concat());
        }
    }

    #[test]
    fn the_layout_has_its_measures() {
        let mut window = open(WIDE, Sidebar::default());
        let rows: Vec<_> = window
            .nodes(Role::ListBoxOption)
            .iter()
            .map(|(rect, ..)| *rect)
            .collect();
        // The line at the right of the sidebar is the last of its points.
        let row =
            |at: f64| Rect::new(8.0, 56.0 + 32.0 * at, 295.0, 88.0 + 32.0 * at);
        assert_eq!(rows, [row(0.0), row(1.0), row(2.0)]);
        assert_eq!(
            window.nodes(Role::Main)[0].0,
            Rect::new(304.0, 48.0, WIDE, 800.0)
        );
        // 48 below the tile, which is on a whole point.
        let first = window.text("No sessions yet").unwrap();
        assert_eq!((first.y0, first.y1), (375.0 + 48.0, 375.0 + 68.0));
        let at = |left: f64| Rect::new(left, 8.0, left + 32.0, 40.0);
        let hide = || "Hide sidebar".to_string();
        assert_eq!(window.buttons(), [(hide(), at(84.0))]);
        window.is_full_screen.set(true);
        window.settle();
        assert_eq!(window.buttons(), [(hide(), at(8.0))]);

        let window = open_with(WIDE, Sidebar::default(), false);
        let named = |name: &str, left| (name.to_string(), at(left));
        let buttons = [
            (hide(), at(48.0)),
            named("Minimize", 1168.0),
            named("Maximize", 1204.0),
            named("Close", 1240.0),
        ];
        assert_eq!(window.buttons(), buttons);
    }

    #[test]
    fn the_line_beside_the_sidebar_is_dragged_from_220_to_480() {
        let mut window = open(WIDE, Sidebar::default());
        // It is taken a point beside its middle, and stays there under the pointer.
        for (from, to, width) in [
            (305.0, 351.0, 350.0),
            (350.0, 900.0, 480.0),
            (479.0, 30.0, 220.0),
            (220.0, 260.0, 260.0),
        ] {
            window.drag(from, to);
            assert_eq!(window.page_left(), width);
            assert_eq!(window.kept.get().width, width);
        }
        window.harness.pointer_move(700.0, 300.0);
        window.settle();
        assert_eq!(window.page_left(), 260.0, "let go");
        window.harness.double_click(260.0, 300.0);
        window.settle();
        assert_eq!(window.page_left(), 304.0);
    }

    #[test]
    fn left_and_right_move_the_line_by_16() {
        let sidebar = Sidebar {
            width: 470.0,
            is_folded: false,
        };
        let mut window = open(WIDE, sidebar);
        for _ in 0..3 {
            window.press(NamedKey::Tab, Code::Tab);
        }
        for (key, code, width) in [
            (NamedKey::ArrowRight, Code::ArrowRight, 480.0),
            (NamedKey::ArrowLeft, Code::ArrowLeft, 464.0),
            (NamedKey::ArrowLeft, Code::ArrowLeft, 448.0),
        ] {
            window.press(key, code);
            assert_eq!(window.page_left(), width, "{key:?}");
        }
    }

    #[test]
    fn the_button_folds_the_sidebar_and_brings_it_back() {
        let mut window = open(WIDE, Sidebar::default());
        let name = |window: &Opened| window.buttons()[0].0.clone();
        window.fold();
        assert_eq!(window.page_left(), 0.0);
        assert!(window.rows().is_empty());
        assert_eq!(name(&window), "Show sidebar");
        assert!(window.kept.get().is_folded);
        window.fold();
        assert_eq!(window.page_left(), 304.0);
        assert_eq!(name(&window), "Hide sidebar");
        assert_eq!(window.kept.get(), Sidebar::default());
    }

    #[test]
    fn the_sidebar_goes_out_to_the_left_as_it_is_and_comes_back_so() {
        // The second has no room for all of the sidebar.
        // It moves with each frame.
        for (width, all) in [(WIDE, 304.0), (520.0, 200.0)] {
            let mut window = open(width, Sidebar::default());
            for _ in 0..2 {
                window.press_fold();
                for _ in 0..10 {
                    window.wait(10);
                }
                assert!(
                    (window.page_left() - all / 2.0).abs() < 1.0,
                    "{}",
                    window.page_left()
                );
                let list = window.nodes(Role::ListBox)[0].1.bounds().unwrap();
                assert_eq!(list.x1 - list.x0, all - 1.0);
                window.wait(100);
            }
            assert_eq!(window.page_left(), all);
        }
    }

    #[test]
    fn a_sidebar_opens_as_it_was_kept() {
        let kept = Sidebar {
            width: 400.0,
            is_folded: true,
        };
        let mut window = open(WIDE, kept);
        assert_eq!(window.page_left(), 0.0);
        window.fold();
        assert_eq!(window.page_left(), 400.0);
    }

    #[test]
    fn a_narrow_window_keeps_320_for_the_page_and_the_width_of_the_sidebar() {
        let kept = Sidebar {
            width: 480.0,
            is_folded: false,
        };
        let mut window = open(700.0, kept);
        for (width, left) in [
            (700.0, 380.0),
            (520.0, 200.0),
            (480.0, 160.0),
            (300.0, 0.0),
            (900.0, 480.0),
        ] {
            window.harness.set_size(width, 600.0);
            window.settle();
            assert_eq!(window.page_left(), left, "{width} wide");
            assert_eq!(window.kept.get(), kept);
        }
    }

    #[test]
    fn the_tip_of_the_button_shows_after_500_ms() {
        let mut window = open(WIDE, Sidebar::default());
        window.harness.pointer_move(100.0, 24.0);
        window.settle();
        window.wait(499);
        assert_eq!(window.text("Hide sidebar"), None);
        window.wait(1);
        let tip = window.text("Hide sidebar").unwrap();
        assert_eq!((tip.y0, tip.y1), (56.0, 72.0));
        assert!((tip.center().x - 100.0).abs() < 0.5, "{tip:?}");
        window.harness.pointer_move(600.0, 300.0);
        window.settle();
        assert_eq!(window.text("Hide sidebar"), None);

        // In full screen there is no room for its left half.
        window.is_full_screen.set(true);
        window.settle();
        window.harness.pointer_move(24.0, 24.0);
        window.settle();
        window.wait(500);
        assert_eq!(window.text("Hide sidebar").unwrap().x0, 12.0);
    }

    #[test]
    fn the_button_that_closes_the_window_is_red_under_the_pointer() {
        let mut window = open_with(WIDE, Sidebar::default(), false);
        let at_rest = [&AT_REST[..], &[LOGO]].concat();
        assert_eq!(window.colors(), at_rest);
        window.harness.pointer_move(1256.0, 24.0);
        window.settle();
        window.wait(300);
        let hovered = [&at_rest[..], &[CLOSE, CLOSE_ICON]].concat();
        assert_eq!(window.colors(), hovered);
    }

    #[test]
    fn another_look_shows_at_once() {
        let mut window = open(WIDE, Sidebar::default());
        assert_eq!(window.colors(), AT_REST);
        window.look.set(look(100));
        window.settle();
        assert_eq!(window.colors(), AT_REST.map(|at| at + 100));
    }
}

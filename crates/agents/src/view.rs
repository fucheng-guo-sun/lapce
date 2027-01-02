use crate::Given;
use floem::{
    IntoView, ParentView, View,
    reactive::{Effect, SignalGet, SignalWith},
    unit::TextBoxEdge,
    views::{Decorators, Stack},
};
use floem_store::Store;

use crate::{
    Page, Shown, page::PageView, sidebar::SidebarView, title_bar::TitleBar,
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
            system_buttons,
            buttons,
            edges,
        } = self.given;
        let shown = Store::new(Shown {
            page: Page::default(),
            sidebar,
        });
        Effect::new(move |_| keep_sidebar(shown.sidebar().get()));
        let body = Stack::new()
            .children((SidebarView::new(shown, look), PageView::new(shown, look)))
            .style(|s| {
                s.flex_grow(1.0f32)
                    .flex_basis(0.0)
                    .min_height(0.0)
                    .width_full()
            });
        let view = Stack::new().children((
            TitleBar::new(shown, system_buttons, buttons, look),
            body,
            edges,
        ));
        // For the keys that are for no view in it.
        view.id().request_focus();
        view.style(move |s| {
            look.with(|look| {
                s.flex_col()
                    .size_full()
                    .focusable()
                    .text_center_edge(TextBoxEdge::Cap)
                    .color(look.text)
                    .background(look.page)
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
    use std::{cell::Cell, rc::Rc};

    use floem::{
        ViewId,
        accessibility::tree_update,
        accesskit::{Node, Role},
        headless::HeadlessHarness,
        kurbo::Rect,
        paint::PaintEntry,
        peniko::{Brush, Color},
        reactive::{Memo, RwSignal, SignalUpdate},
        ui_events::keyboard::{Code, Key, Modifiers, NamedKey},
        views::Empty,
    };

    use super::*;
    use crate::{Icons, Look, Sidebar};

    /// Each colour is its own, from `first` on.
    fn look(first: u8) -> Look {
        let svg = || {
            "<svg viewBox=\"0 0 16 16\"><path d=\"M1 1h9v9z\"/></svg>".to_string()
        };
        let color = |at: u8| Color::from_rgb8(first + at, 0, 0);
        Look {
            text: color(0),
            dim: color(1),
            icon: color(2),
            frame: color(3),
            page: color(4),
            line: color(5),
            chosen: color(6),
            hovered: color(7),
            pressed: color(8),
            focus: color(9),
            dragged: color(10),
            tip: color(11),
            tip_text: color(12),
            font_family: None,
            icons: Icons {
                sidebar: svg(),
                sidebar_folded: svg(),
                overview: svg(),
                pull_requests: svg(),
                reviews: svg(),
            },
        }
    }

    struct Opened {
        harness: HeadlessHarness,
        look: RwSignal<Look>,
        kept: Rc<Cell<Sidebar>>,
    }

    fn open(width: f64, sidebar: Sidebar) -> Opened {
        let kept = Rc::new(Cell::new(sidebar));
        let look = RwSignal::new(look(0));
        let keeps = kept.clone();
        let harness = HeadlessHarness::open(
            move |_| {
                AgentsView::new(Given {
                    look: Memo::new(move |_| look.get()),
                    sidebar,
                    keep_sidebar: Rc::new(move |sidebar| keeps.set(sidebar)),
                    system_buttons: 0.0,
                    buttons: Empty::new().into_any(),
                    edges: Empty::new().style(|s| s.hide()).into_any(),
                })
            },
            (width, 600.0),
        );
        let mut opened = Opened {
            harness,
            look,
            kept,
        };
        opened.settle();
        opened
    }

    impl Opened {
        fn settle(&mut self) {
            self.harness.settle().unwrap();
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

        fn title(&self) -> String {
            let title = &self.nodes(Role::Heading)[0];
            title.1.label().unwrap().to_string()
        }

        fn page_left(&self) -> f64 {
            self.nodes(Role::Heading)[0].0.x0 - 28.0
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

        fn fold(&mut self) {
            let button = self.nodes(Role::Button)[0].0.center();
            self.harness.click(button.x, button.y);
            self.settle();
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
        assert_eq!(window.rows(), ["*Overview", "Pull Requests", "Reviews"]);
        for (at, page) in Page::ALL.into_iter().enumerate().rev() {
            let row = window.nodes(Role::ListBoxOption)[at].0;
            window.harness.click(row.center().x, row.center().y);
            window.settle();
            assert_eq!(window.title(), page.name());
            let chosen = window.rows().iter().position(|row| row.starts_with('*'));
            assert_eq!(chosen, Some(at));
            let tree = tree_update(window.harness.root_id());
            let says = |node: &Node| {
                [node.label(), node.value()].contains(&Some(page.nothing()))
            };
            assert!(tree.nodes.iter().any(|(_, node)| says(node)), "{page:?}");
        }
    }

    #[test]
    fn tab_gets_to_the_rows_and_up_and_down_choose_at_once() {
        let mut window = open(WIDE, Sidebar::default());
        for _ in 0..2 {
            window.press(NamedKey::Tab, Code::Tab);
        }
        assert!(window.nodes(Role::ListBox)[0].2, "the rows have the keys");
        for (key, code, title) in [
            (NamedKey::ArrowDown, Code::ArrowDown, "Pull Requests"),
            (NamedKey::ArrowDown, Code::ArrowDown, "Reviews"),
            (NamedKey::ArrowDown, Code::ArrowDown, "Reviews"),
            (NamedKey::ArrowUp, Code::ArrowUp, "Pull Requests"),
            (NamedKey::Home, Code::Home, "Overview"),
            (NamedKey::ArrowUp, Code::ArrowUp, "Overview"),
            (NamedKey::End, Code::End, "Reviews"),
        ] {
            window.press(key, code);
            assert_eq!(window.title(), title, "{key:?}");
        }
    }

    #[test]
    fn a_press_on_a_row_gives_the_keys_to_the_rows() {
        let mut window = open(WIDE, Sidebar::default());
        let row = window.nodes(Role::ListBoxOption)[1].0.center();
        window.harness.click(row.x, row.y);
        window.settle();
        window.press(NamedKey::ArrowDown, Code::ArrowDown);
        assert_eq!(window.title(), "Reviews");
    }

    #[test]
    fn the_layout_has_its_measures() {
        let window = open(WIDE, Sidebar::default());
        let rows: Vec<_> = window
            .nodes(Role::ListBoxOption)
            .iter()
            .map(|(rect, ..)| *rect)
            .collect();
        // The line at the right of the sidebar is the last of its points.
        let row =
            |at: f64| Rect::new(8.0, 56.0 + 32.0 * at, 295.0, 88.0 + 32.0 * at);
        assert_eq!(rows, [row(0.0), row(1.0), row(2.0)]);
        assert_eq!(window.page_left(), 304.0);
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
    }

    #[test]
    fn the_button_folds_the_sidebar_and_brings_it_back() {
        let mut window = open(WIDE, Sidebar::default());
        let name = |window: &Opened| {
            window.nodes(Role::Button)[0].1.label().unwrap().to_string()
        };
        assert_eq!(name(&window), "Hide Sidebar");
        window.fold();
        assert_eq!(window.page_left(), 0.0);
        assert!(window.rows().is_empty());
        assert_eq!(name(&window), "Show Sidebar");
        assert!(window.kept.get().is_folded);
        window.fold();
        assert_eq!(window.page_left(), 304.0);
        assert_eq!(window.kept.get(), Sidebar::default());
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
        for (width, left) in
            [(700.0, 380.0), (400.0, 80.0), (300.0, 0.0), (900.0, 480.0)]
        {
            window.harness.set_size(width, 600.0);
            window.settle();
            assert_eq!(window.page_left(), left, "{width} wide");
            assert_eq!(window.kept.get(), kept);
        }
    }

    #[test]
    fn another_look_shows_at_once() {
        let mut window = open(WIDE, Sidebar::default());
        let before = window.colors();
        window.look.set(look(100));
        window.settle();
        let after: Vec<_> = before.iter().map(|at| at + 100).collect();
        // The text, the dim one, the icons, both grounds, the line and the chosen row.
        assert_eq!(before, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(window.colors(), after);
    }
}

use std::{cell::Cell, rc::Rc, time::Duration};

use floem::{
    AnyView, IntoView, ParentView, Timer, View,
    event::listener,
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate, SignalWith},
    unit::Angle,
    views::{Decorators, Empty, Label, Stack},
};

use crate::{Look, text};

const DELAY: Duration = Duration::from_millis(500);

/// From the top of the window.
const TOP: f64 = 50.0;

const ARROW: f64 = 10.0;

/// How far the middle of the arrow's square is below the edge of the tip.
const ARROW_IN: f64 = 2.0;

/// Whether the tip of a button shows.
#[derive(Clone)]
pub struct TipState {
    is_shown: RwSignal<bool>,
    /// Counts the times that the pointer came or went.
    turn: Rc<Cell<u64>>,
}

impl TipState {
    pub fn new() -> Self {
        Self {
            is_shown: RwSignal::new(false),
            turn: Rc::default(),
        }
    }

    fn hide(&self) {
        self.turn.set(self.turn.get() + 1);
        self.is_shown.set(false);
    }

    fn show_soon(&self) {
        self.hide();
        let (state, turn) = (self.clone(), self.turn.get());
        Timer::after(DELAY, move || {
            if state.turn.get() == turn {
                state.is_shown.try_update(|is_shown| *is_shown = true);
            }
        });
    }

    /// Shows it while the pointer rests on `button`.
    pub fn of(&self, button: AnyView) -> impl View + use<> {
        let [entered, left, pressed, key] = std::array::from_fn(|_| self.clone());
        button
            .on_event_cont(listener::PointerEnter, move |_, _| entered.show_soon())
            .on_event_cont(listener::PointerLeave, move |_, _| left.hide())
            .on_event_cont(listener::PointerDown, move |_, _| pressed.hide())
            .on_event_cont(listener::KeyDown, move |_, _| key.hide())
    }
}

/// The tip of a button of the title bar, to lie in the window itself.
pub struct Tip {
    state: TipState,
    name: Box<dyn Fn() -> &'static str>,
    /// The middle of the button, from the left of the window.
    middle: Box<dyn Fn() -> f64>,
    look: Memo<Look>,
}

impl Tip {
    pub fn new(
        state: TipState,
        name: impl Fn() -> &'static str + 'static,
        middle: impl Fn() -> f64 + 'static,
        look: Memo<Look>,
    ) -> Self {
        Self {
            state,
            name: Box::new(name),
            middle: Box::new(middle),
            look,
        }
    }
}

impl IntoView for Tip {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            state,
            name,
            middle,
            look,
        } = self;
        let width = RwSignal::new(0.0);
        // It stays in the window, and the arrow at the button.
        let middle = Memo::new(move |_| middle());
        let left = Memo::new(move |_| (middle.get() - width.get() / 2.0).max(0.0));
        let arrow = Empty::new().style(move |s| {
            s.absolute()
                .size(ARROW, ARROW)
                .inset_left(middle.get() - left.get() - ARROW / 2.0)
                .inset_top(ARROW_IN - ARROW / 2.0)
                .rotate(Angle::Deg(45.0))
                .border_radius(2.0)
                .background(look.with(|look| look.colors.tip))
        });
        let name = Label::new(name).style(|s| text(s, 12.0, 16.0));
        Stack::new()
            .children((arrow, name))
            .on_event_cont(listener::LayoutChanged, move |_, layout| {
                width.set(layout.new_box.width());
            })
            .style(move |s| {
                look.with(|look| {
                    s.absolute()
                        .inset_top(TOP)
                        .inset_left(left.get())
                        .height(28.0)
                        .padding_horiz(12.0)
                        .items_center()
                        .border_radius(8.0)
                        .z_index(3)
                        .pointer_events_none()
                        .color(look.colors.tip_text)
                        .background(look.colors.tip)
                        .apply_if(!state.is_shown.get(), |s| s.hide())
                })
            })
            .debug_name("Tip")
    }
}

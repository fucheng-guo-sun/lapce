use std::{cell::Cell, rc::Rc, time::Duration};

use floem::{
    IntoView, ParentView, Timer, View,
    accesskit::{Orientation, Role},
    event::{EventPropagation, listener},
    reactive::{Effect, Memo, RwSignal, SignalGet, SignalUpdate, SignalWith},
    style::{CursorStyle, Style, Transition, Width},
    style_class,
    text::FontWeight,
    ui_events::keyboard::{Key, NamedKey},
    views::{Decorators, Empty, Label, Stack, Svg},
};
use floem_store::Store;

use crate::{Look, Page, Shown, Sidebar, page, text};

/// From the rows to the edges of the sidebar.
const EDGE: f64 = 8.0;

const ROW: f64 = 32.0;

/// How wide the line between the sidebar and the page is for the pointer.
const HANDLE: f64 = 8.0;

/// What one press of an arrow key moves the line by.
const STEP: f64 = 16.0;

const FOLDS_IN: Duration = Duration::from_millis(200);

style_class!(ChosenRow);
style_class!(WidthLine);

/// The pages to choose from.
pub struct SidebarView {
    shown: Store<Shown>,
    /// The width of the sidebar and the page together.
    room: RwSignal<f64>,
    look: Memo<Look>,
}

impl SidebarView {
    pub fn new(shown: Store<Shown>, room: RwSignal<f64>, look: Memo<Look>) -> Self {
        Self { shown, room, look }
    }
}

/// What the page leaves of `room`.
fn beside_the_page(room: f64) -> f64 {
    (room - page::NARROWEST).max(0.0)
}

impl IntoView for SidebarView {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { shown, room, look } = self;
        let sidebar = shown.sidebar();
        // Folded or not.
        let width = Memo::new(move |_| {
            sidebar.width().get().min(beside_the_page(room.get()))
        });
        let is_moving = RwSignal::new(false);
        let turn = Rc::new(Cell::new(0));
        Effect::new(move |before: Option<bool>| {
            let is_folded = sidebar.is_folded().get();
            if before.is_some_and(|before| before != is_folded) {
                is_moving.set(true);
                let now = turn.get() + 1;
                turn.set(now);
                let turn = turn.clone();
                Timer::after(FOLDS_IN, move || {
                    if turn.get() == now {
                        is_moving.try_update(|is_moving| *is_moving = false);
                    }
                });
            }
            is_folded
        });
        // It goes out to the left as it is.
        let inner = Stack::new().children(Rows { shown, look }).style(move |s| {
            look.with(|look| {
                s.absolute()
                    .inset_right(0.0)
                    .width(width.get())
                    .height_full()
                    .background(look.colors.frame)
                    .border_right(look.thin())
                    .border_color(look.colors.line)
            })
        });
        let handle = WidthHandle {
            width,
            room,
            shown,
            look,
        };
        Stack::new()
            .children((inner, handle))
            .style(move |s| {
                let is_folded = sidebar.is_folded().get();
                let is_moving = is_moving.get();
                s.width(if is_folded { 0.0 } else { width.get() })
                    .flex_shrink(0.0f32)
                    .height_full()
                    // Half of the handle lies over the page.
                    .z_index(1)
                    .apply_if(is_moving, |s| {
                        s.transition(Width, Transition::linear(FOLDS_IN))
                    })
                    .apply_if(is_folded && !is_moving, |s| s.hide())
            })
            .debug_name("Sidebar")
    }
}

struct Rows {
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl IntoView for Rows {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { shown, look } = self;
        let rows = Page::ALL.map(|page| Row { page, shown, look }.into_any());
        let list = Stack::new().children(rows);
        let id = list.id();
        list.on_event_cont(listener::PointerDown, move |cx, _| {
            id.request_focus();
            cx.prevent_default();
        })
        .on_event(listener::KeyDown, move |_, key| {
            let now = Page::ALL
                .iter()
                .position(|page| *page == shown.page().get_untracked())
                .unwrap_or(0);
            let last = Page::ALL.len() - 1;
            let to = match key.key {
                _ if !key.modifiers.is_empty() => return EventPropagation::Continue,
                Key::Named(NamedKey::ArrowDown) => (now + 1).min(last),
                Key::Named(NamedKey::ArrowUp) => now.saturating_sub(1),
                Key::Named(NamedKey::Home) => 0,
                Key::Named(NamedKey::End) => last,
                _ => return EventPropagation::Continue,
            };
            if to != now {
                shown.page().set(Page::ALL[to]);
            }
            EventPropagation::Stop
        })
        .semantics(|node| {
            node.set_role(Role::ListBox);
            node.set_label("Pages");
        })
        .style(move |s| {
            let focus = look.with(|look| look.colors.focus);
            s.flex_col()
                .size_full()
                .padding(EDGE)
                .keyboard_navigable()
                .focus_visible(|s| {
                    s.outline(0.0).class(ChosenRow, |s| {
                        s.outline(2.0).outline_color(focus).z_index(1)
                    })
                })
        })
    }
}

/// The row of a page.
struct Row {
    page: Page,
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl IntoView for Row {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { page, shown, look } = self;
        let is_chosen = move || shown.page().get() == page;
        let icon = Svg::new(page.icon()).style(move |s| {
            s.size(16.0, 16.0)
                .flex_shrink(0.0f32)
                .color(look.with(|look| look.colors.text))
        });
        let name = Label::new(page.name()).style(move |s| {
            text(s, 14.0, 20.0)
                .apply_if(is_chosen(), |s| s.font_weight(FontWeight::MEDIUM))
        });
        Stack::new()
            .children((icon, name))
            .class_if(is_chosen, ChosenRow)
            .on_event_stop(listener::Click, move |_, _| shown.page().set(page))
            .semantics(move |node| {
                node.set_role(Role::ListBoxOption);
                node.set_label(page.name());
                node.set_selected(is_chosen());
            })
            .style(move |s| {
                let ground = look.with(|look| look.colors.chosen);
                s.height(ROW)
                    .width_full()
                    .items_center()
                    .padding_horiz(8.0)
                    .column_gap(8.0)
                    .border_radius(8.0)
                    .hover(|s| s.background(ground))
                    .apply_if(is_chosen(), |s| s.background(ground))
            })
    }
}

/// The line between the sidebar and the page, for the pointer to drag.
struct WidthHandle {
    /// As it shows.
    width: Memo<f64>,
    room: RwSignal<f64>,
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl IntoView for WidthHandle {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            width,
            room,
            shown,
            look,
        } = self;
        let set = move |to: f64| {
            let most = beside_the_page(room.get_untracked())
                .clamp(Sidebar::NARROWEST, Sidebar::WIDEST);
            let to = to.round().clamp(Sidebar::NARROWEST, most);
            shown.sidebar().width().set(to);
        };
        // Where it was taken, from its own left.
        let taken = RwSignal::new(None::<f64>);
        let line = Empty::new().class(WidthLine).style(|s| {
            s.absolute()
                .inset_left(3.0)
                .width(2.0)
                .height_full()
                .transition_background(Transition::linear(Duration::from_millis(
                    150,
                )))
        });
        let handle = Stack::new().children(line);
        let id = handle.id();
        handle
            .on_event_stop(listener::PointerDown, move |cx, press| {
                if let Some(pointer) = press.pointer.pointer_id {
                    cx.request_pointer_capture(pointer);
                }
                taken.set(Some(press.state.logical_point().x));
            })
            .on_event_stop(listener::PointerMove, move |_, moved| {
                let Some(taken) = taken.get_untracked() else {
                    return;
                };
                // The handle goes with the sidebar's edge, and its own points with it.
                let edge = id.visual_rect_no_clip().x1 + 0.5 - HANDLE / 2.0;
                let by = moved.current.logical_point().x - taken;
                if by != 0.0 {
                    set(edge + by);
                }
            })
            .on_event_stop(listener::PointerUp, move |_, _| taken.set(None))
            .on_event_cont(listener::PointerCancel, move |_, _| taken.set(None))
            .on_event_stop(listener::DoubleClick, move |_, _| {
                shown.sidebar().width().set(Sidebar::USUAL);
            })
            .on_event(listener::KeyDown, move |_, key| {
                let by = match key.key {
                    _ if !key.modifiers.is_empty() => {
                        return EventPropagation::Continue;
                    }
                    Key::Named(NamedKey::ArrowLeft) => -STEP,
                    Key::Named(NamedKey::ArrowRight) => STEP,
                    _ => return EventPropagation::Continue,
                };
                set(width.get_untracked() + by);
                EventPropagation::Stop
            })
            .semantics(move |node| {
                node.set_role(Role::Splitter);
                node.set_orientation(Orientation::Vertical);
                node.set_label("Width of the sidebar");
                node.set_numeric_value(width.get());
                node.set_min_numeric_value(Sidebar::NARROWEST);
                node.set_max_numeric_value(Sidebar::WIDEST);
            })
            .style(move |s| {
                let is_folded = shown.sidebar().is_folded().get();
                let focus = look.with(|look| look.colors.focus);
                let line = move |s: Style| {
                    s.outline(0.0)
                        .class(WidthLine, move |s| s.background(focus))
                };
                s.class(WidthLine, move |s| s.background(focus.with_alpha(0.0)))
                    .absolute()
                    // The line that it is over is a point wide.
                    .inset_right(0.5 - HANDLE / 2.0)
                    .width(HANDLE)
                    .height_full()
                    .z_index(1)
                    .cursor(CursorStyle::ColResize)
                    .keyboard_navigable()
                    .hover(line)
                    .focus_visible(line)
                    .apply_if(taken.get().is_some(), line)
                    .apply_if(is_folded, |s| s.hide())
            })
            .debug_name("Sidebar Width")
    }
}

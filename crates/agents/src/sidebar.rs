use crate::{Look, Sidebar};
use floem::{
    IntoView, ParentView, View,
    accesskit::Role,
    event::{EventPropagation, listener},
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate, SignalWith},
    style::CursorStyle,
    taffy::Overflow,
    text::FontWeight,
    ui_events::keyboard::{Key, NamedKey},
    views::{Decorators, Empty, Label, Stack, Svg},
};
use floem_store::Store;

use crate::{Page, Shown, text};

/// From the rows to the edges of the sidebar.
const EDGE: f64 = 8.0;

const ROW: f64 = 32.0;

/// How wide the line between the sidebar and the page is for the pointer.
const HANDLE: f64 = 4.0;

/// The pages to choose from.
pub struct SidebarView {
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl SidebarView {
    pub fn new(shown: Store<Shown>, look: Memo<Look>) -> Self {
        Self { shown, look }
    }
}

impl IntoView for SidebarView {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { shown, look } = self;
        let has_keys = RwSignal::new(false);
        let rows = Page::ALL.map(|page| {
            Row {
                page,
                shown,
                has_keys,
                look,
            }
            .into_any()
        });
        let list = Stack::new().children(rows);
        let id = list.id();
        let list = list
            .on_event_cont(listener::PointerDown, move |cx, _| {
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
                    _ if !key.modifiers.is_empty() => {
                        return EventPropagation::Continue;
                    }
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
            .on_event_cont(listener::FocusGained, move |_, _| has_keys.set(true))
            .on_event_cont(listener::FocusLost, move |_, _| has_keys.set(false))
            .semantics(|node| {
                node.set_role(Role::ListBox);
                node.set_label("Pages");
            })
            .style(|s| {
                s.flex_col()
                    .width_full()
                    .padding(EDGE)
                    .keyboard_navigable()
                    .focus_visible(|s| s.outline(0.0))
            });
        let ground = Stack::new().children(list).style(move |s| {
            look.with(|look| {
                s.size_full()
                    .overflow_x(Overflow::Hidden)
                    .background(look.frame)
                    .border_right(1.0)
                    .border_color(look.line)
            })
        });
        Stack::new()
            .children((ground, WidthHandle { shown, look }))
            .style(move |s| {
                let sidebar = shown.sidebar().get();
                s.width(sidebar.width)
                    .min_width(0.0)
                    .height_full()
                    // Half of the handle lies over the page.
                    .z_index(1)
                    .apply_if(sidebar.is_folded, |s| s.hide())
            })
            .debug_name("Sidebar")
    }
}

/// The row of a page.
struct Row {
    page: Page,
    shown: Store<Shown>,
    /// Whether the rows have them.
    has_keys: RwSignal<bool>,
    look: Memo<Look>,
}

impl IntoView for Row {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            page,
            shown,
            has_keys,
            look,
        } = self;
        let is_chosen = move || shown.page().get() == page;
        let icon =
            Svg::new(move || look.with(|look| page.icon(&look.icons).clone()))
                .style(move |s| {
                    s.size(16.0, 16.0)
                        .flex_shrink(0.0f32)
                        .color(look.with(|look| look.icon))
                });
        let name = Label::new(page.name()).style(move |s| {
            text(s, 14.0, 20.0)
                .apply_if(is_chosen(), |s| s.font_weight(FontWeight::MEDIUM))
        });
        Stack::new()
            .children((icon, name))
            .on_event_stop(listener::Click, move |_, _| shown.page().set(page))
            .semantics(move |node| {
                node.set_role(Role::ListBoxOption);
                node.set_label(page.name());
                node.set_selected(is_chosen());
            })
            .style(move |s| {
                let (is_chosen, has_keys) = (is_chosen(), has_keys.get());
                look.with(|look| {
                    s.height(ROW)
                        .width_full()
                        .items_center()
                        .padding_horiz(8.0)
                        .column_gap(8.0)
                        .border_radius(8.0)
                        .cursor(CursorStyle::Pointer)
                        .hover(|s| s.background(look.hovered))
                        .apply_if(is_chosen, |s| {
                            s.background(look.chosen)
                                .hover(|s| s.background(look.chosen))
                        })
                        .apply_if(is_chosen && has_keys, |s| {
                            s.outline(1.0).outline_color(look.focus)
                        })
                })
            })
    }
}

/// The line between the sidebar and the page, for the pointer to drag.
struct WidthHandle {
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl IntoView for WidthHandle {
    type V = Empty;
    type Intermediate = Empty;

    fn into_intermediate(self) -> Empty {
        let Self { shown, look } = self;
        // Where it was taken, from its own left.
        let taken = RwSignal::new(None::<f64>);
        let handle = Empty::new();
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
                let by = moved.current.logical_point().x - taken;
                let edge = id.visual_rect_no_clip().center().x + by;
                let width = edge.clamp(Sidebar::NARROWEST, Sidebar::WIDEST);
                shown.sidebar().width().set(width);
            })
            .on_event_stop(listener::PointerUp, move |_, _| taken.set(None))
            .on_event_cont(listener::PointerCancel, move |_, _| taken.set(None))
            .style(move |s| {
                let dragged = look.with(|look| look.dragged);
                s.absolute()
                    .inset_right(-HANDLE / 2.0)
                    .width(HANDLE)
                    .height_full()
                    .z_index(1)
                    .cursor(CursorStyle::ColResize)
                    .hover(|s| s.background(dragged))
                    .apply_if(taken.get().is_some(), |s| s.background(dragged))
            })
            .debug_name("Sidebar Width")
    }
}

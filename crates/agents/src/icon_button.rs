use std::rc::Rc;

use crate::{Icons, Look};
use floem::{
    IntoView, ParentView,
    event::listener,
    reactive::{Memo, SignalWith},
    style::CursorStyle,
    views::{Decorators, Label, Stack, Svg, Tooltip},
};

use crate::text;

/// A button with an icon alone, and its name under the pointer.
pub struct IconButton {
    icon: Box<dyn Fn(&Icons) -> String>,
    name: Rc<dyn Fn() -> &'static str>,
    on_press: Box<dyn Fn()>,
    look: Memo<Look>,
}

impl IconButton {
    pub fn new(
        icon: impl Fn(&Icons) -> String + 'static,
        name: impl Fn() -> &'static str + 'static,
        on_press: impl Fn() + 'static,
        look: Memo<Look>,
    ) -> Self {
        Self {
            icon: Box::new(icon),
            name: Rc::new(name),
            on_press: Box::new(on_press),
            look,
        }
    }
}

impl IntoView for IconButton {
    type V = Tooltip;
    type Intermediate = Tooltip;

    fn into_intermediate(self) -> Tooltip {
        let Self {
            icon,
            name,
            on_press,
            look,
        } = self;
        let icon = Svg::new(move || look.with(|look| icon(&look.icons)))
            .style(move |s| s.size(16.0, 16.0).color(look.with(|look| look.icon)));
        let label = name.clone();
        let button = Stack::new()
            .children(icon)
            .on_event_stop(listener::Click, move |_, _| on_press())
            .semantics(move |node| {
                node.set_role(floem::accesskit::Role::Button);
                node.set_label(label());
            })
            .style(move |s| {
                look.with(|look| {
                    s.padding(6.0)
                        .border_radius(6.0)
                        .cursor(CursorStyle::Pointer)
                        .keyboard_navigable()
                        .outline_color(look.focus)
                        .focus_visible(|s| s.outline(2.0))
                        .hover(|s| s.background(look.hovered))
                        .active(|s| s.background(look.pressed))
                })
            });
        Tooltip::new(button, move || {
            let name = name.clone();
            Label::new(move || name()).style(move |s| {
                look.with(|look| {
                    text(s, 12.0, 16.0)
                        .padding_horiz(8.0)
                        .padding_vert(4.0)
                        .margin_top(4.0)
                        .border(1.0)
                        .border_radius(6.0)
                        .border_color(look.line)
                        .color(look.tip_text)
                        .background(look.tip)
                        .apply_opt(look.font_family.clone(), |s, font| {
                            s.font_family(font)
                        })
                })
            })
        })
    }
}

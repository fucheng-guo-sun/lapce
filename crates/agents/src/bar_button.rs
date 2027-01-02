use std::time::Duration;

use floem::{
    IntoView, ParentView,
    accesskit::Role,
    event::listener,
    peniko::Color,
    reactive::{Memo, SignalWith},
    style::Transition,
    style_class,
    views::{Decorators, Stack, Svg},
};

use crate::{Colors, Look};

style_class!(Icon);

/// How high and wide it is.
pub const TILE: f64 = 32.0;

/// A button of the title bar, with an icon alone.
pub struct BarButton {
    icon: &'static str,
    size: f64,
    name: Box<dyn Fn() -> &'static str>,
    on_press: Box<dyn Fn()>,
    look: Memo<Look>,
    /// The ground and the icon with the pointer over it.
    hovered: fn(&Colors) -> (Color, Color),
    is_tab_stop: bool,
}

impl BarButton {
    pub fn new(
        icon: &'static str,
        name: impl Fn() -> &'static str + 'static,
        on_press: impl Fn() + 'static,
        look: Memo<Look>,
    ) -> Self {
        Self {
            icon,
            size: 16.0,
            name: Box::new(name),
            on_press: Box::new(on_press),
            look,
            hovered: |colors| (colors.chosen, colors.text),
            is_tab_stop: false,
        }
    }

    pub fn icon_size(self, size: f64) -> Self {
        Self { size, ..self }
    }

    pub fn hovered(self, hovered: fn(&Colors) -> (Color, Color)) -> Self {
        Self { hovered, ..self }
    }

    pub fn tab_stop(self) -> Self {
        Self {
            is_tab_stop: true,
            ..self
        }
    }
}

impl IntoView for BarButton {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            icon,
            size,
            name,
            on_press,
            look,
            hovered,
            is_tab_stop,
        } = self;
        let icon = Svg::new(icon)
            .class(Icon)
            .style(move |s| s.size(size, size));
        Stack::new()
            .children(icon)
            .on_event_stop(listener::Click, move |_, _| on_press())
            .semantics(move |node| {
                node.set_role(Role::Button);
                node.set_label(name());
            })
            .style(move |s| {
                look.with(|look| {
                    let colors = look.colors;
                    let (ground, icon) = hovered(&colors);
                    s.size(TILE, TILE)
                        .flex_shrink(0.0f32)
                        .items_center()
                        .justify_center()
                        .border(look.thin())
                        .border_color(Color::TRANSPARENT)
                        .border_radius(10.0)
                        .background(ground.with_alpha(0.0))
                        .transition_background(Transition::linear(
                            Duration::from_millis(150),
                        ))
                        .class(Icon, |s| s.color(colors.text))
                        .hover(|s| {
                            s.background(ground).class(Icon, |s| s.color(icon))
                        })
                        .active(|s| s.translate_y(1.0))
                        .apply_if(is_tab_stop, |s| {
                            s.keyboard_navigable().focus_visible(|s| {
                                s.border_color(colors.focus)
                                    .outline(3.0)
                                    .outline_color(colors.focus_soft)
                            })
                        })
                })
            })
    }
}

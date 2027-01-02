use floem::{
    IntoView, ParentView,
    reactive::{Memo, SignalGet, SignalUpdate, SignalWith},
    views::{Decorators, DragWindowArea, Empty, Stack, Svg},
    window::Window,
};
use floem_store::Store;

use crate::{
    Bar, Look, Shown,
    bar_button::{BarButton, TILE},
    icons,
    tip::{Tip, TipState},
};

pub const HEIGHT: f64 = 48.0;

/// From the edges of the window, and above the buttons.
const EDGE: f64 = 8.0;

/// Where the system's three buttons of macOS end, with some room.
const MAC_BUTTONS: f64 = 84.0;

impl Bar {
    /// The left edge of the button that folds the sidebar.
    fn fold_left(self, look: Memo<Look>) -> f64 {
        match self {
            Bar::Mac { is_full_screen } => match is_full_screen.get() {
                true => EDGE,
                // The system's buttons do not get smaller with the window's zoom.
                false => MAC_BUTTONS / look.with(|look| look.zoom.min(1.0)),
            },
            Bar::Logo { .. } => EDGE + TILE + EDGE,
        }
    }
}

fn fold_name(is_folded: bool) -> &'static str {
    match is_folded {
        true => "Show sidebar",
        false => "Hide sidebar",
    }
}

/// The bar over all of the window, which moves it.
pub struct TitleBar {
    shown: Store<Shown>,
    bar: Bar,
    tip: TipState,
    look: Memo<Look>,
}

impl TitleBar {
    pub fn new(
        shown: Store<Shown>,
        bar: Bar,
        tip: TipState,
        look: Memo<Look>,
    ) -> Self {
        Self {
            shown,
            bar,
            tip,
            look,
        }
    }

    /// What tells the name of the button that folds the sidebar.
    pub fn tip(&self) -> Tip {
        let (bar, look) = (self.bar, self.look);
        let is_folded = self.shown.sidebar().is_folded();
        Tip::new(
            self.tip.clone(),
            move || fold_name(is_folded.get()),
            move || bar.fold_left(look) + TILE / 2.0,
            look,
        )
    }
}

impl IntoView for TitleBar {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            shown,
            bar,
            tip,
            look,
        } = self;
        let is_folded = shown.sidebar().is_folded();
        let fold = BarButton::new(
            icons::SIDEBAR,
            move || fold_name(is_folded.get()),
            move || is_folded.update(|is_folded| *is_folded = !*is_folded),
            look,
        )
        .tab_stop();
        let fold = tip.of(fold.into_any()).style(move |s| {
            s.absolute().inset_left(bar.fold_left(look)).inset_top(EDGE)
        });
        let drag = DragWindowArea::new()
            .children(Empty::new())
            .style(|s| s.absolute().size_full());
        let has_logo = matches!(bar, Bar::Logo { .. });
        let logo = Stack::new()
            .children(Svg::new(icons::LOGO).style(move |s| {
                s.size(16.0, 16.0).color(look.with(|look| look.colors.logo))
            }))
            .style(move |s| {
                s.absolute()
                    .inset_left(EDGE)
                    .inset_top(EDGE)
                    .size(TILE, TILE)
                    .items_center()
                    .justify_center()
                    .pointer_events_none()
                    .apply_if(!has_logo, |s| s.hide())
            });
        Stack::new()
            .children((drag, logo, fold, WindowButtons { bar, look }))
            .style(move |s| {
                look.with(|look| {
                    s.width_full()
                        .height(HEIGHT)
                        .flex_shrink(0.0f32)
                        .background(look.colors.frame)
                        .border_bottom(look.thin())
                        .border_color(look.colors.line)
                })
            })
            .debug_name("Title Bar")
    }
}

/// Those that minimize, maximize and close the window, where the system has none.
struct WindowButtons {
    bar: Bar,
    look: Memo<Look>,
}

impl IntoView for WindowButtons {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { bar, look } = self;
        let minimize = BarButton::new(
            icons::MINIMIZE,
            || "Minimize",
            || Window::current().set_minimized(true),
            look,
        );
        let maximize = BarButton::new(
            icons::MAXIMIZE,
            || "Maximize",
            || Window::current().toggle_maximized(),
            look,
        )
        .icon_size(14.0);
        let close = BarButton::new(
            icons::CLOSE,
            || "Close",
            || Window::current().close(),
            look,
        )
        .hovered(|colors| (colors.close, colors.close_icon));
        let has_buttons = matches!(bar, Bar::Logo { has_buttons: true });
        Stack::new()
            .children((minimize, maximize, close))
            .style(move |s| {
                s.absolute()
                    .inset_right(EDGE)
                    .inset_top(EDGE)
                    .column_gap(4.0)
                    .apply_if(!has_buttons, |s| s.hide())
            })
    }
}

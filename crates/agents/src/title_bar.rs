use crate::Look;
use floem::{
    AnyView, IntoView, ParentView,
    reactive::{Memo, SignalGet, SignalUpdate, SignalWith},
    views::{Decorators, DragWindowArea, Empty, Stack},
};
use floem_store::Store;

use crate::{Shown, icon_button::IconButton};

const HEIGHT: f64 = 48.0;

/// The bar over all of the window, which moves it.
pub struct TitleBar {
    shown: Store<Shown>,
    system_buttons: f64,
    buttons: AnyView,
    look: Memo<Look>,
}

impl TitleBar {
    pub fn new(
        shown: Store<Shown>,
        system_buttons: f64,
        buttons: AnyView,
        look: Memo<Look>,
    ) -> Self {
        Self {
            shown,
            system_buttons,
            buttons,
            look,
        }
    }
}

impl IntoView for TitleBar {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            shown,
            system_buttons,
            buttons,
            look,
        } = self;
        let is_folded = shown.sidebar().is_folded();
        let fold = IconButton::new(
            move |icons| match is_folded.get() {
                true => icons.sidebar_folded.clone(),
                false => icons.sidebar.clone(),
            },
            move || match is_folded.get() {
                true => "Show Sidebar",
                false => "Hide Sidebar",
            },
            move || is_folded.update(|is_folded| *is_folded = !*is_folded),
            look,
        );
        Stack::new()
            .children((
                fold,
                DragWindowArea::new()
                    .children(Empty::new())
                    .style(|s| s.height_full().flex_basis(0.0).flex_grow(1.0f32)),
                buttons,
            ))
            .style(move |s| {
                look.with(|look| {
                    s.width_full()
                        .height(HEIGHT)
                        .flex_shrink(0.0f32)
                        .items_center()
                        .padding_left(system_buttons + 10.0)
                        .background(look.frame)
                        .border_bottom(1.0)
                        .border_color(look.line)
                })
            })
            .debug_name("Title Bar")
    }
}

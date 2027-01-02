//! What a window without the system's title bar has in its place: the buttons that minimize,
//! maximize and close it, and the edges that resize it.

use std::sync::Arc;

use floem::{
    ParentView, View,
    reactive::{ReadSignal, RwSignal, SignalGet},
    views::{Decorators, DragResizeWindowArea, Empty, Stack},
    window::{ResizeDirection, Window},
};

use crate::{
    app::clickable_icon,
    config::{LapceConfig, icon::LapceIcons},
};

/// Lies over all of the window, and takes the pointer at its edges alone.
pub fn resize_edges(config: ReadSignal<Arc<LapceConfig>>) -> impl View {
    Stack::new()
        .children((
            DragResizeWindowArea::new(ResizeDirection::West)
                .children(Empty::new())
                .style(|s| {
                    s.absolute().width(4.0).height_full().pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::North)
                .children(Empty::new())
                .style(|s| {
                    s.absolute().width_full().height(4.0).pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::East)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_right(0.0)
                        .width(4.0)
                        .height_full()
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::South)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_bottom(0.0)
                        .width_full()
                        .height(4.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::NorthWest)
                .children(Empty::new())
                .style(|s| {
                    s.absolute().width(20.0).height(4.0).pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::NorthWest)
                .children(Empty::new())
                .style(|s| {
                    s.absolute().width(4.0).height(20.0).pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::NorthEast)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_right(0.0)
                        .width(20.0)
                        .height(4.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::NorthEast)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_right(0.0)
                        .width(4.0)
                        .height(20.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::SouthWest)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_bottom(0.0)
                        .width(20.0)
                        .height(4.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::SouthWest)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_bottom(0.0)
                        .width(4.0)
                        .height(20.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::SouthEast)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_right(0.0)
                        .inset_bottom(0.0)
                        .width(20.0)
                        .height(4.0)
                        .pointer_events_auto()
                }),
            DragResizeWindowArea::new(ResizeDirection::SouthEast)
                .children(Empty::new())
                .style(|s| {
                    s.absolute()
                        .inset_right(0.0)
                        .inset_bottom(0.0)
                        .width(4.0)
                        .height(20.0)
                        .pointer_events_auto()
                }),
        ))
        .debug_name("Drag Resize Areas")
        .style(move |s| {
            s.absolute()
                .size_full()
                .apply_if(
                    cfg!(target_os = "macos")
                        || !config.get_untracked().core.custom_titlebar,
                    |s| s.hide(),
                )
                .pointer_events_none()
        })
}

/// Gone where the system has buttons of its own, and as long as `is_hidden`.
pub fn window_controls_view(
    close: impl Fn() + 'static,
    is_hidden: impl Fn() -> bool + 'static,
    window_maximized: RwSignal<bool>,
    config: ReadSignal<Arc<LapceConfig>>,
) -> impl View {
    Stack::new()
        .children((
            clickable_icon(
                || LapceIcons::WINDOW_MINIMIZE,
                || {
                    Window::current().set_minimized(true);
                },
                || false,
                || false,
                || "Minimize",
                config,
            )
            .style(|s| s.margin_right(16.0).margin_left(10.0)),
            clickable_icon(
                move || {
                    if window_maximized.get() {
                        LapceIcons::WINDOW_RESTORE
                    } else {
                        LapceIcons::WINDOW_MAXIMIZE
                    }
                },
                move || {
                    Window::current()
                        .set_maximized(!window_maximized.get_untracked());
                },
                || false,
                || false,
                || "Maximize",
                config,
            )
            .style(|s| s.margin_right(16.0)),
            clickable_icon(
                || LapceIcons::WINDOW_CLOSE,
                close,
                || false,
                || false,
                || "Close Window",
                config,
            )
            .style(|s| s.margin_right(6.0)),
        ))
        .style(move |s| {
            s.apply_if(
                cfg!(target_os = "macos")
                    || !config.get_untracked().core.custom_titlebar
                    || is_hidden(),
                |s| s.hide(),
            )
        })
}

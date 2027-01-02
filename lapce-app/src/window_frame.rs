//! The edges that resize a window without the system's title bar.

use std::sync::Arc;

use floem::{
    ParentView, View,
    reactive::{ReadSignal, SignalGet},
    views::{Decorators, DragResizeWindowArea, Empty, Stack},
    window::ResizeDirection,
};

use crate::config::LapceConfig;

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

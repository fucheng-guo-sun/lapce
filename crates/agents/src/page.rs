//! The pages of the window, each with its row in the sidebar.

use floem::{
    IntoView, ParentView,
    accesskit::Role,
    event::listener,
    reactive::{Memo, RwSignal, SignalGet, SignalUpdate, SignalWith},
    text::{Alignment, FontWeight},
    unit::LineHeightValue,
    views::{Decorators, Label, Stack, Svg},
};
use floem_store::Store;

use crate::{Look, Shown, icons, text};

/// The sidebar gives way for it.
pub const NARROWEST: f64 = 320.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Overview,
    PullRequests,
    Reviews,
}

impl Page {
    pub const ALL: [Page; 3] = [Page::Overview, Page::PullRequests, Page::Reviews];

    pub fn name(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::PullRequests => "Pull requests",
            Page::Reviews => "Reviews",
        }
    }

    /// What it says with nothing on it, and what is to come there.
    fn nothing(self) -> (&'static str, &'static str) {
        match self {
            Page::Overview => (
                "No sessions yet",
                "What needs you, and what your agents work on.",
            ),
            Page::PullRequests => (
                "No pull requests yet",
                "Pull requests of all your sessions, in one list.",
            ),
            Page::Reviews => (
                "No reviews yet",
                "Pull requests of others that you look over.",
            ),
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Page::Overview => icons::OVERVIEW,
            Page::PullRequests => icons::PULL_REQUESTS,
            Page::Reviews => icons::REVIEWS,
        }
    }
}

/// The page that is chosen.
pub struct PageView {
    shown: Store<Shown>,
    look: Memo<Look>,
}

impl PageView {
    pub fn new(shown: Store<Shown>, look: Memo<Look>) -> Self {
        Self { shown, look }
    }
}

impl IntoView for PageView {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self { shown, look } = self;
        let page = move || shown.page().get();
        let height = RwSignal::new(0.0);
        Stack::new()
            .children(Nothing {
                shown,
                height,
                look,
            })
            .on_event_cont(listener::LayoutChanged, move |_, layout| {
                height.set(layout.new_box.height());
            })
            .semantics(move |node| {
                node.set_role(Role::Main);
                node.set_label(page().name());
            })
            .style(move |s| {
                s.flex_col()
                    .items_center()
                    .flex_grow(1.0f32)
                    .flex_basis(0.0)
                    .min_width(NARROWEST)
                    .height_full()
                    .padding_horiz(24.0)
                    .background(look.with(|look| look.colors.page))
            })
            .debug_name("Page")
    }
}

/// What a page shows with nothing on it, in its middle.
struct Nothing {
    shown: Store<Shown>,
    /// Of the page.
    height: RwSignal<f64>,
    look: Memo<Look>,
}

impl IntoView for Nothing {
    type V = Stack;
    type Intermediate = Stack;

    fn into_intermediate(self) -> Stack {
        let Self {
            shown,
            height,
            look,
        } = self;
        let page = move || shown.page().get();
        let tile = Stack::new()
            .children(Svg::new(move || page().icon()).style(move |s| {
                s.size(16.0, 16.0).color(look.with(|look| look.colors.text))
            }))
            .style(move |s| {
                s.size(32.0, 32.0)
                    .items_center()
                    .justify_center()
                    .border_radius(10.0)
                    .background(look.with(|look| look.colors.tile))
            });
        let first = Label::new(move || page().nothing().0).style(|s| {
            text(s, 14.0, 20.0)
                .margin_top(16.0)
                .font_weight(FontWeight::MEDIUM)
        });
        let second = Label::new(move || page().nothing().1).style(move |s| {
            s.font_size(14.0)
                .line_height(LineHeightValue::Pt(22.75))
                .margin_top(8.0)
                .width_full()
                .max_width(384.0)
                .text_wrap()
                .text_align(Alignment::Center)
                .selectable(false)
                .color(look.with(|look| look.colors.dim))
        });
        let own_height = RwSignal::new(0.0);
        // On a whole point, as the edges of the tile are blurred else.
        let top = Memo::new(move |_| {
            ((height.get() - own_height.get()) / 2.0).round().max(0.0)
        });
        Stack::new()
            .children((tile, first, second))
            .on_event_cont(listener::LayoutChanged, move |_, layout| {
                own_height.set(layout.new_box.height());
            })
            .style(move |s| {
                s.flex_col()
                    .items_center()
                    .width_full()
                    .flex_shrink(0.0f32)
                    .margin_top(top.get())
            })
    }
}

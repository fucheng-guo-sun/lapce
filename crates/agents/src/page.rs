//! The pages of the window, each with its row in the sidebar.

use crate::{Icons, Look};
use floem::{
    IntoView, ParentView,
    accesskit::Role,
    reactive::{Memo, SignalGet, SignalWith},
    text::FontWeight,
    views::{Decorators, Label, Stack},
};
use floem_store::Store;

use crate::{Shown, text};

/// The sidebar gives way for it.
const NARROWEST: f64 = 320.0;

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
            Page::PullRequests => "Pull Requests",
            Page::Reviews => "Reviews",
        }
    }

    /// What it says with nothing on it.
    pub fn nothing(self) -> &'static str {
        match self {
            Page::Overview => "No sessions yet",
            Page::PullRequests => "No pull requests yet",
            Page::Reviews => "No reviews yet",
        }
    }

    pub(crate) fn icon(self, icons: &Icons) -> &String {
        match self {
            Page::Overview => &icons.overview,
            Page::PullRequests => &icons.pull_requests,
            Page::Reviews => &icons.reviews,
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
        let title = Label::new(move || page().name())
            .semantics(move |node| {
                node.set_role(Role::Heading);
                node.set_label(page().name());
            })
            .style(|s| text(s, 16.0, 24.0).font_weight(FontWeight::SEMI_BOLD));
        let nothing = Label::new(move || page().nothing())
            .style(move |s| text(s, 14.0, 20.0).color(look.with(|look| look.dim)));
        Stack::new().children((title, nothing)).style(move |s| {
            s.flex_col()
                .flex_grow(1.0f32)
                .flex_basis(0.0)
                .min_width(NARROWEST)
                .height_full()
                .padding(28.0)
                .row_gap(8.0)
                .background(look.with(|look| look.page))
        })
    }
}

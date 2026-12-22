//! The part of an expandable item (a post card, a timeline job) that
//! slides open to show its contents.

use leptos::prelude::*;

/// Body that grows from nothing to its full height while `open`. Its
/// `children`, images included, are only added to the page the first time
/// it opens, so closed items cost nothing to load; after that they stay
/// (hidden and `inert` while closed) so it can animate. `id` is for the
/// toggle's `aria-controls`.
#[component]
pub fn ExpandingBody(id: String, open: Signal<bool>, children: ChildrenFn) -> impl IntoView {
    // Turns true the first time `open` does, then stays true.
    let rendered = Memo::new(move |was: Option<&bool>| was.copied().unwrap_or(false) || open.get());
    view! {
        <div class="expand-body" id=id class:open=open inert=move || !open.get()>
            <div class="expand-body-inner">{move || rendered.get().then(|| children())}</div>
        </div>
    }
}

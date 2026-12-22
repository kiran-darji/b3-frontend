//! A tabbed post's sections (`tabs = true` in its header), one tab per `##`
//! heading, so a long post reads a section at a time.

use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::posts::Tab;

/// A row of tabs, one per section, and the chosen section under it. The
/// first tab starts chosen. Follows the usual pattern for tabs: Tab reaches
/// the chosen tab only, the arrow keys (and Home and End) choose another.
/// Each section but the last ends with a button to the next one, which also
/// scrolls back up to the tabs.
///
/// `id` prefixes the ids of the tabs and sections, which the tabs need for
/// `aria-controls`; it must be unique on the page.
#[component]
pub fn PostTabs(id: String, tabs: &'static [Tab]) -> impl IntoView {
    let selected = RwSignal::new(0_usize);
    let tablist = NodeRef::<html::Div>::new();
    let tab_id = |i: usize| format!("{id}_tab{i}");
    let panel_id = |i: usize| format!("{id}_section{i}");
    let last = tabs.len().saturating_sub(1);

    let focus_tab = move |i: usize| {
        let button = tablist
            .get_untracked()
            .and_then(|list| list.query_selector(&format!("[data-tab=\"{i}\"]")).ok())
            .flatten();
        if let Some(button) = button {
            let _ = button.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    };

    let on_key = move |ev: KeyboardEvent| {
        let current = selected.get_untracked();
        let next = match ev.key().as_str() {
            "ArrowLeft" if current == 0 => last,
            "ArrowLeft" => current - 1,
            "ArrowRight" if current == last => 0,
            "ArrowRight" => current + 1,
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        selected.set(next);
        focus_tab(next);
    };

    // From the end of a section: show the next one from its top, with focus
    // on its tab so the keyboard carries on from there. `scroll-margin-top`
    // on the tabs keeps them clear of the sticky banner.
    let go_to = move |i: usize| {
        selected.set(i);
        if let Some(list) = tablist.get_untracked() {
            list.scroll_into_view_with_bool(true);
        }
        focus_tab(i);
    };

    let tab_buttons = tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let chosen = move || selected.get() == i;
            view! {
                <button
                    type="button"
                    role="tab"
                    class="post-tab"
                    id=tab_id(i)
                    data-tab=i.to_string()
                    aria-controls=panel_id(i)
                    aria-selected=move || chosen().to_string()
                    tabindex=move || if chosen() { "0" } else { "-1" }
                    on:click=move |_| selected.set(i)
                >
                    {tab.title}
                </button>
            }
        })
        .collect_view();

    let panels = tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let next = tabs.get(i + 1).map(|next| {
                view! {
                    <button type="button" class="post-tab-next" on:click=move |_| go_to(i + 1)>
                        "Next: "
                        {next.title}
                        <span aria-hidden="true">" →"</span>
                    </button>
                }
            });
            view! {
                <div
                    class="post-tab-panel"
                    role="tabpanel"
                    id=panel_id(i)
                    aria-labelledby=tab_id(i)
                    tabindex="0"
                    hidden=move || selected.get() != i
                >
                    // Rendered from Markdown at build time (build/).
                    <div class="prose" inner_html=tab.html></div>
                    {next}
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="post-tabs">
            <div
                class="post-tab-list"
                role="tablist"
                aria-label="Sections"
                node_ref=tablist
                on:keydown=on_key
            >
                {tab_buttons}
            </div>
            {panels}
        </div>
    }
}

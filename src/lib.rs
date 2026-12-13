//! bbb-frontend

use leptos::prelude::*;

/// Root component, mounted to `<body>` by `src/main.rs`.
#[component]
pub fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <main>
            <h1>{greeting()}</h1>
            <button on:click=move |_| *set_count.write() += 1>
                "Clicked " {count} " times"
            </button>
        </main>
    }
}

/// Returns the page heading.
#[must_use]
pub fn greeting() -> String {
    "Hello from bbb-frontend!".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_mentions_project() {
        assert!(greeting().contains("bbb-frontend"));
    }
}

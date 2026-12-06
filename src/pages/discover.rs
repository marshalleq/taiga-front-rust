use dioxus::prelude::*;

use crate::api::{self, Project};
use crate::app::Route;

#[component]
pub fn Discover() -> Element {
    let mut query = use_signal(String::new);
    let mut projects = use_resource(move || async move { api::discover_projects(&query()).await });

    rsx! {
        div { class: "discover-page",
            div { class: "discover-hero",
                h1 { "Discover public projects" }
                div { class: "field",
                    input {
                        placeholder: "Filter by name/tags/description...",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                    button { onclick: move |_| projects.restart(), "Search" }
                }
            }
            match &*projects.read() {
                Some(Ok(list)) => rsx! { DiscoverList { projects: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn DiscoverList(projects: Vec<Project>) -> Element {
    if projects.is_empty() {
        return rsx! { p { class: "hint", "No public projects found." } };
    }
    rsx! {
        ul { class: "project-list",
            for p in projects {
                li {
                    Link { to: Route::ProjectDetail { id: p.id }, strong { "{p.name}" } }
                    p { "{p.description}" }
                }
            }
        }
    }
}

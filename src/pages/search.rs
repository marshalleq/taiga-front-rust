use dioxus::prelude::*;

use crate::api::{self, SearchResults};
use crate::app::Route;

#[component]
pub fn Search(id: i64) -> Element {
    let mut text = use_signal(String::new);
    let mut results = use_signal(|| None::<Result<SearchResults, api::ApiError>>);

    let run_search = move |_| {
        let query = text();
        if query.trim().is_empty() {
            return;
        }
        spawn(async move {
            results.set(Some(api::search_project(id, &query).await));
        });
    };

    rsx! {
        div { class: "search-page",
            h1 { "Search" }
            div { class: "field",
                input {
                    placeholder: "Search this project...",
                    value: "{text}",
                    oninput: move |e| text.set(e.value()),
                }
                button { onclick: run_search, "Search" }
            }
            match results() {
                Some(Ok(r)) => rsx! { SearchResultsView { project_id: id, results: r } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! {},
            }
        }
    }
}

#[component]
fn SearchResultsView(project_id: i64, results: SearchResults) -> Element {
    let total = results.epics.len()
        + results.userstories.len()
        + results.tasks.len()
        + results.issues.len()
        + results.wikipages.len();
    if total == 0 {
        return rsx! { p { class: "hint", "No results." } };
    }
    rsx! {
        if !results.epics.is_empty() {
            h2 { "Epics" }
            ul { class: "epic-list",
                for item in &results.epics {
                    li { key: "{item.id}",
                        Link { to: Route::EpicDetail { id: project_id, epic_id: item.id },
                            "#{item.ref_.unwrap_or_default()} {item.subject.clone().unwrap_or_default()}"
                        }
                    }
                }
            }
        }
        if !results.userstories.is_empty() {
            h2 { "User stories" }
            ul { class: "story-list",
                for item in &results.userstories {
                    li { key: "{item.id}",
                        Link { to: Route::UserStoryDetail { id: project_id, us_id: item.id },
                            "#{item.ref_.unwrap_or_default()} {item.subject.clone().unwrap_or_default()}"
                        }
                    }
                }
            }
        }
        if !results.issues.is_empty() {
            h2 { "Issues" }
            ul { class: "issue-list",
                for item in &results.issues {
                    li { key: "{item.id}",
                        Link { to: Route::IssueDetail { id: project_id, issue_id: item.id },
                            "#{item.ref_.unwrap_or_default()} {item.subject.clone().unwrap_or_default()}"
                        }
                    }
                }
            }
        }
        if !results.tasks.is_empty() {
            h2 { "Tasks" }
            p { class: "hint", "Tasks have no standalone page yet - open the user story they belong to." }
            ul { class: "task-list",
                for t in &results.tasks {
                    li { key: "{t.id}", "#{t.ref_.unwrap_or_default()} {t.subject.clone().unwrap_or_default()}" }
                }
            }
        }
        if !results.wikipages.is_empty() {
            h2 { "Wiki pages" }
            ul { class: "wiki-page-list",
                for w in &results.wikipages {
                    li { key: "{w.id}",
                        Link { to: Route::WikiDetail { id: project_id, wiki_id: w.id }, "{w.slug.clone().unwrap_or_default()}" }
                    }
                }
            }
        }
    }
}

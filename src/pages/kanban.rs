use dioxus::prelude::*;
use std::collections::HashMap;

use crate::api::{self, UsStatus, UserStory};

#[component]
pub fn Kanban(id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let stories = use_resource(move || async move { api::list_kanban_user_stories(id).await });

    rsx! {
        div { class: "kanban-page",
            h1 { "Kanban" }
            match (&*project.read(), &*stories.read()) {
                (Some(Ok(p)), Some(Ok(list))) => rsx! {
                    KanbanBoard { statuses: p.us_statuses.clone(), stories: list.clone() }
                },
                (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { p { class: "error", "{e}" } },
                _ => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn KanbanBoard(statuses: Vec<UsStatus>, stories: Vec<UserStory>) -> Element {
    let mut by_status: HashMap<i64, Vec<UserStory>> = HashMap::new();
    for s in stories {
        by_status.entry(s.status).or_default().push(s);
    }
    let mut ordered = statuses;
    ordered.sort_by_key(|s| s.order);

    rsx! {
        div { class: "kanban-board",
            for status in ordered {
                div { class: "kanban-column",
                    h3 { style: "border-color:{api::safe_css_color(&status.color)}", "{status.name}" }
                    ul {
                        for s in by_status.remove(&status.id).unwrap_or_default() {
                            li { "#{s.ref_} {s.subject}" }
                        }
                    }
                }
            }
        }
    }
}

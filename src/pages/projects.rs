use dioxus::prelude::*;

use crate::api::{self, Project};

#[component]
pub fn Projects() -> Element {
    let projects = use_resource(api::list_projects);

    rsx! {
        div { class: "projects-page",
            h1 { "Your projects" }
            match &*projects.read() {
                Some(Ok(list)) => rsx! { ProjectList { projects: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn ProjectList(projects: Vec<Project>) -> Element {
    if projects.is_empty() {
        return rsx! { p { "No projects yet." } };
    }
    rsx! {
        ul { class: "project-list",
            for p in projects {
                li {
                    strong { "{p.name}" }
                    p { "{p.description}" }
                }
            }
        }
    }
}

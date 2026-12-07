use dioxus::prelude::*;

use crate::api::{self, Project};
use crate::app::Route;
use crate::icons::{IconBadge, IconPrivate};

#[component]
pub fn Projects() -> Element {
    let projects = use_resource(api::list_projects);

    rsx! {
        div { class: "projects-page",
            div { class: "projects-page-header",
                h1 { "My projects" }
                Link { to: Route::NewProject, class: "new-project-btn", "New project" }
            }
            match &*projects.read() {
                Some(Ok(list)) => rsx! { ProjectListBody { projects: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn ProjectListBody(projects: Vec<Project>) -> Element {
    if projects.is_empty() {
        return rsx! { p { "No projects yet." } };
    }
    rsx! {
        div { class: "projects-page-body",
            ul { class: "project-list",
                for p in projects {
                    li {
                        if let Some(url) = &p.logo_small_url {
                            img { class: "project-list-logo", src: "{url}", alt: "" }
                        }
                        div { class: "project-list-info",
                            Link { to: Route::ProjectDetail { id: p.id }, class: "project-list-name",
                                strong { "{p.name}" }
                                if p.is_private { span { class: "project-list-icon", title: "Private project", IconPrivate {} } }
                                if p.i_am_owner { span { class: "project-list-icon", title: "Project Owner", IconBadge {} } }
                            }
                            p { "{p.description}" }
                        }
                    }
                }
            }
            aside { class: "help-area",
                "Reorder your projects to set at the top the most used ones."
                br {}
                "The top 4 projects will appear in the top navigation bar project list"
            }
        }
    }
}

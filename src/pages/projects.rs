use dioxus::prelude::*;

use crate::api::{self, Project};
use crate::app::Route;

#[component]
pub fn Projects() -> Element {
    let projects = use_resource(api::list_projects);

    rsx! {
        div { class: "projects-page",
            nav { class: "global-nav",
                Link { to: Route::Profile, "Profile" }
                " \u{b7} "
                Link { to: Route::Notifications, "Notifications" }
                " \u{b7} "
                Link { to: Route::Discover, "Discover" }
            }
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
                    Link { to: Route::ProjectDetail { id: p.id },
                        strong { "{p.name}" }
                    }
                    p { "{p.description}" }
                }
            }
        }
    }
}

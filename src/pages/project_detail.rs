use dioxus::prelude::*;

use crate::api::{self, ProjectDetail as ProjectDetailData};
use crate::app::Route;

#[component]
pub fn ProjectDetail(id: i64) -> Element {
    let detail = use_resource(move || async move { api::get_project(id).await });

    rsx! {
        div { class: "project-detail-page",
            match &*detail.read() {
                Some(Ok(p)) => rsx! { ProjectDetailView { project: p.clone(), id } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn ProjectDetailView(project: ProjectDetailData, id: i64) -> Element {
    rsx! {
        h1 { "{project.name}" }
        p { "{project.description}" }
        nav { class: "project-nav",
            Link { to: Route::Timeline { id }, "Timeline" }
            " \u{b7} "
            Link { to: Route::Backlog { id }, "Backlog" }
            " \u{b7} "
            Link { to: Route::Kanban { id }, "Kanban" }
            " \u{b7} "
            Link { to: Route::IssueList { id }, "Issues" }
            " \u{b7} "
            Link { to: Route::EpicList { id }, "Epics" }
            " \u{b7} "
            Link { to: Route::WikiList { id }, "Wiki" }
            " \u{b7} "
            Link { to: Route::Search { id }, "Search" }
            " \u{b7} "
            Link { to: Route::ProjectSettings { id }, "Settings" }
        }
        h2 { "Members" }
        ul { class: "member-list",
            for m in project.members {
                li {
                    "{m.full_name_display}"
                    if let Some(role) = &m.role_name {
                        " \u{2014} {role}"
                    }
                }
            }
        }
    }
}

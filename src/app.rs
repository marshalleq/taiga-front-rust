use dioxus::prelude::*;

use crate::api;
use crate::pages::{
    backlog::Backlog, issues::IssueDetail, issues::IssueList, kanban::Kanban, login::Login,
    project_detail::ProjectDetail, projects::Projects,
};

const CSS: Asset = asset!("/assets/styles.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Login,
    #[route("/projects")]
    Projects,
    #[route("/projects/:id")]
    ProjectDetail { id: i64 },
    #[route("/projects/:id/backlog")]
    Backlog { id: i64 },
    #[route("/projects/:id/kanban")]
    Kanban { id: i64 },
    #[route("/projects/:id/issues")]
    IssueList { id: i64 },
    #[route("/projects/:id/issues/:issue_id")]
    IssueDetail { id: i64, issue_id: i64 },
}

#[component]
pub fn App() -> Element {
    let config = use_resource(api::load_runtime_config);

    rsx! {
        document::Link { rel: "stylesheet", href: CSS }
        match &*config.read() {
            Some(Ok(())) => rsx! { Router::<Route> {} },
            Some(Err(e)) => rsx! { p { class: "error", "Startup failed: {e}" } },
            None => rsx! { "Loading..." },
        }
    }
}

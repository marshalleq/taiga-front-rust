use dioxus::prelude::*;

use crate::api;
use crate::pages::{
    backlog::Backlog, discover::Discover, epics::EpicDetail, epics::EpicList, issues::IssueDetail,
    issues::IssueList, kanban::Kanban, login::Login, notifications::Notifications,
    profile::Profile, profile_timeline::ProfileTimeline, project_detail::ProjectDetail,
    project_settings::ProjectSettings, projects::Projects, search::Search, taskboard::Taskboard,
    timeline::Timeline, user_story_detail::UserStoryDetail, wiki::WikiDetail, wiki::WikiList,
};

const CSS: Asset = asset!("/assets/styles.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Login,
    #[layout(GlobalHeader)]
    #[route("/projects")]
    Projects,
    #[route("/projects/:id")]
    ProjectDetail { id: i64 },
    #[route("/projects/:id/timeline")]
    Timeline { id: i64 },
    #[route("/projects/:id/search")]
    Search { id: i64 },
    #[route("/projects/:id/backlog")]
    Backlog { id: i64 },
    #[route("/projects/:id/taskboard/:milestone_id")]
    Taskboard { id: i64, milestone_id: i64 },
    #[route("/projects/:id/kanban")]
    Kanban { id: i64 },
    #[route("/projects/:id/issues")]
    IssueList { id: i64 },
    #[route("/projects/:id/issues/:issue_id")]
    IssueDetail { id: i64, issue_id: i64 },
    #[route("/projects/:id/userstories/:us_id")]
    UserStoryDetail { id: i64, us_id: i64 },
    #[route("/projects/:id/epics")]
    EpicList { id: i64 },
    #[route("/projects/:id/epics/:epic_id")]
    EpicDetail { id: i64, epic_id: i64 },
    #[route("/projects/:id/wiki")]
    WikiList { id: i64 },
    #[route("/projects/:id/wiki/:wiki_id")]
    WikiDetail { id: i64, wiki_id: i64 },
    #[route("/projects/:id/settings")]
    ProjectSettings { id: i64 },
    #[route("/profile")]
    Profile,
    #[route("/profile/timeline/:id")]
    ProfileTimeline { id: i64 },
    #[route("/notifications")]
    Notifications,
    #[route("/discover")]
    Discover,
}

/// Shared top bar for every authenticated page (the login page opts out by
/// sitting outside this layout in the Route enum above).
#[component]
fn GlobalHeader() -> Element {
    let profile = use_resource(api::get_my_profile);
    let initial = match &*profile.read() {
        Some(Ok(p)) => p
            .full_name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string(),
        _ => "?".to_string(),
    };

    rsx! {
        header { class: "app-header",
            div { class: "app-header-inner",
                Link { to: Route::Projects, class: "app-logo",
                    span { class: "app-logo-mark", "T" }
                    span { "Taiga" }
                }
                nav { class: "app-header-nav",
                    Link { to: Route::Discover, "Discover" }
                    Link { to: Route::Notifications, "Notifications" }
                    Link { to: Route::Profile, class: "app-header-avatar", "{initial}" }
                }
            }
        }
        main { class: "page-content",
            Outlet::<Route> {}
        }
    }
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

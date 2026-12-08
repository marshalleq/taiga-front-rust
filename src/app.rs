use dioxus::prelude::*;

use crate::api;
use crate::icons::{
    IconBell, IconChevronDown, IconCollapse, IconCompass, IconEpics, IconFolder, IconHelpCircle,
    IconIssues, IconKanban, IconScrum, IconSearch, IconSettings, IconTeam, IconTimeline, IconWiki,
};
use crate::pages::{
    backlog::Backlog, dashboard::Dashboard, discover::Discover, epics::EpicDetail, epics::EpicList,
    issues::IssueDetail, issues::IssueList, kanban::Kanban, login::Login, new_project::NewProject,
    notifications::Notifications, profile::Profile, profile_timeline::ProfileTimeline,
    project_detail::ProjectDetail, project_detail::Timeline, project_settings::ProjectSettings,
    project_team::ProjectTeam, projects::Projects, search::Search, taskboard::Taskboard,
    user_story_detail::UserStoryDetail, wiki::WikiDetail, wiki::WikiList,
};

const CSS: Asset = asset!("/assets/styles.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/login")]
    Login,
    #[layout(GlobalHeader)]
    #[route("/")]
    Dashboard,
    #[route("/projects")]
    Projects,
    #[route("/projects/new")]
    NewProject,
    #[nest("/projects/:id")]
    #[layout(ProjectLayout)]
    #[route("/")]
    ProjectDetail { id: i64 },
    #[route("/timeline")]
    Timeline { id: i64 },
    #[route("/search")]
    Search { id: i64 },
    #[route("/backlog")]
    Backlog { id: i64 },
    #[route("/taskboard/:milestone_id")]
    Taskboard { id: i64, milestone_id: i64 },
    #[route("/kanban")]
    Kanban { id: i64 },
    #[route("/issues")]
    IssueList { id: i64 },
    #[route("/issues/:issue_id")]
    IssueDetail { id: i64, issue_id: i64 },
    #[route("/userstories/:us_id")]
    UserStoryDetail { id: i64, us_id: i64 },
    #[route("/epics")]
    EpicList { id: i64 },
    #[route("/epics/:epic_id")]
    EpicDetail { id: i64, epic_id: i64 },
    #[route("/wiki")]
    WikiList { id: i64 },
    #[route("/wiki/:wiki_id")]
    WikiDetail { id: i64, wiki_id: i64 },
    #[route("/team")]
    ProjectTeam { id: i64 },
    #[route("/settings")]
    ProjectSettings { id: i64 },
    #[end_layout]
    #[end_nest]
    #[route("/profile")]
    Profile,
    #[route("/profile/timeline/:id")]
    ProfileTimeline { id: i64 },
    #[route("/notifications")]
    Notifications,
    #[route("/discover")]
    Discover,
}

#[derive(Clone, Copy, PartialEq)]
enum OpenMenu {
    None,
    Projects,
    Help,
    Notifications,
    Profile,
}

/// Shared top bar for every authenticated page (the login page opts out by
/// sitting outside this layout in the Route enum above).
#[component]
fn GlobalHeader() -> Element {
    let profile = use_resource(api::get_my_profile);
    let my_projects = use_resource(api::list_projects);
    let notifications = use_resource(move || api::list_notifications(false));
    let mut open_menu = use_signal(|| OpenMenu::None);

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
    let full_name = match &*profile.read() {
        Some(Ok(p)) => p.full_name.clone(),
        _ => String::new(),
    };
    let unread_count = match &*notifications.read() {
        Some(Ok(list)) => list.iter().filter(|n| n.read.is_none()).count(),
        _ => 0,
    };

    let mut toggle = move |menu: OpenMenu| {
        open_menu.set(if open_menu() == menu {
            OpenMenu::None
        } else {
            menu
        });
    };
    let mut close = move || open_menu.set(OpenMenu::None);

    rsx! {
        header { class: "app-header",
            div { class: "app-header-inner",
                Link { to: Route::Dashboard, class: "app-logo",
                    span { class: "app-logo-mark", "T" }
                    span { "Taiga" }
                }
                nav { class: "app-header-nav",
                    div { class: "header-dropdown",
                        button {
                            class: "header-dropdown-trigger",
                            onclick: move |_| toggle(OpenMenu::Projects),
                            IconFolder {}
                            "Projects"
                        }
                        if open_menu() == OpenMenu::Projects {
                            div { class: "header-dropdown-menu",
                                match &*my_projects.read() {
                                    Some(Ok(list)) => rsx! {
                                        for p in list.clone() {
                                            Link {
                                                to: Route::ProjectDetail { id: p.id },
                                                onclick: move |_| close(),
                                                "{p.name}"
                                            }
                                        }
                                    },
                                    _ => rsx! {},
                                }
                                Link {
                                    to: Route::Projects,
                                    class: "header-dropdown-view-all",
                                    onclick: move |_| close(),
                                    "View all projects"
                                }
                            }
                        }
                    }
                    Link {
                        to: Route::Discover,
                        class: "header-icon-link",
                        title: "Discover trending projects",
                        IconCompass {}
                    }
                    div { class: "header-dropdown",
                        button {
                            class: "header-icon-link",
                            title: "Help",
                            onclick: move |_| toggle(OpenMenu::Help),
                            IconHelpCircle {}
                        }
                        if open_menu() == OpenMenu::Help {
                            div { class: "header-dropdown-menu",
                                a {
                                    href: "https://community.taiga.io/",
                                    target: "_blank",
                                    rel: "noopener",
                                    "Taiga Community"
                                }
                            }
                        }
                    }
                    div { class: "header-dropdown",
                        button {
                            class: "header-icon-link",
                            title: "Notifications",
                            onclick: move |_| toggle(OpenMenu::Notifications),
                            IconBell {}
                            if unread_count > 0 {
                                span { class: "header-badge", "{unread_count}" }
                            }
                        }
                        if open_menu() == OpenMenu::Notifications {
                            div { class: "header-dropdown-menu notifications-preview",
                                match &*notifications.read() {
                                    Some(Ok(list)) if !list.is_empty() => rsx! {
                                        for n in list.iter().take(5).cloned() {
                                            div {
                                                class: if n.read.is_none() { "notification-preview-item unread" } else { "notification-preview-item" },
                                                "{n.event_type} \u{b7} {n.created}"
                                            }
                                        }
                                    },
                                    Some(Ok(_)) => rsx! { p { class: "hint", "No notifications" } },
                                    _ => rsx! {},
                                }
                                Link {
                                    to: Route::Notifications,
                                    class: "header-dropdown-view-all",
                                    onclick: move |_| close(),
                                    "View all notifications"
                                }
                            }
                        }
                    }
                    div { class: "header-dropdown",
                        button {
                            class: "header-profile-trigger",
                            onclick: move |_| toggle(OpenMenu::Profile),
                            span { class: "app-header-avatar", "{initial}" }
                            IconChevronDown {}
                        }
                        if open_menu() == OpenMenu::Profile {
                            div { class: "header-dropdown-menu",
                                div { class: "header-dropdown-name", "{full_name}" }
                                Link {
                                    to: Route::Profile,
                                    onclick: move |_| close(),
                                    "Edit profile"
                                }
                                button {
                                    class: "header-dropdown-logout",
                                    onclick: move |_| {
                                        api::clear_token();
                                        navigator().push(Route::Login {});
                                    },
                                    "Logout"
                                }
                            }
                        }
                    }
                }
            }
        }
        main { class: "page-content",
            Outlet::<Route> {}
        }
    }
}

/// Shared left sidebar + content frame for every page scoped to one project
/// (the project overview, Epics, Kanban, Issues, Wiki, Team, Settings...),
/// mirroring the persistent project sidebar in real Taiga.
#[component]
fn ProjectLayout(id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let mut collapsed = use_signal(|| false);

    rsx! {
        div { class: if collapsed() { "project-page sidebar-collapsed" } else { "project-page" },
            aside { class: "project-sidebar",
                match &*project.read() {
                    Some(Ok(p)) => rsx! {
                        Link { to: Route::ProjectDetail { id }, class: "project-sidebar-header",
                            if let Some(url) = &p.logo_small_url {
                                img { class: "project-sidebar-logo", src: "{url}", alt: "" }
                            }
                            span { class: "project-sidebar-name", "{p.name}" }
                        }
                        nav { class: "project-sidebar-nav",
                            Link { to: Route::Timeline { id }, IconTimeline {} span { "Timeline" } }
                            if p.is_epics_activated {
                                Link { to: Route::EpicList { id }, IconEpics {} span { "Epics" } }
                            }
                            if p.is_backlog_activated {
                                Link { to: Route::Backlog { id }, IconScrum {} span { "Backlog" } }
                            }
                            if p.is_kanban_activated {
                                Link { to: Route::Kanban { id }, IconKanban {} span { "Kanban" } }
                            }
                            if p.is_issues_activated {
                                Link { to: Route::IssueList { id }, IconIssues {} span { "Issues" } }
                            }
                        }
                        div { class: "project-sidebar-bottom",
                            Link { to: Route::Search { id }, IconSearch {} span { "Search" } }
                            if p.is_wiki_activated {
                                Link { to: Route::WikiList { id }, IconWiki {} span { "Wiki" } }
                            }
                            Link { to: Route::ProjectTeam { id }, IconTeam {} span { "Team" } }
                            Link { to: Route::ProjectSettings { id }, IconSettings {} span { "Settings" } }
                            button {
                                class: "project-sidebar-collapse",
                                onclick: move |_| collapsed.toggle(),
                                IconCollapse {}
                                span { "Collapse menu" }
                            }
                        }
                    },
                    Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                    None => rsx! { p { "Loading..." } },
                }
            }
            div { class: "project-main-area",
                Outlet::<Route> {}
            }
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

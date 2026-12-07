use dioxus::prelude::*;

use crate::api::{self, DashboardItem, Project};
use crate::app::Route;
use crate::icons::{IconBadge, IconLike, IconPrivate, IconTeam, IconUser, IconWatch};

#[derive(Clone, Copy, PartialEq)]
enum ItemKind {
    Epic,
    UserStory,
    Task,
    Issue,
}

impl ItemKind {
    fn label(self) -> &'static str {
        match self {
            ItemKind::Epic => "Epic",
            ItemKind::UserStory => "User story",
            ItemKind::Task => "Task",
            ItemKind::Issue => "Issue",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FeedKind {
    WorkingOn,
    Watching,
}

struct DashboardData {
    working_on: Vec<(ItemKind, DashboardItem)>,
    watching: Vec<(ItemKind, DashboardItem)>,
    projects: Vec<Project>,
}

async fn load_dashboard(user_id: i64) -> Result<DashboardData, api::ApiError> {
    let mut working_on = Vec::new();
    working_on.extend(
        api::dashboard_assigned_epics(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Epic, i)),
    );
    working_on.extend(
        api::dashboard_assigned_userstories(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::UserStory, i)),
    );
    working_on.extend(
        api::dashboard_assigned_tasks(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Task, i)),
    );
    working_on.extend(
        api::dashboard_assigned_issues(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Issue, i)),
    );
    working_on.sort_by(|a, b| b.1.modified_date.cmp(&a.1.modified_date));

    let mut watching = Vec::new();
    watching.extend(
        api::dashboard_watched_epics(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Epic, i)),
    );
    watching.extend(
        api::dashboard_watched_userstories(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::UserStory, i)),
    );
    watching.extend(
        api::dashboard_watched_tasks(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Task, i)),
    );
    watching.extend(
        api::dashboard_watched_issues(user_id)
            .await?
            .into_iter()
            .map(|i| (ItemKind::Issue, i)),
    );
    watching.sort_by(|a, b| b.1.modified_date.cmp(&a.1.modified_date));

    let projects = api::list_projects().await?;

    Ok(DashboardData {
        working_on,
        watching,
        projects,
    })
}

#[component]
pub fn Dashboard() -> Element {
    // Not a general auth guard (none exists elsewhere in the app yet) - just
    // covers the one regression this page introduces: "/" used to be the
    // login form itself, now it's an authenticated page.
    if api::stored_token().is_none() {
        navigator().push(Route::Login {});
        return rsx! {};
    }

    let data = use_resource(move || async move {
        let me = api::get_my_profile().await?;
        load_dashboard(me.id).await
    });

    rsx! {
        div { class: "dashboard-page",
            h1 { "Projects Dashboard" }
            match &*data.read() {
                Some(Ok(d)) => rsx! {
                    div { class: "dashboard-grid",
                        div { class: "dashboard-column",
                            h2 { "Working on" }
                            if d.working_on.is_empty() {
                                p { class: "hint",
                                    "It feels empty, doesn't it? Start working with Taiga and you'll see here the stories, tasks and issues you are working on."
                                }
                            } else {
                                DashboardItemList { feed: FeedKind::WorkingOn, items: d.working_on.clone() }
                                p { class: "no-hidden-items", "You have no hidden items" }
                            }
                        }
                        div { class: "dashboard-column",
                            h2 { "Watching" }
                            if d.watching.is_empty() {
                                p { class: "hint",
                                    "Follow user stories, tasks, issues in your projects and be notified about their changes :)"
                                }
                            } else {
                                DashboardItemList { feed: FeedKind::Watching, items: d.watching.clone() }
                                p { class: "no-hidden-items", "You have no hidden items" }
                            }
                        }
                    }
                    div { class: "dashboard-sidebar",
                        for p in d.projects.clone() {
                            ProjectCard { project: p }
                        }
                        Link { to: Route::Projects, class: "manage-projects-btn", "Manage projects" }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn DashboardItemList(feed: FeedKind, items: Vec<(ItemKind, DashboardItem)>) -> Element {
    rsx! {
        ul { class: "dashboard-item-list",
            for (kind , item) in items {
                li {
                    if feed == FeedKind::WorkingOn {
                        ProjectLogo {
                            logo: item.project_extra_info.logo_small_url.clone(),
                            name: item.project_extra_info.name.clone(),
                        }
                    } else {
                        UserAvatar { info: item.assigned_to_extra_info.clone() }
                    }
                    div { class: "dashboard-item-data",
                        div { class: "dashboard-item-meta",
                            span { class: "dashboard-item-project", "{item.project_extra_info.name}" }
                            span { class: "dashboard-item-kind", "{kind.label()}" }
                            if let Some(status) = &item.status_extra_info {
                                span {
                                    class: "dashboard-item-status",
                                    style: "background:{api::safe_css_color(&status.color)}",
                                    "{status.name}"
                                }
                            }
                        }
                        div { class: "dashboard-item-title",
                            span { class: "dashboard-item-ref", "#{item.ref_num}" }
                            DashboardItemLink { kind, item: item.clone() }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DashboardItemLink(kind: ItemKind, item: DashboardItem) -> Element {
    let project = item.project;
    match kind {
        ItemKind::Epic => rsx! {
            Link { to: Route::EpicDetail { id: project, epic_id: item.id }, "{item.subject}" }
        },
        ItemKind::UserStory => rsx! {
            Link { to: Route::UserStoryDetail { id: project, us_id: item.id }, "{item.subject}" }
        },
        ItemKind::Issue => rsx! {
            Link { to: Route::IssueDetail { id: project, issue_id: item.id }, "{item.subject}" }
        },
        // shortcut: there's no standalone task-detail route yet, so a task
        // links to its project's Kanban board instead of the exact card.
        ItemKind::Task => rsx! {
            Link { to: Route::Kanban { id: project }, "{item.subject}" }
        },
    }
}

/// A small circular project logo, falling back to the project's initial
/// letter if there's no logo or the image fails to load.
#[component]
fn ProjectLogo(logo: Option<String>, name: String) -> Element {
    let mut failed = use_signal(|| false);
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    rsx! {
        div { class: "dashboard-avatar",
            if let Some(url) = logo.filter(|_| !failed()) {
                img { src: "{url}", alt: "", title: "{name}", onerror: move |_| failed.set(true) }
            } else {
                span { title: "{name}", "{initial}" }
            }
        }
    }
}

/// The assignee's avatar for a Watching row, or a generic placeholder when
/// the item has no assignee.
#[component]
fn UserAvatar(info: Option<api::DashboardUserInfo>) -> Element {
    let mut failed = use_signal(|| false);
    rsx! {
        div { class: "dashboard-avatar",
            if let Some(user) = &info {
                if let Some(url) = user.photo.clone().filter(|_| !failed()) {
                    img { src: "{url}", alt: "", title: "{user.full_name_display}", onerror: move |_| failed.set(true) }
                } else {
                    span { title: "{user.full_name_display}", IconUser {} }
                }
            } else {
                span { title: "Unassigned", IconUser {} }
            }
        }
    }
}

#[component]
fn ProjectCard(project: Project) -> Element {
    rsx! {
        div { class: "project-card",
            div { class: "project-card-header",
                Link { to: Route::ProjectDetail { id: project.id }, class: "project-card-logo",
                    ProjectLogo { logo: project.logo_small_url.clone(), name: project.name.clone() }
                }
                Link { to: Route::ProjectDetail { id: project.id }, class: "project-card-title",
                    "{project.name}"
                    if project.i_am_owner { span { class: "project-card-badge", title: "Project Owner", IconBadge {} } }
                }
            }
            p { class: "project-card-description", "{project.description}" }
            div { class: "project-card-stats",
                span { title: "Fans", IconLike {} "{project.total_fans}" }
                span { title: "Watchers", IconWatch {} "{project.total_watchers}" }
                span { title: "Members", IconTeam {} "{project.members.len()}" }
                if project.is_private { span { class: "project-card-lock", title: "Private project", IconPrivate {} } }
            }
        }
    }
}

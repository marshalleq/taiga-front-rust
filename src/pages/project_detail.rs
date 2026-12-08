use dioxus::prelude::*;

use crate::api::{self, Membership, ProjectDetail as ProjectDetailData, TimelineEntry};
use crate::icons::{IconBadge, IconLike, IconPrivate, IconUser, IconWatch};

#[component]
pub fn ProjectDetail(id: i64) -> Element {
    let detail = use_resource(move || async move { api::get_project(id).await });
    let timeline = use_resource(move || async move { api::get_project_timeline(id).await });
    let timeline_value = match &*timeline.read() {
        Some(Ok(list)) => Some(Ok(list.clone())),
        Some(Err(e)) => Some(Err(e.clone())),
        None => None,
    };

    rsx! {
        div { class: "project-home",
            match &*detail.read() {
                Some(Ok(p)) => rsx! {
                    ProjectOverview { project: p.clone(), timeline: timeline_value.clone() }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

/// Real Taiga's `/project/:slug/timeline` is the same template as the bare
/// project page (`project.jade` renders both; only the active nav section
/// differs), so this is a thin alias rather than a separate view.
#[component]
pub fn Timeline(id: i64) -> Element {
    rsx! { ProjectDetail { id } }
}

#[component]
fn ProjectOverview(
    project: ProjectDetailData,
    timeline: Option<Result<Vec<TimelineEntry>, api::ApiError>>,
) -> Element {
    rsx! {
        div { class: "project-overview",
            div { class: "project-overview-main",
                div { class: "project-overview-header",
                    if let Some(url) = &project.logo_small_url {
                        img { class: "project-overview-logo", src: "{url}", alt: "" }
                    }
                    h1 { class: "project-overview-title",
                        "{project.name}"
                        if project.is_private { span { class: "project-overview-lock", title: "Private project", IconPrivate {} } }
                    }
                    span { class: "project-overview-stat", IconLike {} "{project.total_fans}" }
                    span { class: "project-overview-stat", IconWatch {} "{project.total_watchers}" }
                }
                p { class: "project-overview-description", "{project.description}" }
                h2 { "Activity" }
                match timeline {
                    Some(Ok(entries)) => rsx! { TimelineList { entries } },
                    Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                    None => rsx! { p { "Loading..." } },
                }
            }
            div { class: "project-team-panel",
                h2 { "Team" }
                div { class: "project-team-avatars",
                    for m in project.members {
                        MemberAvatar { member: m, owner_id: project.owner.id }
                    }
                }
            }
        }
    }
}

#[component]
fn TimelineList(entries: Vec<TimelineEntry>) -> Element {
    if entries.is_empty() {
        return rsx! { p { "Nothing has happened here yet." } };
    }
    rsx! {
        ul { class: "timeline-list",
            for e in entries {
                li { key: "{e.id}",
                    span { class: "event-type", "{e.event_type}" }
                    " \u{b7} {e.created}"
                }
            }
        }
    }
}

#[component]
pub fn MemberAvatar(member: Membership, owner_id: i64) -> Element {
    let mut failed = use_signal(|| false);
    rsx! {
        div { class: "member-avatar", title: "{member.full_name_display}",
            if let Some(url) = member.photo.clone().filter(|_| !failed()) {
                img { src: "{url}", alt: "", onerror: move |_| failed.set(true) }
            } else {
                IconUser {}
            }
            if member.id == owner_id {
                span { class: "member-avatar-badge", title: "Project Owner", IconBadge {} }
            }
        }
    }
}

use dioxus::prelude::*;

use crate::api::{self, Milestone, UserStory};

#[component]
pub fn Backlog(id: i64) -> Element {
    let milestones = use_resource(move || async move { api::list_milestones(id).await });
    let stories = use_resource(move || async move { api::list_backlog_user_stories(id).await });

    rsx! {
        div { class: "backlog-page",
            h1 { "Backlog" }
            h2 { "Sprints" }
            match &*milestones.read() {
                Some(Ok(list)) => rsx! { SprintList { milestones: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Unscheduled stories" }
            match &*stories.read() {
                Some(Ok(list)) => rsx! { StoryList { stories: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn SprintList(milestones: Vec<Milestone>) -> Element {
    if milestones.is_empty() {
        return rsx! { p { "No sprints yet." } };
    }
    rsx! {
        ul { class: "sprint-list",
            for m in milestones {
                li {
                    strong { "{m.name}" }
                    " ({m.estimated_start} \u{2192} {m.estimated_finish})"
                    if m.closed {
                        span { class: "status-badge", style: "background:#888", "closed" }
                    }
                }
            }
        }
    }
}

#[component]
fn StoryList(stories: Vec<UserStory>) -> Element {
    if stories.is_empty() {
        return rsx! { p { "No unscheduled stories." } };
    }
    rsx! {
        ul { class: "story-list",
            for s in stories {
                li {
                    span { class: "ref", "#{s.ref_}" }
                    " {s.subject} "
                    if let Some(info) = &s.status_extra_info {
                        span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
                    }
                }
            }
        }
    }
}

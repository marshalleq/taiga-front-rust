use dioxus::prelude::*;

use crate::api::{self, Milestone, UserStory};
use crate::app::Route;

#[component]
pub fn Backlog(id: i64) -> Element {
    let milestones = use_resource(move || async move { api::list_milestones(id).await });
    let mut stories = use_resource(move || async move { api::list_backlog_user_stories(id).await });
    let mut new_subject = use_signal(String::new);

    let add_story = move |_| {
        let subject = new_subject();
        if subject.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_user_story(id, &subject, None).await.is_ok() {
                new_subject.set(String::new());
                stories.restart();
            }
        });
    };

    rsx! {
        div { class: "backlog-page",
            h1 { "Backlog" }
            h2 { "Sprints" }
            match &*milestones.read() {
                Some(Ok(list)) => rsx! { SprintList { milestones: list.clone(), project_id: id } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Unscheduled stories" }
            p { class: "hint", "Drag a story onto another to reorder it." }
            match &*stories.read() {
                Some(Ok(list)) => rsx! {
                    StoryList {
                        stories: list.clone(),
                        project_id: id,
                        on_changed: move |_| { stories.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-story",
                input {
                    placeholder: "New story subject",
                    value: "{new_subject}",
                    oninput: move |e| new_subject.set(e.value()),
                }
                button { onclick: add_story, "Add story" }
            }
        }
    }
}

#[component]
fn SprintList(milestones: Vec<Milestone>, project_id: i64) -> Element {
    if milestones.is_empty() {
        return rsx! { p { "No sprints yet." } };
    }
    rsx! {
        ul { class: "sprint-list",
            for m in milestones {
                li {
                    Link { to: Route::Taskboard { id: project_id, milestone_id: m.id },
                        strong { "{m.name}" }
                    }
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
fn StoryList(stories: Vec<UserStory>, project_id: i64, on_changed: EventHandler<()>) -> Element {
    if stories.is_empty() {
        return rsx! { p { "No unscheduled stories." } };
    }
    let mut dragging = use_signal(|| None::<i64>);

    rsx! {
        ul { class: "story-list",
            for (index , s) in stories.iter().enumerate() {
                li {
                    key: "{s.id}",
                    draggable: "true",
                    ondragstart: {
                        let story_id = s.id;
                        move |_| dragging.set(Some(story_id))
                    },
                    ondragover: move |e| e.prevent_default(),
                    ondrop: move |e| {
                        e.prevent_default();
                        if let Some(dragged_id) = dragging() {
                            spawn(async move {
                                let patch = serde_json::json!({ "backlog_order": index });
                                let _ = api::update_user_story(dragged_id, patch).await;
                                on_changed.call(());
                            });
                        }
                        dragging.set(None);
                    },
                    span { class: "drag-handle", "\u{2630}" }
                    Link { to: Route::UserStoryDetail { id: project_id, us_id: s.id },
                        span { class: "ref", "#{s.ref_}" }
                        " {s.subject}"
                    }
                    if let Some(info) = &s.status_extra_info {
                        span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
                    }
                }
            }
        }
    }
}

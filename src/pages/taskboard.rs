use dioxus::prelude::*;
use std::collections::HashMap;

use crate::api::{self, MilestoneNestedStory, NamedStatus, Task};
use crate::app::Route;

#[component]
pub fn Taskboard(id: i64, milestone_id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let milestone = use_resource(move || async move { api::get_milestone(milestone_id).await });
    let mut tasks =
        use_resource(move || async move { api::list_tasks_for_milestone(milestone_id).await });

    rsx! {
        div { class: "taskboard-page",
            h1 { "Taskboard" }
            p { class: "hint", "Drag a task card to another column to change its status." }
            match (&*project.read(), &*milestone.read(), &*tasks.read()) {
                (Some(Ok(p)), Some(Ok(m)), Some(Ok(t))) => rsx! {
                    TaskboardBody {
                        project_id: id,
                        statuses: p.task_statuses.clone(),
                        stories: m.user_stories.clone(),
                        tasks: t.clone(),
                        on_changed: move |_| { tasks.restart(); },
                    }
                },
                (Some(Err(e)), _, _) | (_, Some(Err(e)), _) | (_, _, Some(Err(e))) => {
                    rsx! { p { class: "error", "{e}" } }
                }
                _ => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn TaskboardBody(
    project_id: i64,
    statuses: Vec<NamedStatus>,
    stories: Vec<MilestoneNestedStory>,
    tasks: Vec<Task>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut ordered = statuses;
    ordered.sort_by_key(|s| s.order);
    let dragging = use_signal(|| None::<i64>);

    let mut by_story: HashMap<Option<i64>, Vec<Task>> = HashMap::new();
    for t in tasks {
        by_story.entry(t.user_story).or_default().push(t);
    }

    rsx! {
        for story in &stories {
            TaskboardRow {
                project_id,
                statuses: ordered.clone(),
                title: format!("#{} {}", story.ref_, story.subject),
                tasks: by_story.remove(&Some(story.id)).unwrap_or_default(),
                dragging,
                on_changed,
            }
        }
        TaskboardRow {
            project_id,
            statuses: ordered.clone(),
            title: "No user story".to_string(),
            tasks: by_story.remove(&None).unwrap_or_default(),
            dragging,
            on_changed,
        }
    }
}

#[component]
fn TaskboardRow(
    project_id: i64,
    statuses: Vec<NamedStatus>,
    title: String,
    tasks: Vec<Task>,
    dragging: Signal<Option<i64>>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut by_status: HashMap<i64, Vec<Task>> = HashMap::new();
    for t in tasks {
        by_status.entry(t.status).or_default().push(t);
    }

    rsx! {
        div { class: "taskboard-row",
            h3 { "{title}" }
            div { class: "kanban-board",
                for status in &statuses {
                    TaskboardColumn {
                        status: status.clone(),
                        cards: by_status.remove(&status.id).unwrap_or_default(),
                        project_id,
                        dragging,
                        on_changed,
                    }
                }
            }
        }
    }
}

#[component]
fn TaskboardColumn(
    status: NamedStatus,
    cards: Vec<Task>,
    project_id: i64,
    dragging: Signal<Option<i64>>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut dragging = dragging;
    let status_id = status.id;

    rsx! {
        div {
            class: "kanban-column",
            ondragover: move |e| e.prevent_default(),
            ondrop: move |e| {
                e.prevent_default();
                if let Some(dragged_id) = dragging() {
                    spawn(async move {
                        let patch = serde_json::json!({ "status": status_id });
                        let _ = api::update_task(dragged_id, patch).await;
                        on_changed.call(());
                    });
                }
                dragging.set(None);
            },
            h3 { style: "border-color:{api::safe_css_color(&status.color)}", "{status.name}" }
            ul {
                for t in cards {
                    li {
                        key: "{t.id}",
                        draggable: "true",
                        ondragstart: {
                            let task_id = t.id;
                            move |_| dragging.set(Some(task_id))
                        },
                        if let Some(us_id) = t.user_story {
                            Link {
                                to: Route::UserStoryDetail { id: project_id, us_id },
                                "#{t.ref_} {t.subject}"
                            }
                        } else {
                            "#{t.ref_} {t.subject}"
                        }
                    }
                }
            }
        }
    }
}

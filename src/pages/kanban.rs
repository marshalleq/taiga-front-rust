use dioxus::prelude::*;
use std::collections::HashMap;

use crate::api::{self, UsStatus, UserStory};
use crate::app::Route;

#[component]
pub fn Kanban(id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let mut stories = use_resource(move || async move { api::list_kanban_user_stories(id).await });

    rsx! {
        div { class: "kanban-page",
            h1 { "Kanban" }
            p { class: "hint", "Drag a card to another column to change its status." }
            match (&*project.read(), &*stories.read()) {
                (Some(Ok(p)), Some(Ok(list))) => rsx! {
                    KanbanBoard {
                        statuses: p.us_statuses.clone(),
                        stories: list.clone(),
                        project_id: id,
                        on_changed: move |_| { stories.restart(); },
                    }
                },
                (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { p { class: "error", "{e}" } },
                _ => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn KanbanBoard(
    statuses: Vec<UsStatus>,
    stories: Vec<UserStory>,
    project_id: i64,
    on_changed: EventHandler<()>,
) -> Element {
    let mut by_status: HashMap<i64, Vec<UserStory>> = HashMap::new();
    for s in stories {
        by_status.entry(s.status).or_default().push(s);
    }
    let mut ordered = statuses;
    ordered.sort_by_key(|s| s.order);
    let dragging = use_signal(|| None::<i64>);

    rsx! {
        div { class: "kanban-board",
            for status in ordered {
                KanbanColumn {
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

#[component]
fn KanbanColumn(
    status: UsStatus,
    cards: Vec<UserStory>,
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
                        let _ = api::update_user_story(dragged_id, patch).await;
                        on_changed.call(());
                    });
                }
                dragging.set(None);
            },
            h3 { style: "border-color:{api::safe_css_color(&status.color)}", "{status.name}" }
            ul {
                for s in cards {
                    li {
                        key: "{s.id}",
                        draggable: "true",
                        ondragstart: {
                            let story_id = s.id;
                            move |_| dragging.set(Some(story_id))
                        },
                        Link { to: Route::UserStoryDetail { id: project_id, us_id: s.id },
                            "#{s.ref_} {s.subject}"
                        }
                    }
                }
            }
        }
    }
}

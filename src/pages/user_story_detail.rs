use dioxus::prelude::*;

use crate::api::{self, Task, UserStoryDetail as UserStoryDetailData};
use crate::app::Route;

#[component]
pub fn UserStoryDetail(id: i64, us_id: i64) -> Element {
    let mut story = use_resource(move || async move { api::get_user_story(us_id).await });

    rsx! {
        div { class: "userstory-detail-page",
            Link { to: Route::Backlog { id }, "\u{2190} Back to backlog" }
            match &*story.read() {
                Some(Ok(s)) => rsx! {
                    UserStoryDetailView {
                        story: s.clone(),
                        project_id: id,
                        on_changed: move |_| { story.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn UserStoryDetailView(
    story: UserStoryDetailData,
    project_id: i64,
    on_changed: EventHandler<()>,
) -> Element {
    let nav = use_navigator();
    let project = use_resource(move || async move { api::get_project(project_id).await });
    let mut subject = use_signal(|| story.subject.clone());
    let mut description = use_signal(|| story.description.clone());
    let mut error = use_signal(|| None::<String>);
    let story_id = story.id;
    let current_status = story.status;

    let save = move |_| {
        let subj = subject();
        let desc = description();
        spawn(async move {
            let patch = serde_json::json!({ "subject": subj, "description": desc });
            match api::update_user_story(story_id, patch).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    let delete = move |_| {
        spawn(async move {
            if api::delete_user_story(story_id).await.is_ok() {
                nav.push(Route::Backlog { id: project_id });
            }
        });
    };

    rsx! {
        h1 { "#{story.ref_} {story.subject}" }
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        div { class: "field",
            label { "Subject" }
            input {
                value: "{subject}",
                oninput: move |e| subject.set(e.value()),
            }
        }
        div { class: "field",
            label { "Description" }
            textarea {
                value: "{description}",
                oninput: move |e| description.set(e.value()),
            }
        }
        div { class: "field",
            label { "Status" }
            match &*project.read() {
                Some(Ok(p)) => {
                    let statuses = p.us_statuses.clone();
                    rsx! {
                        select {
                            onchange: move |e| {
                                if let Ok(status_id) = e.value().parse::<i64>() {
                                    spawn(async move {
                                        let patch = serde_json::json!({ "status": status_id });
                                        let _ = api::update_user_story(story_id, patch).await;
                                        on_changed.call(());
                                    });
                                }
                            },
                            for s in statuses {
                                option { value: "{s.id}", selected: s.id == current_status, "{s.name}" }
                            }
                        }
                    }
                }
                _ => rsx! {},
            }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
            button { class: "danger", onclick: delete, "Delete story" }
        }
        TaskSection { project_id, user_story_id: story.id }
        CommentSection { kind: "userstory", resource_id: story.id }
    }
}

#[component]
fn TaskSection(project_id: i64, user_story_id: i64) -> Element {
    let mut tasks = use_resource(move || async move { api::list_tasks_for_story(user_story_id).await });
    let mut new_subject = use_signal(String::new);

    let add_task = move |_| {
        let subject = new_subject();
        if subject.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_task(project_id, user_story_id, &subject, None)
                .await
                .is_ok()
            {
                new_subject.set(String::new());
                tasks.restart();
            }
        });
    };

    rsx! {
        div { class: "task-section",
            h2 { "Tasks" }
            match &*tasks.read() {
                Some(Ok(list)) => rsx! {
                    ul { class: "task-list",
                        for t in list.clone() {
                            TaskRow { task: t, on_changed: move |_| tasks.restart() }
                        }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-task",
                input {
                    placeholder: "New task subject",
                    value: "{new_subject}",
                    oninput: move |e| new_subject.set(e.value()),
                }
                button { onclick: add_task, "Add task" }
            }
        }
    }
}

#[component]
fn TaskRow(task: Task, on_changed: EventHandler<()>) -> Element {
    let task_id = task.id;
    let toggle_closed = move |_| {
        let new_value = !task.is_closed;
        spawn(async move {
            let _ = api::update_task(task_id, serde_json::json!({ "is_closed": new_value })).await;
            on_changed.call(());
        });
    };
    let delete = move |_| {
        spawn(async move {
            let _ = api::delete_task(task_id).await;
            on_changed.call(());
        });
    };

    rsx! {
        li { class: if task.is_closed { "task-closed" } else { "" },
            span { class: "ref", "#{task.ref_}" }
            " {task.subject} "
            if let Some(info) = &task.status_extra_info {
                span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
            }
            button { onclick: toggle_closed, if task.is_closed { "Reopen" } else { "Close" } }
            button { class: "danger", onclick: delete, "Delete" }
        }
    }
}

#[component]
pub fn CommentSection(kind: &'static str, resource_id: i64) -> Element {
    let mut comments = use_resource(move || async move { api::list_comments(kind, resource_id).await });
    let mut new_comment = use_signal(String::new);

    let add_comment = move |_| {
        let text = new_comment();
        if text.trim().is_empty() {
            return;
        }
        spawn(async move {
            let patch = serde_json::json!({ "comment": text });
            let result = match kind {
                "userstory" => api::update_user_story(resource_id, patch).await.map(|_| ()),
                "task" => api::update_task(resource_id, patch).await.map(|_| ()),
                "issue" => api::update_issue(resource_id, patch).await.map(|_| ()),
                _ => Ok(()),
            };
            if result.is_ok() {
                new_comment.set(String::new());
                comments.restart();
            }
        });
    };

    rsx! {
        div { class: "comment-section",
            h2 { "Comments" }
            match &*comments.read() {
                Some(Ok(list)) => rsx! {
                    ul { class: "comment-list",
                        for c in list.clone() {
                            li {
                                strong { "{c.user.name.clone().unwrap_or_default()}" }
                                " \u{b7} {c.created_at} "
                                // comment_html is already bleach-sanitized server-side (allowlisted
                                // tags/attributes, no script/style/iframe/svg, no event handlers,
                                // javascript: URLs blocked — see taiga-back's mdrender/service.py);
                                // this isn't rendering untrusted input, it's the same trust boundary
                                // the AngularJS frontend uses for this exact field.
                                div { dangerous_inner_html: "{c.comment_html}" }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-comment",
                textarea {
                    placeholder: "Add a comment\u{2026}",
                    value: "{new_comment}",
                    oninput: move |e| new_comment.set(e.value()),
                }
                button { onclick: add_comment, "Comment" }
            }
        }
    }
}

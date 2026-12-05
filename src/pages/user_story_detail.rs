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
    let mut tags = use_signal(|| {
        story
            .tags
            .iter()
            .map(api::tag_name)
            .collect::<Vec<_>>()
            .join(", ")
    });
    let mut error = use_signal(|| None::<String>);
    let story_id = story.id;
    let current_status = story.status;

    let save = move |_| {
        let subj = subject();
        let desc = description();
        let tag_list: Vec<String> = tags()
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        spawn(async move {
            let patch =
                serde_json::json!({ "subject": subj, "description": desc, "tags": tag_list });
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
            label { "Tags" }
            input {
                placeholder: "comma, separated, tags",
                value: "{tags}",
                oninput: move |e| tags.set(e.value()),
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
        h2 { "Points" }
        RolePointsSection {
            project_id,
            story_id: story.id,
            points: story.points.clone(),
            on_changed,
        }
        TaskSection { project_id, user_story_id: story.id }
        h2 { "Custom fields" }
        CustomAttributesValuesSection { kind: "userstory", project_id, resource_id: story.id }
        h2 { "Attachments" }
        AttachmentsSection { project_id, user_story_id: story.id }
        CommentSection { kind: "userstory", resource_id: story.id }
        HistorySection { kind: "userstory", resource_id: story.id }
    }
}

/// `points` is `{role_id: points_id}`, one entry per computable role
/// (taiga-back auto-creates a `RolePoints` row for each on first save).
/// Each dropdown PATCHes just its own `{role_id: points_id}` entry -
/// taiga-back's role-points save loop only touches the roles present in
/// the submitted dict, leaving every other role's estimate untouched.
#[component]
fn RolePointsSection(
    project_id: i64,
    story_id: i64,
    points: std::collections::HashMap<String, Option<i64>>,
    on_changed: EventHandler<()>,
) -> Element {
    let roles = use_resource(move || async move { api::list_role_details(project_id).await });
    let point_defs = use_resource(move || async move { api::list_points(project_id).await });

    if points.is_empty() {
        return rsx! { p { class: "hint", "No computable roles on this project." } };
    }

    let roles_val = roles.read().clone();
    let point_defs_val = point_defs.read().clone();
    match (&roles_val, &point_defs_val) {
        (Some(Ok(role_list)), Some(Ok(defs))) => rsx! {
            ul { class: "role-points-list",
                for (role_id , points_id) in points {
                    RolePointsRow {
                        story_id,
                        role_id: role_id.parse::<i64>().unwrap_or_default(),
                        role_name: role_list
                            .iter()
                            .find(|r| r.id.to_string() == role_id)
                            .map(|r| r.name.clone())
                            .unwrap_or(role_id),
                        current: points_id,
                        options: defs.clone(),
                        on_changed,
                    }
                }
            }
        },
        (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { p { class: "error", "{e}" } },
        _ => rsx! { p { "Loading..." } },
    }
}

#[component]
fn RolePointsRow(
    story_id: i64,
    role_id: i64,
    role_name: String,
    current: Option<i64>,
    options: Vec<api::PointsDef>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut error = use_signal(|| None::<String>);

    let pick = move |e: Event<FormData>| {
        let Ok(points_id) = e.value().parse::<i64>() else {
            return;
        };
        spawn(async move {
            let patch = serde_json::json!({ "points": { role_id.to_string(): points_id } });
            match api::update_user_story(story_id, patch).await {
                Ok(_) => on_changed.call(()),
                Err(err) => error.set(Some(err.0)),
            }
        });
    };

    rsx! {
        li {
            label { "{role_name}" }
            if let Some(e) = error() {
                span { class: "error", " {e}" }
            }
            select {
                onchange: pick,
                for opt in options {
                    option {
                        value: "{opt.id}",
                        selected: current == Some(opt.id),
                        "{opt.name}"
                    }
                }
            }
        }
    }
}

/// `kind` is one of "userstory", "issue", "epic" - "task" is left out
/// since there's no task detail page yet to attach a values form to.
#[component]
fn AttachmentsSection(project_id: i64, user_story_id: i64) -> Element {
    let mut attachments =
        use_resource(
            move || async move { api::list_us_attachments(project_id, user_story_id).await },
        );
    let mut error = use_signal(|| None::<String>);

    let on_file_change = move |e: FormEvent| {
        let files = e.files();
        let Some(file) = files.into_iter().next() else {
            return;
        };
        spawn(async move {
            let content_type = file.content_type().unwrap_or_default();
            let name = file.name();
            match file.read_bytes().await {
                Ok(bytes) => {
                    match api::upload_us_attachment(
                        project_id,
                        user_story_id,
                        &name,
                        &content_type,
                        &bytes,
                    )
                    .await
                    {
                        Ok(_) => attachments.restart(),
                        Err(e) => error.set(Some(e.0)),
                    }
                }
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        match &*attachments.read() {
            Some(Ok(list)) => rsx! {
                AttachmentList {
                    attachments: list.clone(),
                    on_changed: move |_| { attachments.restart(); },
                }
            },
            Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
            None => rsx! { p { "Loading..." } },
        }
        input { r#type: "file", onchange: on_file_change }
    }
}

#[component]
fn AttachmentList(attachments: Vec<api::Attachment>, on_changed: EventHandler<()>) -> Element {
    if attachments.is_empty() {
        return rsx! { p { class: "hint", "No attachments yet." } };
    }
    rsx! {
        ul { class: "attachment-list",
            for a in attachments {
                AttachmentRow { attachment: a, on_changed }
            }
        }
    }
}

#[component]
fn AttachmentRow(attachment: api::Attachment, on_changed: EventHandler<()>) -> Element {
    let id = attachment.id;
    let remove = move |_| {
        spawn(async move {
            if api::delete_us_attachment(id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            a { href: "{attachment.url}", target: "_blank", "{attachment.name}" }
            span { class: "hint", " ({attachment.size} bytes)" }
            button { class: "danger", onclick: remove, "Remove" }
        }
    }
}

#[component]
pub fn CustomAttributesValuesSection(
    kind: &'static str,
    project_id: i64,
    resource_id: i64,
) -> Element {
    let attrs =
        use_resource(move || async move { api::list_custom_attributes(kind, project_id).await });
    let mut values =
        use_resource(
            move || async move { api::get_custom_attributes_values(kind, resource_id).await },
        );

    let result = match (&*attrs.read(), &*values.read()) {
        (Some(Ok(defs)), Some(Ok(v))) => {
            if defs.is_empty() {
                rsx! { p { class: "hint", "No custom fields defined for this project." } }
            } else {
                rsx! {
                    CustomAttributesValuesForm {
                        kind,
                        resource_id,
                        defs: defs.clone(),
                        attributes_values: v.attributes_values.clone(),
                        version: v.version,
                        on_changed: move |_| { values.restart(); },
                    }
                }
            }
        }
        (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { p { class: "error", "{e}" } },
        _ => rsx! { p { "Loading..." } },
    };
    result
}

#[component]
fn CustomAttributesValuesForm(
    kind: &'static str,
    resource_id: i64,
    defs: Vec<api::CustomAttributeDef>,
    attributes_values: serde_json::Value,
    version: i64,
    on_changed: EventHandler<()>,
) -> Element {
    let mut fields = use_signal(|| {
        let mut m = std::collections::HashMap::new();
        for d in &defs {
            let raw = attributes_values.get(d.id.to_string());
            let text = match raw {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(serde_json::Value::Bool(b)) => b.to_string(),
                Some(serde_json::Value::Number(n)) => n.to_string(),
                _ => String::new(),
            };
            m.insert(d.id, text);
        }
        m
    });
    let mut error = use_signal(|| None::<String>);

    let save = {
        let defs = defs.clone();
        move |_| {
            let defs = defs.clone();
            let current = fields();
            spawn(async move {
                let mut map = serde_json::Map::new();
                for d in &defs {
                    let text = current.get(&d.id).cloned().unwrap_or_default();
                    let value = match d.type_.as_str() {
                        "checkbox" => serde_json::Value::Bool(text == "true"),
                        "number" => text
                            .parse::<f64>()
                            .map(|n| serde_json::json!(n))
                            .unwrap_or(serde_json::Value::Null),
                        _ => serde_json::Value::String(text),
                    };
                    map.insert(d.id.to_string(), value);
                }
                match api::update_custom_attributes_values(
                    kind,
                    resource_id,
                    serde_json::Value::Object(map),
                    version,
                )
                .await
                {
                    Ok(_) => on_changed.call(()),
                    Err(e) => error.set(Some(e.0)),
                }
            });
        }
    };

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        for d in &defs {
            CustomFieldInput {
                key: "{d.id}",
                def: d.clone(),
                value: fields().get(&d.id).cloned().unwrap_or_default(),
                on_input: move |(id, v)| { fields.write().insert(id, v); },
            }
        }
        div { class: "actions",
            button { onclick: save, "Save custom fields" }
        }
    }
}

#[component]
fn CustomFieldInput(
    def: api::CustomAttributeDef,
    value: String,
    on_input: EventHandler<(i64, String)>,
) -> Element {
    let id = def.id;
    rsx! {
        div { class: "field",
            label { "{def.name}" }
            if def.type_ == "checkbox" {
                input {
                    r#type: "checkbox",
                    checked: value == "true",
                    onchange: move |e| on_input.call((id, e.checked().to_string())),
                }
            } else if def.type_ == "multiline" || def.type_ == "richtext" {
                textarea {
                    value: "{value}",
                    oninput: move |e| on_input.call((id, e.value())),
                }
            } else {
                input {
                    r#type: if def.type_ == "date" { "date" } else if def.type_ == "number" { "number" } else if def.type_ == "url" { "url" } else { "text" },
                    value: "{value}",
                    oninput: move |e| on_input.call((id, e.value())),
                }
            }
        }
    }
}

#[component]
fn TaskSection(project_id: i64, user_story_id: i64) -> Element {
    let mut tasks =
        use_resource(move || async move { api::list_tasks_for_story(user_story_id).await });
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
    let mut comments =
        use_resource(move || async move { api::list_comments(kind, resource_id).await });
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

#[component]
pub fn HistorySection(kind: &'static str, resource_id: i64) -> Element {
    let history = use_resource(move || async move { api::list_history(kind, resource_id).await });

    rsx! {
        div { class: "history-section",
            h2 { "History" }
            match &*history.read() {
                Some(Ok(list)) => rsx! {
                    ul { class: "comment-list",
                        for h in list.clone() {
                            li {
                                strong { "{h.user.name.clone().unwrap_or_default()}" }
                                " \u{b7} {h.created_at}"
                                if !h.comment_html.is_empty() {
                                    div { dangerous_inner_html: "{h.comment_html}" }
                                } else if let Some(changed) = h.values_diff.as_object() {
                                    p { class: "hint",
                                        "Changed: {changed.keys().cloned().collect::<Vec<_>>().join(\", \")}"
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

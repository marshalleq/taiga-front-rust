use dioxus::prelude::*;

use crate::api::TimelineEntry;
use crate::app::Route;
use crate::icons::IconUser;

const VALID_DIFF_FIELDS: &[&str] = &[
    "status",
    "subject",
    "description_diff",
    "assigned_users",
    "assigned_to",
    "points",
    "severity",
    "priority",
    "type",
    "attachments",
    "is_iocaine",
    "content_diff",
    "name",
    "estimated_finish",
    "estimated_start",
    "blocked",
    "moveInBacklog",
    "milestone",
    "color",
    "due_date",
    "due_date_reason",
];

fn field_label(key: &str) -> String {
    match key {
        "status" => "Status".into(),
        "subject" => "Subject".into(),
        "description_diff" => "Description".into(),
        "assigned_to" => "Assigned to".into(),
        "assigned_users" => "Assigned users".into(),
        "points" => "Points".into(),
        "severity" => "Severity".into(),
        "priority" => "Priority".into(),
        "type" => "Type".into(),
        "is_iocaine" => "Iocaine".into(),
        "blocked" => "Is blocked".into(),
        "color" => "Color".into(),
        "due_date" => "Due date".into(),
        "due_date_reason" => "Due date reason".into(),
        "milestone" | "moveInBacklog" => "Sprint".into(),
        "attachments" => "Attachments".into(),
        "content_diff" => "Content".into(),
        "name" => "Name".into(),
        "estimated_finish" => "Estimated finish".into(),
        "estimated_start" => "Estimated start".into(),
        other => {
            let mut s = other.replace('_', " ");
            if let Some(first) = s.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            s
        }
    }
}

/// "userstories.userstory.change" -> ("userstory", "change").
fn event_parts(event_type: &str) -> (&str, &str) {
    let mut parts = event_type.split('.');
    let _section = parts.next().unwrap_or("");
    let obj = parts.next().unwrap_or("");
    let action = parts.next().unwrap_or("");
    (obj, action)
}

fn diff_value(value: &serde_json::Value, key: &str) -> Option<String> {
    match value {
        serde_json::Value::Null => {
            if key == "assigned_to" || key == "assigned_users" {
                Some("Unassigned".to_string())
            } else {
                Some("none".to_string())
            }
        }
        serde_json::Value::String(s) if s.is_empty() => Some("none".to_string()),
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// One row to render: a change event fans out into one row per changed
/// field (matching upstream's user-timeline.service.coffee, which treats
/// a diff on 2 fields as 2 separate timeline entries), everything else is
/// a single row.
#[derive(Clone)]
struct Row {
    key: String,
    entry: TimelineEntry,
    diff_key: Option<String>,
}

/// Mirrors upstream's `_isInValidTimeline` filter: without it, a
/// project's real activity gets buried under internal bookkeeping diffs
/// (`kanban_order`, `is_closed`, `finish_date`...) that aren't in its
/// field whitelist, plus deletes and project-settings tweaks it never
/// shows either.
fn rows_for(entries: Vec<TimelineEntry>) -> Vec<Row> {
    let mut rows = Vec::new();
    for entry in entries {
        let (obj, action) = event_parts(&entry.event_type);
        if action == "delete" {
            continue;
        }
        if obj == "project" && action == "change" {
            continue;
        }
        if entry
            .data
            .get("comment_deleted")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        if action != "change" {
            rows.push(Row {
                key: entry.id.to_string(),
                diff_key: None,
                entry,
            });
            continue;
        }
        let Some(diff) = entry.data.get("values_diff").and_then(|v| v.as_object()) else {
            continue;
        };
        for key in diff.keys() {
            if key == "attachments" {
                let has_new = diff
                    .get("attachments")
                    .and_then(|v| v.get("new"))
                    .and_then(|v| v.as_array())
                    .map(|a| !a.is_empty())
                    .unwrap_or(false);
                if !has_new {
                    continue;
                }
            } else if !VALID_DIFF_FIELDS.contains(&key.as_str()) {
                continue;
            }
            rows.push(Row {
                key: format!("{}-{key}", entry.id),
                diff_key: Some(key.clone()),
                entry: entry.clone(),
            });
        }
    }
    rows
}

fn humanize_object(obj: &str) -> &str {
    match obj {
        "userstory" => "user story",
        "wikipage" => "wiki page",
        "relateduserstory" => "related user story",
        "milestone" => "sprint",
        other => other,
    }
}

/// The affected object's display text ("#12 Fix the thing") and, where
/// this port actually has a detail page to send it to, the route for it.
fn object_ref(obj: &str, data: &serde_json::Value, project_id: i64) -> Option<(String, Option<Route>)> {
    let target = data.get(obj)?;
    let id = target.get("id").and_then(|v| v.as_i64());

    if obj == "milestone" {
        let name = target.get("name").and_then(|v| v.as_str())?.to_string();
        let route = id.map(|milestone_id| Route::Taskboard {
            id: project_id,
            milestone_id,
        });
        return Some((name, route));
    }
    if obj == "wikipage" {
        let slug = target.get("slug").and_then(|v| v.as_str())?;
        let text = slug.replace(['-', '_'], " ");
        let route = id.map(|wiki_id| Route::WikiDetail {
            id: project_id,
            wiki_id,
        });
        return Some((text, route));
    }

    let ref_ = target.get("ref").and_then(|v| v.as_i64());
    let subject = target
        .get("subject")
        .or_else(|| target.get("name"))
        .and_then(|v| v.as_str());
    let text = match (ref_, subject) {
        (Some(r), Some(s)) => format!("#{r} {s}"),
        (None, Some(s)) => s.to_string(),
        _ => return None,
    };

    let route = id.and_then(|oid| match obj {
        "userstory" | "relateduserstory" => Some(Route::UserStoryDetail {
            id: project_id,
            us_id: oid,
        }),
        "issue" => Some(Route::IssueDetail {
            id: project_id,
            issue_id: oid,
        }),
        "epic" => Some(Route::EpicDetail {
            id: project_id,
            epic_id: oid,
        }),
        // No task-detail page exists in this port yet, so a task is
        // named but left unlinked rather than pointed somewhere wrong.
        _ => None,
    });
    Some((text, route))
}

#[component]
fn ObjectLink(text: String, route: Option<Route>) -> Element {
    match route {
        Some(route) => rsx! { Link { to: route, class: "timeline-link", "{text}" } },
        None => rsx! { span { "{text}" } },
    }
}

#[component]
fn EntrySentence(project_id: i64, entry: TimelineEntry, diff_key: Option<String>) -> Element {
    let (obj, action) = event_parts(&entry.event_type);
    let what = humanize_object(obj);
    let object = object_ref(obj, &entry.data, project_id);

    // A task always belongs to a user story in real Taiga; upstream
    // appends that context to every task event for exactly this reason.
    let parent = if obj == "task" {
        entry
            .data
            .get("task")
            .and_then(|t| object_ref("userstory", &serde_json::json!({ "userstory": t.get("userstory") }), project_id))
    } else {
        None
    };

    rsx! {
        span { class: "timeline-sentence",
            if let Some(diff_key) = diff_key {
                "has updated the attribute \"{field_label(&diff_key)}\" of the {what} "
                if let Some((text, route)) = object.clone() { ObjectLink { text, route } }
                if let Some((text, route)) = parent.clone() {
                    " which belongs to the user story "
                    ObjectLink { text, route }
                }
                {
                    let new_value = entry
                        .data
                        .get("values_diff")
                        .and_then(|d| d.get(&diff_key))
                        .and_then(|v| v.as_array())
                        .and_then(|pair| pair.get(1))
                        .and_then(|v| diff_value(v, &diff_key));
                    match new_value {
                        Some(v) => rsx! { " to {v}" },
                        None => rsx! {},
                    }
                }
            } else if obj == "relateduserstory" {
                {
                    let epic = object_ref("epic", &entry.data, project_id);
                    rsx! {
                        "has added the user story "
                        if let Some((text, route)) = object.clone() { ObjectLink { text, route } }
                        if let Some((text, route)) = epic { " to the epic " ObjectLink { text, route } }
                    }
                }
            } else if action == "create" {
                "has created the {what} "
                if let Some((text, route)) = object.clone() { ObjectLink { text, route } }
                if let Some((text, route)) = parent.clone() {
                    " which belongs to the user story "
                    ObjectLink { text, route }
                }
            } else {
                "{action}d the {what} "
                if let Some((text, route)) = object.clone() { ObjectLink { text, route } }
            }
        }
    }
}

#[component]
fn EntryRow(row_key: String, project_id: i64, entry: TimelineEntry, diff_key: Option<String>) -> Element {
    let mut photo_failed = use_signal(|| false);
    let user = entry.data.get("user");
    let user_name = user
        .and_then(|u| u.get("name"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Someone")
        .to_string();
    let user_photo = user
        .and_then(|u| u.get("photo"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(String::from);
    let date = entry.created.split('T').next().unwrap_or("").to_string();

    rsx! {
        li { key: "{row_key}", class: "timeline-row",
            div { class: "timeline-avatar", title: "{user_name}",
                if let Some(url) = user_photo.filter(|_| !photo_failed()) {
                    img { src: "{url}", alt: "", onerror: move |_| photo_failed.set(true) }
                } else {
                    IconUser {}
                }
            }
            div { class: "timeline-body",
                span { class: "timeline-user", "{user_name} " }
                EntrySentence { project_id, entry: entry.clone(), diff_key }
                span { class: "timeline-date", " \u{b7} {date}" }
            }
        }
    }
}

/// Shared by the project overview/timeline page and the profile timeline -
/// same `TimelineSerializer` shape from the API either way. Each entry
/// carries its own `data.project.id`, so no project id needs to be passed
/// in separately (the profile timeline spans every project the user is
/// in).
#[component]
pub fn TimelineList(entries: Vec<TimelineEntry>) -> Element {
    let rows = rows_for(entries);
    if rows.is_empty() {
        return rsx! { p { "Nothing has happened here yet." } };
    }
    rsx! {
        ul { class: "timeline-list",
            for row in rows {
                {
                    let project_id = row.entry.data.get("project").and_then(|p| p.get("id")).and_then(|v| v.as_i64()).unwrap_or(0);
                    rsx! {
                        EntryRow {
                            row_key: row.key,
                            project_id,
                            entry: row.entry,
                            diff_key: row.diff_key,
                        }
                    }
                }
            }
        }
    }
}

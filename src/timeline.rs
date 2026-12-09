use dioxus::prelude::*;

use crate::api::TimelineEntry;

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

/// "userstories.userstory.change" -> ("userstory", "change").
fn event_parts(event_type: &str) -> (&str, &str) {
    let mut parts = event_type.split('.');
    let _section = parts.next().unwrap_or("");
    let obj = parts.next().unwrap_or("");
    let action = parts.next().unwrap_or("");
    (obj, action)
}

fn has_meaningful_diff(data: &serde_json::Value) -> bool {
    let Some(diff) = data.get("values_diff").and_then(|v| v.as_object()) else {
        return false;
    };
    diff.iter().any(|(key, value)| {
        if key == "attachments" {
            value
                .get("new")
                .and_then(|v| v.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false)
        } else {
            VALID_DIFF_FIELDS.contains(&key.as_str())
        }
    })
}

/// Mirrors upstream Taiga's `_isInValidTimeline` filter
/// (taiga-front's user-timeline.service.coffee): without it, a project's
/// real activity gets buried under internal bookkeeping diffs
/// (`kanban_order`, `is_closed`, `finish_date`...) that aren't in its field
/// whitelist, plus deletes and project-settings tweaks it never shows
/// either.
pub fn is_relevant(entry: &TimelineEntry) -> bool {
    let (obj, action) = event_parts(&entry.event_type);
    if action == "delete" {
        return false;
    }
    if obj == "project" && action == "change" {
        return false;
    }
    if entry
        .data
        .get("comment_deleted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return false;
    }
    if action == "change" && !has_meaningful_diff(&entry.data) {
        return false;
    }
    true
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

fn object_label(obj: &str, data: &serde_json::Value) -> Option<String> {
    let target = data.get(obj)?;
    if obj == "milestone" {
        return target.get("name").and_then(|v| v.as_str()).map(String::from);
    }
    if obj == "wikipage" {
        let slug = target.get("slug").and_then(|v| v.as_str())?;
        return Some(slug.replace(['-', '_'], " "));
    }
    let ref_ = target.get("ref").and_then(|v| v.as_i64());
    let subject = target
        .get("subject")
        .or_else(|| target.get("name"))
        .and_then(|v| v.as_str());
    match (ref_, subject) {
        (Some(r), Some(s)) => Some(format!("#{r} {s}")),
        (None, Some(s)) => Some(s.to_string()),
        _ => None,
    }
}

fn field_value(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Null => Some("none".to_string()),
        serde_json::Value::String(s) if s.is_empty() => Some("none".to_string()),
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn diff_summary(data: &serde_json::Value) -> Option<String> {
    let diff = data.get("values_diff")?.as_object()?;
    let mut parts = Vec::new();
    for (key, value) in diff {
        if key == "attachments" {
            parts.push("attachments".to_string());
            continue;
        }
        if !VALID_DIFF_FIELDS.contains(&key.as_str()) {
            continue;
        }
        let field = key.replace('_', " ");
        if let Some(pair) = value.as_array() {
            if let [from, to] = pair.as_slice() {
                if let (Some(from), Some(to)) = (field_value(from), field_value(to)) {
                    parts.push(format!("{field} from {from} to {to}"));
                    continue;
                }
            }
        }
        parts.push(field);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
}

/// A plain-English stand-in for upstream's fully templated, translated
/// titles (its `userTimelineItemTitle` service) - good enough to show what
/// happened without porting its whole i18n machinery.
pub fn summarize(entry: &TimelineEntry) -> String {
    let (obj, action) = event_parts(&entry.event_type);
    let user = entry
        .data
        .get("user")
        .and_then(|u| u.get("name"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Someone");
    let label = object_label(obj, &entry.data);
    let what = humanize_object(obj);

    match action {
        "create" => match label {
            Some(l) => format!("{user} created {what} {l}"),
            None => format!("{user} created a {what}"),
        },
        "change" => match (label, diff_summary(&entry.data)) {
            (Some(l), Some(d)) => format!("{user} updated {d} on {what} {l}"),
            (Some(l), None) => format!("{user} updated {what} {l}"),
            (None, Some(d)) => format!("{user} updated {d} on a {what}"),
            (None, None) => format!("{user} updated a {what}"),
        },
        other => match label {
            Some(l) => format!("{user} {other} {what} {l}"),
            None => format!("{user} {other} a {what}"),
        },
    }
}

/// Shared by the project overview/timeline page and the profile timeline -
/// same `TimelineSerializer` shape from the API either way.
#[component]
pub fn TimelineList(entries: Vec<TimelineEntry>) -> Element {
    let rows: Vec<(i64, String, String)> = entries
        .iter()
        .filter(|e| is_relevant(e))
        .map(|e| {
            let date = e.created.split('T').next().unwrap_or("").to_string();
            (e.id, summarize(e), date)
        })
        .collect();
    if rows.is_empty() {
        return rsx! { p { "Nothing has happened here yet." } };
    }
    rsx! {
        ul { class: "timeline-list",
            for (id , summary , date) in rows {
                li { key: "{id}",
                    span { class: "timeline-summary", "{summary}" }
                    " \u{b7} {date}"
                }
            }
        }
    }
}

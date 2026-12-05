use dioxus::prelude::*;

use crate::api::{self, TimelineEntry};

#[component]
pub fn Timeline(id: i64) -> Element {
    let entries = use_resource(move || async move { api::get_project_timeline(id).await });

    rsx! {
        div { class: "timeline-page",
            h1 { "Timeline" }
            match &*entries.read() {
                Some(Ok(list)) => rsx! { TimelineList { entries: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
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

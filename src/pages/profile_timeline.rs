use dioxus::prelude::*;

use crate::api;
use crate::timeline::TimelineList;

#[component]
pub fn ProfileTimeline(id: i64) -> Element {
    let entries = use_resource(move || async move { api::get_profile_timeline(id).await });

    rsx! {
        div { class: "timeline-page",
            h1 { "My timeline" }
            match &*entries.read() {
                Some(Ok(list)) => rsx! { TimelineList { entries: list.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

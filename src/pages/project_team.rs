use dioxus::prelude::*;

use crate::api;
use crate::pages::project_detail::MemberAvatar;

#[component]
pub fn ProjectTeam(id: i64) -> Element {
    let detail = use_resource(move || async move { api::get_project(id).await });

    rsx! {
        div { class: "project-team-page",
            h1 { "Team" }
            match &*detail.read() {
                Some(Ok(p)) => rsx! {
                    ul { class: "member-list",
                        for m in p.members.clone() {
                            li {
                                MemberAvatar { member: m.clone(), owner_id: p.owner.id }
                                span { class: "member-name", "{m.full_name_display}" }
                                if let Some(role) = &m.role_name {
                                    span { class: "member-role", "{role}" }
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

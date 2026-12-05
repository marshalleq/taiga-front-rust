use dioxus::prelude::*;

use crate::api::{self, MembershipDetail, ProjectDetail, Role};

#[component]
pub fn ProjectSettings(id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let mut members = use_resource(move || async move { api::list_memberships(id).await });
    let roles = use_resource(move || async move { api::list_roles(id).await });

    rsx! {
        div { class: "project-settings-page",
            h1 { "Project settings" }
            match &*project.read() {
                Some(Ok(p)) => rsx! { SettingsForm { project: p.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Members" }
            match (&*members.read(), &*roles.read()) {
                (Some(Ok(m)), Some(Ok(r))) => rsx! {
                    MembersSection {
                        project_id: id,
                        members: m.clone(),
                        roles: r.clone(),
                        on_changed: move |_| { members.restart(); },
                    }
                },
                (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { p { class: "error", "{e}" } },
                _ => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn SettingsForm(project: ProjectDetail) -> Element {
    let id = project.id;
    let mut name = use_signal(|| project.name.clone());
    let mut description = use_signal(|| project.description.clone());
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);

    let save = move |_| {
        let n = name();
        let d = description();
        spawn(async move {
            match api::update_project_settings(id, &n, &d).await {
                Ok(_) => saved.set(true),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        if saved() {
            p { class: "hint", "Saved." }
        }
        div { class: "field",
            label { "Name" }
            input { value: "{name}", oninput: move |e| { name.set(e.value()); saved.set(false); } }
        }
        div { class: "field",
            label { "Description" }
            textarea { value: "{description}", oninput: move |e| { description.set(e.value()); saved.set(false); } }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
        }
    }
}

#[component]
fn MembersSection(
    project_id: i64,
    members: Vec<MembershipDetail>,
    roles: Vec<Role>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut username = use_signal(String::new);
    let mut role_id = use_signal(|| roles.first().map(|r| r.id).unwrap_or(0));
    let mut error = use_signal(|| None::<String>);

    let invite = move |_| {
        let u = username();
        let r = role_id();
        if u.trim().is_empty() {
            return;
        }
        spawn(async move {
            match api::invite_member(project_id, &u, r).await {
                Ok(_) => {
                    username.set(String::new());
                    on_changed.call(());
                }
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        ul { class: "member-settings-list",
            for m in members {
                MembershipRow { membership: m, on_changed }
            }
        }
        div { class: "add-member",
            input {
                placeholder: "Username",
                value: "{username}",
                oninput: move |e| username.set(e.value()),
            }
            select {
                onchange: move |e| { if let Ok(v) = e.value().parse() { role_id.set(v); } },
                for r in &roles {
                    option { value: "{r.id}", "{r.name}" }
                }
            }
            button { onclick: invite, "Invite" }
        }
    }
}

#[component]
fn MembershipRow(membership: MembershipDetail, on_changed: EventHandler<()>) -> Element {
    let id = membership.id;
    let remove = move |_| {
        spawn(async move {
            if api::remove_membership(id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            "{membership.full_name}"
            if let Some(role) = &membership.role_name {
                " \u{2014} {role}"
            }
            if !membership.is_owner {
                button { class: "danger", onclick: remove, "Remove" }
            }
        }
    }
}

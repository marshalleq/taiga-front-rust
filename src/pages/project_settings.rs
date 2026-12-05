use dioxus::prelude::*;

use crate::api::{self, CustomAttributeDef, MembershipDetail, ProjectDetail, Role, Webhook};

#[component]
pub fn ProjectSettings(id: i64) -> Element {
    let project = use_resource(move || async move { api::get_project(id).await });
    let mut members = use_resource(move || async move { api::list_memberships(id).await });
    let roles = use_resource(move || async move { api::list_roles(id).await });
    let mut us_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("userstory", id).await });
    let mut issue_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("issue", id).await });
    let mut epic_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("epic", id).await });
    let mut webhooks = use_resource(move || async move { api::list_webhooks(id).await });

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
            h2 { "User story custom fields" }
            match &*us_custom_attrs.read() {
                Some(Ok(attrs)) => rsx! {
                    CustomAttributesSection {
                        kind: "userstory",
                        project_id: id,
                        attrs: attrs.clone(),
                        on_changed: move |_| { us_custom_attrs.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Issue custom fields" }
            match &*issue_custom_attrs.read() {
                Some(Ok(attrs)) => rsx! {
                    CustomAttributesSection {
                        kind: "issue",
                        project_id: id,
                        attrs: attrs.clone(),
                        on_changed: move |_| { issue_custom_attrs.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Epic custom fields" }
            match &*epic_custom_attrs.read() {
                Some(Ok(attrs)) => rsx! {
                    CustomAttributesSection {
                        kind: "epic",
                        project_id: id,
                        attrs: attrs.clone(),
                        on_changed: move |_| { epic_custom_attrs.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            p { class: "hint", "Task custom fields follow the same pattern but aren't built yet - there's no task detail page to attach values to." }
            h2 { "Webhooks" }
            p { class: "hint", "Delivery logs aren't shown here - use \"Test\" to check a webhook fires." }
            match &*webhooks.read() {
                Some(Ok(hooks)) => rsx! {
                    WebhooksSection {
                        project_id: id,
                        webhooks: hooks.clone(),
                        on_changed: move |_| { webhooks.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn WebhooksSection(
    project_id: i64,
    webhooks: Vec<Webhook>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut url = use_signal(String::new);
    let mut key = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    let add = move |_| {
        let n = name();
        let u = url();
        let k = key();
        if n.trim().is_empty() || u.trim().is_empty() || k.trim().is_empty() {
            return;
        }
        spawn(async move {
            match api::create_webhook(project_id, &n, &u, &k).await {
                Ok(_) => {
                    name.set(String::new());
                    url.set(String::new());
                    key.set(String::new());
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
        ul { class: "webhook-list",
            for w in webhooks {
                WebhookRow { webhook: w, on_changed }
            }
        }
        div { class: "add-webhook",
            input {
                placeholder: "Name",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            input {
                placeholder: "https://example.com/hook",
                value: "{url}",
                oninput: move |e| url.set(e.value()),
            }
            input {
                r#type: "password",
                placeholder: "Secret key",
                value: "{key}",
                oninput: move |e| key.set(e.value()),
            }
            button { onclick: add, "Add webhook" }
        }
    }
}

#[component]
fn WebhookRow(webhook: Webhook, on_changed: EventHandler<()>) -> Element {
    let id = webhook.id;
    let mut status = use_signal(|| None::<String>);

    let test = move |_| {
        spawn(async move {
            match api::test_webhook(id).await {
                Ok(log) => status.set(Some(format!("HTTP {}", log.status))),
                Err(e) => status.set(Some(e.0)),
            }
        });
    };
    let remove = move |_| {
        spawn(async move {
            if api::delete_webhook(id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            "{webhook.name}"
            span { class: "hint", " {webhook.url}" }
            if let Some(s) = status() {
                span { class: "hint", " \u{2014} {s}" }
            }
            button { onclick: test, "Test" }
            button { class: "danger", onclick: remove, "Remove" }
        }
    }
}

#[component]
fn CustomAttributesSection(
    kind: &'static str,
    project_id: i64,
    attrs: Vec<CustomAttributeDef>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut type_ = use_signal(|| "text".to_string());

    let add = move |_| {
        let n = name();
        let t = type_();
        if n.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_custom_attribute(kind, project_id, &n, &t)
                .await
                .is_ok()
            {
                name.set(String::new());
                on_changed.call(());
            }
        });
    };

    rsx! {
        ul { class: "custom-attribute-list",
            for a in attrs {
                CustomAttributeRow { kind, attr: a, on_changed }
            }
        }
        div { class: "add-custom-attribute",
            input {
                placeholder: "Field name",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            select {
                onchange: move |e| type_.set(e.value()),
                option { value: "text", "Text" }
                option { value: "multiline", "Multi-line text" }
                option { value: "richtext", "Rich text" }
                option { value: "date", "Date" }
                option { value: "url", "Url" }
                option { value: "dropdown", "Dropdown" }
                option { value: "checkbox", "Checkbox" }
                option { value: "number", "Number" }
            }
            button { onclick: add, "Add field" }
        }
    }
}

#[component]
fn CustomAttributeRow(
    kind: &'static str,
    attr: CustomAttributeDef,
    on_changed: EventHandler<()>,
) -> Element {
    let id = attr.id;
    let remove = move |_| {
        spawn(async move {
            if api::delete_custom_attribute(kind, id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            "{attr.name}"
            " (" "{attr.type_}" ")"
            button { class: "danger", onclick: remove, "Remove" }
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

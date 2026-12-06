use dioxus::prelude::*;

use crate::api::{
    self, CustomAttributeDef, MembershipDetail, NamedStatus, ProjectDetail, Role, Webhook,
};

#[component]
pub fn ProjectSettings(id: i64) -> Element {
    let mut project = use_resource(move || async move { api::get_project(id).await });
    let mut members = use_resource(move || async move { api::list_memberships(id).await });
    let roles = use_resource(move || async move { api::list_roles(id).await });
    let mut us_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("userstory", id).await });
    let mut issue_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("issue", id).await });
    let mut epic_custom_attrs =
        use_resource(move || async move { api::list_custom_attributes("epic", id).await });
    let mut webhooks = use_resource(move || async move { api::list_webhooks(id).await });
    let mut role_details = use_resource(move || async move { api::list_role_details(id).await });

    rsx! {
        div { class: "project-settings-page",
            h1 { "Project settings" }
            match &*project.read() {
                Some(Ok(p)) => rsx! { SettingsForm { project: p.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Profile & privacy" }
            p { class: "hint", "Ownership transfer isn't built here - it's an email-token round trip (transfer_start/transfer_accept), not a plain form." }
            match &*project.read() {
                Some(Ok(p)) => rsx! {
                    ProjectProfileSection {
                        project: p.clone(),
                        on_changed: move |_| { project.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            h2 { "Export" }
            p { class: "hint", "Each link needs no login - anyone who has it can download that CSV, so regenerate or revoke a link if it leaks." }
            match &*project.read() {
                Some(Ok(p)) => rsx! {
                    ExportSection {
                        project_id: id,
                        project: p.clone(),
                        on_changed: move |_| { project.restart(); },
                    }
                },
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
            AdminLookupListsSection { project_id: id }
            h2 { "Swimlanes" }
            p { class: "hint", "Only the swimlane list itself (add/remove) - renaming an existing one and grouping the Kanban board into swimlane rows aren't built yet." }
            SwimlanesSection { project_id: id }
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
            h2 { "Roles" }
            p { class: "hint", "Adding/removing a role, and admin-only permissions (project/member/role admin), aren't built here - only editing an existing role's member-facing permissions." }
            match &*role_details.read() {
                Some(Ok(list)) => rsx! {
                    RolesSection {
                        roles: list.clone(),
                        on_changed: move |_| { role_details.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn RolesSection(roles: Vec<api::RoleDetail>, on_changed: EventHandler<()>) -> Element {
    rsx! {
        for role in roles {
            RoleRow { key: "{role.id}", role, on_changed }
        }
    }
}

#[component]
fn RoleRow(role: api::RoleDetail, on_changed: EventHandler<()>) -> Element {
    let role_id = role.id;
    let mut permissions = use_signal(|| {
        role.permissions
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>()
    });
    let mut error = use_signal(|| None::<String>);

    let save = move |_| {
        let perms: Vec<String> = permissions().into_iter().collect();
        spawn(async move {
            match api::update_role_permissions(role_id, perms).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        div { class: "role-editor",
            h3 { "{role.name}" }
            if let Some(e) = error() {
                p { class: "error", "{e}" }
            }
            div { class: "role-permission-grid",
                for (key , label) in api::MEMBER_PERMISSIONS {
                    label { class: "role-permission",
                        input {
                            r#type: "checkbox",
                            checked: permissions().contains(*key),
                            onchange: {
                                let key = key.to_string();
                                move |e: FormEvent| {
                                    if e.checked() {
                                        permissions.write().insert(key.clone());
                                    } else {
                                        permissions.write().remove(&key);
                                    }
                                }
                            },
                        }
                        " {label}"
                    }
                }
            }
            button { onclick: save, "Save {role.name}" }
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

/// The 8 project-scoped lookup lists `taiga-back` exposes as plain CRUD
/// resources (4 status kinds + priority/severity/issue-type share one
/// `{name, color}` shape; points is `{name, value}`, no color). Each owns
/// its own resource so one list's add/remove doesn't refetch the others.
#[component]
fn AdminLookupListsSection(project_id: i64) -> Element {
    let mut us_statuses =
        use_resource(
            move || async move { api::list_lookup("userstory-statuses", project_id).await },
        );
    let mut task_statuses =
        use_resource(move || async move { api::list_lookup("task-statuses", project_id).await });
    let mut issue_statuses =
        use_resource(move || async move { api::list_lookup("issue-statuses", project_id).await });
    let mut epic_statuses =
        use_resource(move || async move { api::list_lookup("epic-statuses", project_id).await });
    let mut priorities =
        use_resource(move || async move { api::list_lookup("priorities", project_id).await });
    let mut severities =
        use_resource(move || async move { api::list_lookup("severities", project_id).await });
    let mut issue_types =
        use_resource(move || async move { api::list_lookup("issue-types", project_id).await });
    let mut points = use_resource(move || async move { api::list_points(project_id).await });

    rsx! {
        h2 { "Lookup lists" }
        p { class: "hint", "New entries are added at the end - reordering and editing an existing entry aren't built." }
        h3 { "User story statuses" }
        LookupListView {
            path: "userstory-statuses",
            project_id,
            items: us_statuses.read().clone(),
            on_changed: move |_| { us_statuses.restart(); },
        }
        h3 { "Task statuses" }
        LookupListView {
            path: "task-statuses",
            project_id,
            items: task_statuses.read().clone(),
            on_changed: move |_| { task_statuses.restart(); },
        }
        h3 { "Issue statuses" }
        LookupListView {
            path: "issue-statuses",
            project_id,
            items: issue_statuses.read().clone(),
            on_changed: move |_| { issue_statuses.restart(); },
        }
        h3 { "Epic statuses" }
        LookupListView {
            path: "epic-statuses",
            project_id,
            items: epic_statuses.read().clone(),
            on_changed: move |_| { epic_statuses.restart(); },
        }
        h3 { "Priorities" }
        LookupListView {
            path: "priorities",
            project_id,
            items: priorities.read().clone(),
            on_changed: move |_| { priorities.restart(); },
        }
        h3 { "Severities" }
        LookupListView {
            path: "severities",
            project_id,
            items: severities.read().clone(),
            on_changed: move |_| { severities.restart(); },
        }
        h3 { "Issue types" }
        LookupListView {
            path: "issue-types",
            project_id,
            items: issue_types.read().clone(),
            on_changed: move |_| { issue_types.restart(); },
        }
        h3 { "Points" }
        match &*points.read() {
            Some(Ok(list)) => rsx! {
                PointsSection {
                    project_id,
                    points: list.clone(),
                    on_changed: move |_| { points.restart(); },
                }
            },
            Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
            None => rsx! { p { "Loading..." } },
        }
    }
}

#[component]
fn SwimlanesSection(project_id: i64) -> Element {
    let mut swimlanes = use_resource(move || async move { api::list_swimlanes(project_id).await });

    let swimlanes_val = swimlanes.read().clone();
    match &swimlanes_val {
        Some(Ok(list)) => rsx! {
            SwimlanesList {
                project_id,
                swimlanes: list.clone(),
                on_changed: move |_| { swimlanes.restart(); },
            }
        },
        Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
        None => rsx! { p { "Loading..." } },
    }
}

#[component]
fn SwimlanesList(
    project_id: i64,
    swimlanes: Vec<api::Swimlane>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut new_name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    let add = move |_| {
        let name = new_name();
        if name.trim().is_empty() {
            return;
        }
        spawn(async move {
            match api::create_swimlane(project_id, &name).await {
                Ok(_) => {
                    new_name.set(String::new());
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
        ul { class: "role-points-list",
            for s in swimlanes.clone() {
                SwimlaneRow {
                    others: swimlanes.iter().filter(|o| o.id != s.id).cloned().collect::<Vec<_>>(),
                    swimlane: s,
                    on_changed,
                }
            }
        }
        div { class: "field",
            input {
                placeholder: "New swimlane name",
                value: "{new_name}",
                oninput: move |e| new_name.set(e.value()),
            }
            button { onclick: add, "Add" }
        }
    }
}

#[component]
fn SwimlaneRow(
    swimlane: api::Swimlane,
    others: Vec<api::Swimlane>,
    on_changed: EventHandler<()>,
) -> Element {
    let id = swimlane.id;
    let mut move_to = use_signal(|| others.first().map(|o| o.id));
    let mut error = use_signal(|| None::<String>);

    let remove = move |_| {
        let target = move_to();
        spawn(async move {
            match api::delete_swimlane(id, target).await {
                Ok(()) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        li {
            strong { "{swimlane.name}" }
            if let Some(e) = error() {
                span { class: "error", " {e}" }
            }
            if !others.is_empty() {
                " \u{b7} move its stories to "
                select {
                    onchange: move |e| { move_to.set(e.value().parse::<i64>().ok()); },
                    for o in &others {
                        option { value: "{o.id}", "{o.name}" }
                    }
                }
            }
            " "
            button { onclick: remove, "Remove" }
        }
    }
}

#[component]
fn LookupListView(
    path: &'static str,
    project_id: i64,
    items: Option<Result<Vec<NamedStatus>, api::ApiError>>,
    on_changed: EventHandler<()>,
) -> Element {
    match items {
        Some(Ok(list)) => rsx! {
            LookupListSection { path, project_id, items: list, on_changed }
        },
        Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
        None => rsx! { p { "Loading..." } },
    }
}

#[component]
fn LookupListSection(
    path: &'static str,
    project_id: i64,
    items: Vec<NamedStatus>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut color = use_signal(|| "#999999".to_string());

    let add = move |_| {
        let n = name();
        let c = color();
        if n.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_lookup(path, project_id, &n, &c).await.is_ok() {
                name.set(String::new());
                on_changed.call(());
            }
        });
    };

    rsx! {
        ul { class: "custom-attribute-list",
            for item in items {
                LookupRow { path, item, on_changed }
            }
        }
        div { class: "add-custom-attribute",
            input {
                placeholder: "Name",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            input {
                r#type: "color",
                value: "{color}",
                oninput: move |e| color.set(e.value()),
            }
            button { onclick: add, "Add" }
        }
    }
}

#[component]
fn LookupRow(path: &'static str, item: NamedStatus, on_changed: EventHandler<()>) -> Element {
    let id = item.id;
    let remove = move |_| {
        spawn(async move {
            if api::delete_lookup(path, id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            span { style: "display:inline-block;width:0.8rem;height:0.8rem;border-radius:50%;background:{api::safe_css_color(&item.color)};margin-right:0.4rem;" }
            "{item.name}"
            if item.is_closed {
                " (closed)"
            }
            button { class: "danger", onclick: remove, "Remove" }
        }
    }
}

#[component]
fn PointsSection(
    project_id: i64,
    points: Vec<api::PointsDef>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut value = use_signal(String::new);

    let add = move |_| {
        let n = name();
        if n.trim().is_empty() {
            return;
        }
        let v = value().trim().parse::<f64>().ok();
        spawn(async move {
            if api::create_points(project_id, &n, v).await.is_ok() {
                name.set(String::new());
                value.set(String::new());
                on_changed.call(());
            }
        });
    };

    rsx! {
        ul { class: "custom-attribute-list",
            for p in points {
                PointsRow { point: p, on_changed }
            }
        }
        div { class: "add-custom-attribute",
            input {
                placeholder: "Name (e.g. ?, 1, 2, XL)",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            input {
                placeholder: "Value (optional)",
                value: "{value}",
                oninput: move |e| value.set(e.value()),
            }
            button { onclick: add, "Add" }
        }
    }
}

#[component]
fn PointsRow(point: api::PointsDef, on_changed: EventHandler<()>) -> Element {
    let id = point.id;
    let remove = move |_| {
        spawn(async move {
            if api::delete_lookup("points", id).await.is_ok() {
                on_changed.call(());
            }
        });
    };

    rsx! {
        li {
            "{point.name}"
            if let Some(v) = point.value {
                " (" "{v}" ")"
            }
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
fn ProjectProfileSection(project: ProjectDetail, on_changed: EventHandler<()>) -> Element {
    let id = project.id;
    let mut is_private = use_signal(|| project.is_private);
    let mut is_looking_for_people = use_signal(|| project.is_looking_for_people);
    let mut looking_for_people_note = use_signal(|| project.looking_for_people_note.clone());
    let mut error = use_signal(|| None::<String>);

    let save_privacy = move |_| {
        let private = is_private();
        let looking = is_looking_for_people();
        let note = looking_for_people_note();
        spawn(async move {
            match api::update_project_privacy(id, private, looking, &note).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    let points = use_resource(move || async move { api::list_points(id).await });

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        div { class: "field",
            label {
                input {
                    r#type: "checkbox",
                    checked: is_private(),
                    onchange: move |e| is_private.set(e.checked()),
                }
                " Private project"
            }
        }
        div { class: "field",
            label {
                input {
                    r#type: "checkbox",
                    checked: is_looking_for_people(),
                    onchange: move |e| is_looking_for_people.set(e.checked()),
                }
                " Looking for people"
            }
        }
        div { class: "field",
            label { "Looking-for-people note" }
            textarea {
                value: "{looking_for_people_note}",
                oninput: move |e| looking_for_people_note.set(e.value()),
            }
        }
        div { class: "actions",
            button { onclick: save_privacy, "Save privacy settings" }
        }
        h3 { "Default values for new items" }
        match &*points.read() {
            Some(Ok(points_list)) => rsx! {
                ProjectDefaultsSection { id, project: project.clone(), points: points_list.clone(), on_changed }
            },
            Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
            None => rsx! { p { "Loading..." } },
        }
    }
}

#[component]
fn ProjectDefaultsSection(
    id: i64,
    project: ProjectDetail,
    points: Vec<api::PointsDef>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut error = use_signal(|| None::<String>);

    let save = move |field: &'static str, value: Option<i64>| {
        spawn(async move {
            let body = serde_json::json!({ field: value });
            match api::update_project_defaults(id, body).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        DefaultSelect {
            label: "Default epic status",
            options: project.epic_statuses.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_epic_status,
            on_pick: move |v| save("default_epic_status", v),
        }
        DefaultSelect {
            label: "Default user story status",
            options: project.us_statuses.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_us_status,
            on_pick: move |v| save("default_us_status", v),
        }
        DefaultSelect {
            label: "Default points",
            options: points.iter().map(|p| (p.id, p.name.clone())).collect(),
            current: project.default_points,
            on_pick: move |v| save("default_points", v),
        }
        DefaultSelect {
            label: "Default task status",
            options: project.task_statuses.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_task_status,
            on_pick: move |v| save("default_task_status", v),
        }
        DefaultSelect {
            label: "Default priority",
            options: project.priorities.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_priority,
            on_pick: move |v| save("default_priority", v),
        }
        DefaultSelect {
            label: "Default severity",
            options: project.severities.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_severity,
            on_pick: move |v| save("default_severity", v),
        }
        DefaultSelect {
            label: "Default issue status",
            options: project.issue_statuses.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_issue_status,
            on_pick: move |v| save("default_issue_status", v),
        }
        DefaultSelect {
            label: "Default issue type",
            options: project.issue_types.iter().map(|s| (s.id, s.name.clone())).collect(),
            current: project.default_issue_type,
            on_pick: move |v| save("default_issue_type", v),
        }
    }
}

#[component]
fn DefaultSelect(
    label: &'static str,
    options: Vec<(i64, String)>,
    current: Option<i64>,
    on_pick: EventHandler<Option<i64>>,
) -> Element {
    rsx! {
        div { class: "field",
            label { "{label}" }
            select {
                onchange: move |e| {
                    let v = e.value();
                    on_pick.call(v.parse::<i64>().ok());
                },
                option { value: "", selected: current.is_none(), "(none)" }
                for (opt_id , opt_name) in options {
                    option {
                        value: "{opt_id}",
                        selected: current == Some(opt_id),
                        "{opt_name}"
                    }
                }
            }
        }
    }
}

#[component]
fn ExportSection(project_id: i64, project: ProjectDetail, on_changed: EventHandler<()>) -> Element {
    rsx! {
        ul { class: "export-list",
            ExportRow {
                kind: "epics",
                label: "Epics",
                project_id,
                uuid: project.epics_csv_uuid.clone(),
                on_changed,
            }
            ExportRow {
                kind: "userstories",
                label: "User stories",
                project_id,
                uuid: project.userstories_csv_uuid.clone(),
                on_changed,
            }
            ExportRow {
                kind: "tasks",
                label: "Tasks",
                project_id,
                uuid: project.tasks_csv_uuid.clone(),
                on_changed,
            }
            ExportRow {
                kind: "issues",
                label: "Issues",
                project_id,
                uuid: project.issues_csv_uuid.clone(),
                on_changed,
            }
        }
    }
}

#[component]
fn ExportRow(
    kind: &'static str,
    label: &'static str,
    project_id: i64,
    uuid: Option<String>,
    on_changed: EventHandler<()>,
) -> Element {
    let mut error = use_signal(|| None::<String>);

    let regenerate = move |_| {
        spawn(async move {
            match api::regenerate_csv_uuid(project_id, kind).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };
    let revoke = move |_| {
        spawn(async move {
            match api::delete_csv_uuid(project_id, kind).await {
                Ok(()) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        li {
            strong { "{label}" }
            if let Some(e) = error() {
                span { class: "error", " {e}" }
            }
            if let Some(u) = uuid {
                " \u{b7} "
                a { href: "{api::csv_download_url(kind, &u)}", "Download CSV" }
                " \u{b7} "
                button { onclick: regenerate, "Regenerate link" }
                " "
                button { onclick: revoke, "Revoke link" }
            } else {
                " \u{b7} "
                button { onclick: regenerate, "Enable CSV export" }
            }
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

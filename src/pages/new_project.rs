use dioxus::prelude::*;

use crate::api;
use crate::app::Route;

#[component]
pub fn NewProject() -> Element {
    let templates = use_resource(api::list_project_templates);
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut is_private = use_signal(|| false);
    let mut template_id = use_signal(|| Option::<i64>::None);
    let mut error = use_signal(|| Option::<String>::None);
    let mut pending = use_signal(|| false);

    let on_submit = move |evt: FormEvent| async move {
        evt.prevent_default();
        let Some(template) = template_id() else {
            error.set(Some("Choose a project template.".into()));
            return;
        };
        error.set(None);
        pending.set(true);
        match api::create_project(&name(), &description(), is_private(), template).await {
            Ok(p) => {
                navigator().push(Route::ProjectDetail { id: p.id });
            }
            Err(e) => error.set(Some(e.0)),
        }
        pending.set(false);
    };

    rsx! {
        div { class: "new-project-page",
            h1 { "New project" }
            form { onsubmit: on_submit,
                input {
                    r#type: "text",
                    placeholder: "Name",
                    value: "{name}",
                    required: true,
                    oninput: move |evt| name.set(evt.value()),
                }
                textarea {
                    placeholder: "Description",
                    value: "{description}",
                    required: true,
                    oninput: move |evt| description.set(evt.value()),
                }
                label {
                    input {
                        r#type: "checkbox",
                        checked: is_private(),
                        oninput: move |evt| is_private.set(evt.checked()),
                    }
                    " Private project"
                }
                select {
                    required: true,
                    oninput: move |evt| template_id.set(evt.value().parse().ok()),
                    option { value: "", "Choose a template" }
                    match &*templates.read() {
                        Some(Ok(list)) => rsx! {
                            for t in list.clone() {
                                option { value: "{t.id}", "{t.name}" }
                            }
                        },
                        _ => rsx! {},
                    }
                }
                button { r#type: "submit", disabled: pending(),
                    if pending() { "Creating..." } else { "Create project" }
                }
                if let Some(e) = error() {
                    p { class: "error", "{e}" }
                }
            }
        }
    }
}

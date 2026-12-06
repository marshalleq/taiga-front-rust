use dioxus::prelude::*;

use crate::api;
use crate::app::Route;

#[component]
pub fn Login() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);
    let mut pending = use_signal(|| false);

    let on_submit = move |evt: FormEvent| async move {
        evt.prevent_default();
        error.set(None);
        pending.set(true);
        match api::login(&username.read(), &password.read()).await {
            Ok(_) => {
                navigator().push(Route::Dashboard {});
            }
            Err(e) => error.set(Some(e.0)),
        }
        pending.set(false);
    };

    rsx! {
        div { class: "login-page",
            h1 { "Taiga" }
            form { onsubmit: on_submit,
                input {
                    r#type: "text",
                    placeholder: "Username",
                    value: "{username}",
                    oninput: move |evt| username.set(evt.value()),
                }
                input {
                    r#type: "password",
                    placeholder: "Password",
                    value: "{password}",
                    oninput: move |evt| password.set(evt.value()),
                }
                button { r#type: "submit", disabled: pending(),
                    if pending() { "Signing in..." } else { "Sign in" }
                }
                if let Some(e) = error() {
                    p { class: "error", "{e}" }
                }
            }
        }
    }
}

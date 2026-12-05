use dioxus::prelude::*;

use crate::api::{self, UserProfile};

#[component]
pub fn Profile() -> Element {
    let mut profile = use_resource(api::get_my_profile);

    rsx! {
        div { class: "profile-page",
            h1 { "Profile" }
            match &*profile.read() {
                Some(Ok(p)) => rsx! {
                    ProfileEditor { profile: p.clone(), on_changed: move |_| { profile.restart(); } }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn ProfileEditor(profile: UserProfile, on_changed: EventHandler<()>) -> Element {
    let user_id = profile.id;
    let mut full_name = use_signal(|| profile.full_name.clone());
    let mut bio = use_signal(|| profile.bio.clone());
    let mut error = use_signal(|| None::<String>);

    let save = move |_| {
        let name = full_name();
        let bio_text = bio();
        spawn(async move {
            match api::update_my_profile(user_id, &name, &bio_text).await {
                Ok(_) => on_changed.call(()),
                Err(e) => error.set(Some(e.0)),
            }
        });
    };

    rsx! {
        p { class: "hint", "@{profile.username}" }
        if let Some(e) = error() {
            p { class: "error", "{e}" }
        }
        div { class: "field",
            label { "Full name" }
            input { value: "{full_name}", oninput: move |e| full_name.set(e.value()) }
        }
        div { class: "field",
            label { "Bio" }
            textarea { value: "{bio}", oninput: move |e| bio.set(e.value()) }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
        }
    }
}

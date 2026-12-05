use dioxus::prelude::*;

use crate::api::{self, UserProfile};
use crate::app::Route;

#[component]
pub fn Profile() -> Element {
    let mut profile = use_resource(api::get_my_profile);

    rsx! {
        div { class: "profile-page",
            h1 { "Profile" }
            match &*profile.read() {
                Some(Ok(p)) => rsx! {
                    Link { to: Route::ProfileTimeline { id: p.id }, "My timeline" }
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
    let mut lang = use_signal(|| profile.lang.clone());
    let mut theme = use_signal(|| profile.theme.clone());
    let mut timezone = use_signal(|| profile.timezone.clone());
    let mut error = use_signal(|| None::<String>);

    let save = move |_| {
        let name = full_name();
        let bio_text = bio();
        let lang_code = lang();
        let theme_name = theme();
        let tz = timezone();
        spawn(async move {
            match api::update_my_profile(user_id, &name, &bio_text, &lang_code, &theme_name, &tz)
                .await
            {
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
        div { class: "field",
            label { "Language" }
            input {
                placeholder: "e.g. en, es, de",
                value: "{lang}",
                oninput: move |e| lang.set(e.value()),
            }
        }
        div { class: "field",
            label { "Theme" }
            input {
                placeholder: "e.g. taiga, dark",
                value: "{theme}",
                oninput: move |e| theme.set(e.value()),
            }
        }
        div { class: "field",
            label { "Timezone" }
            input {
                placeholder: "e.g. Europe/Madrid",
                value: "{timezone}",
                oninput: move |e| timezone.set(e.value()),
            }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
        }
    }
}

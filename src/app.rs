use dioxus::prelude::*;

use crate::api;
use crate::pages::{login::Login, projects::Projects};

const CSS: Asset = asset!("/assets/styles.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Login,
    #[route("/projects")]
    Projects,
}

#[component]
pub fn App() -> Element {
    let config = use_resource(api::load_runtime_config);

    rsx! {
        document::Link { rel: "stylesheet", href: CSS }
        match &*config.read() {
            Some(Ok(())) => rsx! { Router::<Route> {} },
            Some(Err(e)) => rsx! { p { class: "error", "Startup failed: {e}" } },
            None => rsx! { "Loading..." },
        }
    }
}

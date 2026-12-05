use dioxus::prelude::*;

use crate::api::{self, WikiPage};
use crate::app::Route;

#[component]
pub fn WikiList(id: i64) -> Element {
    let mut pages = use_resource(move || async move { api::list_wiki_pages(id).await });
    let mut new_slug = use_signal(String::new);

    let add_page = move |_| {
        let slug = new_slug();
        if slug.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_wiki_page(id, &slug, "").await.is_ok() {
                new_slug.set(String::new());
                pages.restart();
            }
        });
    };

    rsx! {
        div { class: "wiki-list-page",
            h1 { "Wiki" }
            match &*pages.read() {
                Some(Ok(list)) => rsx! {
                    ul { class: "wiki-page-list",
                        for page in list.clone() {
                            li {
                                Link { to: Route::WikiDetail { id, wiki_id: page.id }, "{page.slug}" }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-wiki-page",
                input {
                    placeholder: "New page slug (e.g. home)",
                    value: "{new_slug}",
                    oninput: move |e| new_slug.set(e.value()),
                }
                button { onclick: add_page, "Add page" }
            }
        }
    }
}

#[component]
pub fn WikiDetail(id: i64, wiki_id: i64) -> Element {
    let mut page = use_resource(move || async move { api::get_wiki_page(wiki_id).await });

    rsx! {
        div { class: "wiki-page-page",
            Link { to: Route::WikiList { id }, "\u{2190} Back to wiki" }
            match &*page.read() {
                Some(Ok(p)) => rsx! {
                    WikiPageEditor {
                        page: p.clone(),
                        project_id: id,
                        on_changed: move |_| { page.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn WikiPageEditor(page: WikiPage, project_id: i64, on_changed: EventHandler<()>) -> Element {
    let nav = use_navigator();
    let page_id = page.id;
    let mut editing = use_signal(|| false);
    let mut content = use_signal(|| page.content.clone());

    let save = move |_| {
        let text = content();
        spawn(async move {
            if api::update_wiki_page(page_id, &text).await.is_ok() {
                editing.set(false);
                on_changed.call(());
            }
        });
    };

    let delete = move |_| {
        spawn(async move {
            if api::delete_wiki_page(page_id).await.is_ok() {
                nav.push(Route::WikiList { id: project_id });
            }
        });
    };

    rsx! {
        h1 { "{page.slug}" }
        if editing() {
            textarea {
                class: "wiki-editor",
                value: "{content}",
                oninput: move |e| content.set(e.value()),
            }
            div { class: "actions",
                button { onclick: save, "Save" }
                button { onclick: move |_| editing.set(false), "Cancel" }
            }
        } else {
            // page.html is bleach-sanitized server-side, same trust boundary as
            // the comment HTML rendered in user_story_detail.rs — see that file's
            // comment for the specifics of what the allowlist blocks.
            div { dangerous_inner_html: "{page.html}" }
            div { class: "actions",
                button { onclick: move |_| editing.set(true), "Edit" }
                button { class: "danger", onclick: delete, "Delete page" }
            }
        }
    }
}

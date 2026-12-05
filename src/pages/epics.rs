use dioxus::prelude::*;

use crate::api::{self, Epic, EpicDetail as EpicDetailData};
use crate::app::Route;
use crate::pages::user_story_detail::CustomAttributesValuesSection;

#[component]
pub fn EpicList(id: i64) -> Element {
    let mut epics = use_resource(move || async move { api::list_epics(id).await });
    let mut new_subject = use_signal(String::new);

    let add_epic = move |_| {
        let subject = new_subject();
        if subject.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_epic(id, &subject).await.is_ok() {
                new_subject.set(String::new());
                epics.restart();
            }
        });
    };

    rsx! {
        div { class: "epic-list-page",
            h1 { "Epics" }
            match &*epics.read() {
                Some(Ok(list)) => rsx! { EpicTable { epics: list.clone(), project_id: id } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-epic",
                input {
                    placeholder: "New epic subject",
                    value: "{new_subject}",
                    oninput: move |e| new_subject.set(e.value()),
                }
                button { onclick: add_epic, "Add epic" }
            }
        }
    }
}

#[component]
fn EpicTable(epics: Vec<Epic>, project_id: i64) -> Element {
    if epics.is_empty() {
        return rsx! { p { "No epics." } };
    }
    rsx! {
        ul { class: "epic-list",
            for epic in epics {
                li {
                    span { class: "epic-color-dot", style: "background:{api::safe_css_color(&epic.color)}" }
                    Link { to: Route::EpicDetail { id: project_id, epic_id: epic.id },
                        span { class: "ref", "#{epic.ref_}" }
                        " {epic.subject}"
                    }
                    if let Some(info) = &epic.status_extra_info {
                        span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn EpicDetail(id: i64, epic_id: i64) -> Element {
    let mut epic = use_resource(move || async move { api::get_epic(epic_id).await });

    rsx! {
        div { class: "epic-detail-page",
            Link { to: Route::EpicList { id }, "\u{2190} Back to epics" }
            match &*epic.read() {
                Some(Ok(e)) => rsx! {
                    EpicDetailView {
                        epic: e.clone(),
                        project_id: id,
                        on_changed: move |_| { epic.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn EpicDetailView(epic: EpicDetailData, project_id: i64, on_changed: EventHandler<()>) -> Element {
    let nav = use_navigator();
    let epic_id = epic.id;
    let mut subject = use_signal(|| epic.subject.clone());
    let mut description = use_signal(|| epic.description.clone());

    let save = move |_| {
        let subj = subject();
        let desc = description();
        spawn(async move {
            let patch = serde_json::json!({ "subject": subj, "description": desc });
            let _ = api::update_epic(epic_id, patch).await;
            on_changed.call(());
        });
    };

    let delete = move |_| {
        spawn(async move {
            if api::delete_epic(epic_id).await.is_ok() {
                nav.push(Route::EpicList { id: project_id });
            }
        });
    };

    rsx! {
        h1 {
            span { class: "epic-color-dot", style: "background:{api::safe_css_color(&epic.color)}" }
            " #{epic.ref_} {epic.subject}"
        }
        div { class: "field",
            label { "Subject" }
            input { value: "{subject}", oninput: move |e| subject.set(e.value()) }
        }
        div { class: "field",
            label { "Description" }
            textarea { value: "{description}", oninput: move |e| description.set(e.value()) }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
            button { class: "danger", onclick: delete, "Delete epic" }
        }
        h2 { "Custom fields" }
        CustomAttributesValuesSection { kind: "epic", project_id, resource_id: epic.id }
        EpicStoriesSection { project_id, epic_id: epic.id }
    }
}

/// Linking a story to an epic needs its ref known up front — there's no
/// "search project stories" UI here yet, so linking takes the story's id
/// directly rather than offering a picker (Phase 3 territory).
#[component]
fn EpicStoriesSection(project_id: i64, epic_id: i64) -> Element {
    let mut linked =
        use_resource(move || async move { api::list_epic_related_stories(epic_id).await });
    let mut story_id_input = use_signal(String::new);

    let link_story = move |_| {
        let Ok(story_id) = story_id_input().trim().parse::<i64>() else {
            return;
        };
        spawn(async move {
            if api::link_epic_to_story(epic_id, story_id).await.is_ok() {
                story_id_input.set(String::new());
                linked.restart();
            }
        });
    };

    rsx! {
        div { class: "epic-stories-section",
            h2 { "Linked user stories" }
            match &*linked.read() {
                Some(Ok(list)) => rsx! {
                    ul { class: "epic-story-list",
                        for related in list.clone() {
                            EpicStoryRow {
                                project_id,
                                epic_id,
                                user_story_id: related.user_story,
                                on_changed: move |_| linked.restart(),
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "link-story",
                input {
                    placeholder: "User story id",
                    value: "{story_id_input}",
                    oninput: move |e| story_id_input.set(e.value()),
                }
                button { onclick: link_story, "Link story" }
            }
        }
    }
}

#[component]
fn EpicStoryRow(
    project_id: i64,
    epic_id: i64,
    user_story_id: i64,
    on_changed: EventHandler<()>,
) -> Element {
    let unlink = move |_| {
        spawn(async move {
            let _ = api::unlink_epic_from_story(epic_id, user_story_id).await;
            on_changed.call(());
        });
    };

    rsx! {
        li {
            Link { to: Route::UserStoryDetail { id: project_id, us_id: user_story_id },
                "User story #{user_story_id}"
            }
            button { class: "danger", onclick: unlink, "Unlink" }
        }
    }
}

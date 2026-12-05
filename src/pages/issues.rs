use dioxus::prelude::*;

use crate::api::{self, Issue, IssueDetail as IssueDetailData};
use crate::app::Route;
use crate::pages::user_story_detail::{
    CommentSection, CustomAttributesValuesSection, HistorySection,
};

#[component]
pub fn IssueList(id: i64) -> Element {
    let mut issues = use_resource(move || async move { api::list_issues(id).await });
    let mut new_subject = use_signal(String::new);

    let add_issue = move |_| {
        let subject = new_subject();
        if subject.trim().is_empty() {
            return;
        }
        spawn(async move {
            if api::create_issue(id, &subject).await.is_ok() {
                new_subject.set(String::new());
                issues.restart();
            }
        });
    };

    rsx! {
        div { class: "issue-list-page",
            h1 { "Issues" }
            match &*issues.read() {
                Some(Ok(list)) => rsx! { IssueTable { issues: list.clone(), project_id: id } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
            div { class: "add-issue",
                input {
                    placeholder: "New issue subject",
                    value: "{new_subject}",
                    oninput: move |e| new_subject.set(e.value()),
                }
                button { onclick: add_issue, "Add issue" }
            }
        }
    }
}

#[component]
fn IssueTable(issues: Vec<Issue>, project_id: i64) -> Element {
    if issues.is_empty() {
        return rsx! { p { "No issues." } };
    }
    rsx! {
        ul { class: "issue-list",
            for issue in issues {
                li {
                    Link { to: Route::IssueDetail { id: project_id, issue_id: issue.id },
                        span { class: "ref", "#{issue.ref_}" }
                        " {issue.subject}"
                    }
                    if let Some(info) = &issue.status_extra_info {
                        span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn IssueDetail(id: i64, issue_id: i64) -> Element {
    let mut issue = use_resource(move || async move { api::get_issue(issue_id).await });

    rsx! {
        div { class: "issue-detail-page",
            Link { to: Route::IssueList { id }, "\u{2190} Back to issues" }
            match &*issue.read() {
                Some(Ok(d)) => rsx! {
                    IssueDetailView {
                        issue: d.clone(),
                        project_id: id,
                        on_changed: move |_| { issue.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn IssueDetailView(
    issue: IssueDetailData,
    project_id: i64,
    on_changed: EventHandler<()>,
) -> Element {
    let nav = use_navigator();
    let project = use_resource(move || async move { api::get_project(project_id).await });
    let mut subject = use_signal(|| issue.subject.clone());
    let mut description = use_signal(|| issue.description.clone());
    let issue_id = issue.id;
    let current_status = issue.status;

    let save = move |_| {
        let subj = subject();
        let desc = description();
        spawn(async move {
            let patch = serde_json::json!({ "subject": subj, "description": desc });
            let _ = api::update_issue(issue_id, patch).await;
            on_changed.call(());
        });
    };

    let delete = move |_| {
        spawn(async move {
            if api::delete_issue(issue_id).await.is_ok() {
                nav.push(Route::IssueList { id: project_id });
            }
        });
    };

    rsx! {
        h1 { "#{issue.ref_} {issue.subject}" }
        div { class: "field",
            label { "Subject" }
            input { value: "{subject}", oninput: move |e| subject.set(e.value()) }
        }
        div { class: "field",
            label { "Description" }
            textarea { value: "{description}", oninput: move |e| description.set(e.value()) }
        }
        div { class: "field",
            label { "Status" }
            match &*project.read() {
                Some(Ok(p)) => {
                    let statuses = p.issue_statuses.clone();
                    rsx! {
                        select {
                            onchange: move |e| {
                                if let Ok(status_id) = e.value().parse::<i64>() {
                                    spawn(async move {
                                        let patch = serde_json::json!({ "status": status_id });
                                        let _ = api::update_issue(issue_id, patch).await;
                                        on_changed.call(());
                                    });
                                }
                            },
                            for s in statuses {
                                option { value: "{s.id}", selected: s.id == current_status, "{s.name}" }
                            }
                        }
                    }
                }
                _ => rsx! {},
            }
        }
        div { class: "actions",
            button { onclick: save, "Save" }
            button { class: "danger", onclick: delete, "Delete issue" }
        }
        h2 { "Custom fields" }
        CustomAttributesValuesSection { kind: "issue", project_id, resource_id: issue.id }
        CommentSection { kind: "issue", resource_id: issue.id }
        HistorySection { kind: "issue", resource_id: issue.id }
    }
}

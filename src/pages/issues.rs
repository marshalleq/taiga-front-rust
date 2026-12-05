use dioxus::prelude::*;

use crate::api::{self, Issue, IssueDetail as IssueDetailData};
use crate::app::Route;

#[component]
pub fn IssueList(id: i64) -> Element {
    let issues = use_resource(move || async move { api::list_issues(id).await });

    rsx! {
        div { class: "issue-list-page",
            h1 { "Issues" }
            match &*issues.read() {
                Some(Ok(list)) => rsx! { IssueTable { issues: list.clone(), project_id: id } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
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
    let issue = use_resource(move || async move { api::get_issue(issue_id).await });

    rsx! {
        div { class: "issue-detail-page",
            Link { to: Route::IssueList { id }, "\u{2190} Back to issues" }
            match &*issue.read() {
                Some(Ok(d)) => rsx! { IssueDetailView { issue: d.clone() } },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn IssueDetailView(issue: IssueDetailData) -> Element {
    rsx! {
        h1 { "#{issue.ref_} {issue.subject}" }
        if let Some(info) = &issue.status_extra_info {
            span { class: "status-badge", style: "background:{api::safe_css_color(&info.color)}", "{info.name}" }
        }
        p { "{issue.description}" }
    }
}

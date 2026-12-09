use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct RuntimeConfig {
    #[serde(rename = "apiUrl")]
    api_url: String,
}

/// Fetches `/conf.json` (written at container start from `TAIGA_API_URL`, see
/// docker/config_env_subst.sh) and caches the API base URL for `api_base()`.
/// For local dev with `dx serve`, run behind a proxy that serves a `/conf.json`
/// (see README) rather than relying on a silent default here.
pub async fn load_runtime_config() -> Result<(), String> {
    let resp = gloo_net::http::Request::get("/conf.json")
        .send()
        .await
        .map_err(|e| format!("could not reach /conf.json: {e}"))?;
    if !resp.ok() {
        return Err(format!("/conf.json returned HTTP {}", resp.status()));
    }
    let config: RuntimeConfig = resp
        .json()
        .await
        .map_err(|e| format!("/conf.json is not valid JSON: {e}"))?;
    let storage = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .ok_or_else(|| "localStorage is unavailable in this browser".to_string())?;
    storage
        .set_item("tg_api_base", &config.api_url)
        .map_err(|_| "could not write to localStorage".to_string())
}

fn api_base() -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("tg_api_base").ok().flatten())
        .expect("API base URL not set — load_runtime_config() must succeed before any API call")
}

pub fn stored_token() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item("tg_auth_token")
        .ok()?
}

pub fn store_token(token: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("tg_auth_token", token);
    }
}

pub fn clear_token() {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.remove_item("tg_auth_token");
    }
}

#[derive(Serialize)]
struct LoginRequest<'a> {
    #[serde(rename = "type")]
    login_type: &'a str,
    username: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct LoginResponse {
    auth_token: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: String,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub total_fans: i64,
    #[serde(default)]
    pub total_watchers: i64,
    #[serde(default)]
    pub members: Vec<i64>,
    #[serde(default)]
    pub logo_small_url: Option<String>,
    #[serde(default)]
    pub i_am_owner: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApiError(pub String);

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub async fn login(username: &str, password: &str) -> Result<String, ApiError> {
    let body = LoginRequest {
        login_type: "normal",
        username,
        password,
    };
    let resp = gloo_net::http::Request::post(&format!("{}/auth", api_base()))
        .json(&body)
        .map_err(|e| ApiError(e.to_string()))?
        .send()
        .await
        .map_err(|e| ApiError(e.to_string()))?;

    if !resp.ok() {
        return Err(ApiError(format!("Login failed ({})", resp.status())));
    }

    let parsed: LoginResponse = resp.json().await.map_err(|e| ApiError(e.to_string()))?;
    store_token(&parsed.auth_token);
    Ok(parsed.auth_token)
}

/// Status/point colors come from the backend as free-text fields project
/// members can set, and get interpolated straight into a `style` attribute
/// for the color swatch. Reject anything that isn't a plain hex color before
/// it reaches CSS, so a malicious color string can't inject other CSS
/// properties or selectors.
pub fn safe_css_color(color: &str) -> &str {
    let is_hex_color = matches!(color.len(), 4 | 5 | 7 | 9)
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if is_hex_color {
        color
    } else {
        "#888888"
    }
}

async fn authed_get<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let token = stored_token().ok_or_else(|| ApiError("not logged in".to_string()))?;
    let resp = gloo_net::http::Request::get(&format!("{}{}", api_base(), path))
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| ApiError(e.to_string()))?;

    if resp.status() == 401 {
        clear_token();
        return Err(ApiError("session expired, please log in again".to_string()));
    }
    if !resp.ok() {
        return Err(ApiError(format!("Request failed ({})", resp.status())));
    }

    resp.json().await.map_err(|e| ApiError(e.to_string()))
}

async fn authed_send<T: serde::de::DeserializeOwned>(
    method: gloo_net::http::Method,
    path: &str,
    body: &serde_json::Value,
) -> Result<T, ApiError> {
    let token = stored_token().ok_or_else(|| ApiError("not logged in".to_string()))?;
    let req = gloo_net::http::RequestBuilder::new(&format!("{}{}", api_base(), path))
        .method(method)
        .header("Authorization", &format!("Bearer {}", token))
        .json(body)
        .map_err(|e| ApiError(e.to_string()))?;
    let resp = req.send().await.map_err(|e| ApiError(e.to_string()))?;

    if resp.status() == 401 {
        clear_token();
        return Err(ApiError("session expired, please log in again".to_string()));
    }
    if !resp.ok() {
        return Err(ApiError(format!("Request failed ({})", resp.status())));
    }

    resp.json().await.map_err(|e| ApiError(e.to_string()))
}

async fn authed_post<T: serde::de::DeserializeOwned>(
    path: &str,
    body: &serde_json::Value,
) -> Result<T, ApiError> {
    authed_send(gloo_net::http::Method::POST, path, body).await
}

async fn authed_patch<T: serde::de::DeserializeOwned>(
    path: &str,
    body: &serde_json::Value,
) -> Result<T, ApiError> {
    authed_send(gloo_net::http::Method::PATCH, path, body).await
}

async fn authed_delete(path: &str) -> Result<(), ApiError> {
    let token = stored_token().ok_or_else(|| ApiError("not logged in".to_string()))?;
    let resp = gloo_net::http::RequestBuilder::new(&format!("{}{}", api_base(), path))
        .method(gloo_net::http::Method::DELETE)
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| ApiError(e.to_string()))?;

    if resp.status() == 401 {
        clear_token();
        return Err(ApiError("session expired, please log in again".to_string()));
    }
    if !resp.ok() {
        return Err(ApiError(format!("Request failed ({})", resp.status())));
    }
    Ok(())
}

/// Like `authed_send`, but the body is multipart `FormData` (for a real
/// file upload) instead of JSON - the browser sets the multipart
/// `Content-Type` boundary itself, so no header is set here.
async fn authed_upload<T: serde::de::DeserializeOwned>(
    method: gloo_net::http::Method,
    path: &str,
    form: web_sys::FormData,
) -> Result<T, ApiError> {
    let token = stored_token().ok_or_else(|| ApiError("not logged in".to_string()))?;
    let req = gloo_net::http::RequestBuilder::new(&format!("{}{}", api_base(), path))
        .method(method)
        .header("Authorization", &format!("Bearer {}", token))
        .body(form)
        .map_err(|e| ApiError(e.to_string()))?;
    let resp = req.send().await.map_err(|e| ApiError(e.to_string()))?;

    if resp.status() == 401 {
        clear_token();
        return Err(ApiError("session expired, please log in again".to_string()));
    }
    if !resp.ok() {
        return Err(ApiError(format!("Request failed ({})", resp.status())));
    }

    resp.json().await.map_err(|e| ApiError(e.to_string()))
}

pub async fn list_projects() -> Result<Vec<Project>, ApiError> {
    // taiga-back's `member` filter maps straight onto a numeric user id
    // (filter_fields = (("member", "members"), ...) in taiga/projects/api.py)
    // - there's no "me" special case, so that literal just fails Django's
    // int() conversion with a 400.
    let me = get_my_profile().await?;
    authed_get(&format!(
        "/projects?member={}&order_by=user_order&slight=true",
        me.id
    ))
    .await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProjectTemplate {
    pub id: i64,
    pub name: String,
    pub description: String,
}

pub async fn list_project_templates() -> Result<Vec<ProjectTemplate>, ApiError> {
    authed_get("/project-templates").await
}

pub async fn create_project(
    name: &str,
    description: &str,
    is_private: bool,
    creation_template: i64,
) -> Result<Project, ApiError> {
    let body = serde_json::json!({
        "name": name,
        "description": description,
        "is_private": is_private,
        "creation_template": creation_template,
    });
    authed_post("/projects", &body).await
}

/// A row from the dashboard's assigned/watched feeds (`/epics`, `/userstories`,
/// `/tasks`, `/issues` filtered by `assigned_to`/`assigned_users`/`watchers`).
/// All four resources share this subset of fields.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DashboardItem {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_num: i64,
    pub subject: String,
    pub project: i64,
    pub project_extra_info: DashboardProjectInfo,
    #[serde(default)]
    pub status_extra_info: Option<DashboardStatusInfo>,
    #[serde(default)]
    pub assigned_to_extra_info: Option<DashboardUserInfo>,
    pub modified_date: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DashboardProjectInfo {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub logo_small_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DashboardStatusInfo {
    pub name: String,
    #[serde(default)]
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DashboardUserInfo {
    pub full_name_display: String,
    #[serde(default)]
    pub photo: Option<String>,
}

pub async fn dashboard_assigned_epics(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/epics?assigned_to={user_id}&status__is_closed=false"
    ))
    .await
}

pub async fn dashboard_assigned_userstories(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/userstories?assigned_users={user_id}&dashboard=true&is_closed=false"
    ))
    .await
}

pub async fn dashboard_assigned_tasks(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/tasks?assigned_to={user_id}&status__is_closed=false"
    ))
    .await
}

pub async fn dashboard_assigned_issues(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/issues?assigned_to={user_id}&status__is_closed=false"
    ))
    .await
}

pub async fn dashboard_watched_epics(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/epics?status__is_closed=false&watchers={user_id}"
    ))
    .await
}

pub async fn dashboard_watched_userstories(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/userstories?dashboard=true&is_closed=false&watchers={user_id}"
    ))
    .await
}

pub async fn dashboard_watched_tasks(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/tasks?status__is_closed=false&watchers={user_id}"
    ))
    .await
}

pub async fn dashboard_watched_issues(user_id: i64) -> Result<Vec<DashboardItem>, ApiError> {
    authed_get(&format!(
        "/issues?status__is_closed=false&watchers={user_id}"
    ))
    .await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Membership {
    pub id: i64,
    pub full_name_display: String,
    pub role_name: Option<String>,
    #[serde(default)]
    pub photo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProjectOwner {
    pub id: i64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsStatus {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub order: i64,
    pub is_closed: bool,
}

/// Shared shape for task/issue statuses, issue types, priorities and
/// severities: the backend sends each straight from its own DB row, and
/// `is_closed` genuinely doesn't exist on priority/severity/type rows.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct NamedStatus {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub order: i64,
    #[serde(default)]
    pub is_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProjectDetail {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub members: Vec<Membership>,
    pub us_statuses: Vec<UsStatus>,
    pub task_statuses: Vec<NamedStatus>,
    pub issue_statuses: Vec<NamedStatus>,
    pub issue_types: Vec<NamedStatus>,
    pub priorities: Vec<NamedStatus>,
    pub severities: Vec<NamedStatus>,
    pub epic_statuses: Vec<NamedStatus>,
    pub is_private: bool,
    pub is_looking_for_people: bool,
    #[serde(default)]
    pub looking_for_people_note: String,
    pub default_epic_status: Option<i64>,
    pub default_us_status: Option<i64>,
    pub default_points: Option<i64>,
    pub default_task_status: Option<i64>,
    pub default_priority: Option<i64>,
    pub default_severity: Option<i64>,
    pub default_issue_status: Option<i64>,
    pub default_issue_type: Option<i64>,
    pub epics_csv_uuid: Option<String>,
    pub userstories_csv_uuid: Option<String>,
    pub tasks_csv_uuid: Option<String>,
    pub issues_csv_uuid: Option<String>,
    #[serde(default)]
    pub logo_small_url: Option<String>,
    #[serde(default)]
    pub i_am_owner: bool,
    #[serde(default)]
    pub total_fans: i64,
    #[serde(default)]
    pub total_watchers: i64,
    pub owner: ProjectOwner,
    #[serde(default)]
    pub is_backlog_activated: bool,
    #[serde(default)]
    pub is_kanban_activated: bool,
    #[serde(default)]
    pub is_issues_activated: bool,
    #[serde(default)]
    pub is_epics_activated: bool,
    #[serde(default)]
    pub is_wiki_activated: bool,
}

pub async fn get_project(id: i64) -> Result<ProjectDetail, ApiError> {
    authed_get(&format!("/projects/{id}")).await
}

/// The csv download URL itself needs no auth (taiga-back's csv actions are
/// `AllowAny` - the uuid is the credential), so it's a plain link built
/// from the public API base, not fetched through `authed_get`.
pub fn csv_download_url(kind: &str, uuid: &str) -> String {
    format!("{}/{kind}/csv?uuid={uuid}", api_base())
}

/// `kind` is one of "epics", "userstories", "tasks", "issues" - matches
/// both the csv action's own URL segment and the regenerate/delete action
/// name suffix.
pub async fn regenerate_csv_uuid(project_id: i64, kind: &str) -> Result<String, ApiError> {
    #[derive(Deserialize)]
    struct UuidResponse {
        uuid: String,
    }
    let body = serde_json::json!({});
    let resp: UuidResponse = authed_post(
        &format!("/projects/{project_id}/regenerate_{kind}_csv_uuid"),
        &body,
    )
    .await?;
    Ok(resp.uuid)
}

pub async fn delete_csv_uuid(project_id: i64, kind: &str) -> Result<(), ApiError> {
    let body = serde_json::json!({});
    let _: serde_json::Value = authed_post(
        &format!("/projects/{project_id}/delete_{kind}_csv_uuid"),
        &body,
    )
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StatusExtraInfo {
    pub name: String,
    pub color: String,
    pub is_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Milestone {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub closed: bool,
    pub estimated_start: String,
    pub estimated_finish: String,
}

pub async fn list_milestones(project_id: i64) -> Result<Vec<Milestone>, ApiError> {
    authed_get(&format!("/milestones?project={project_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MilestoneNestedStory {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MilestoneDetail {
    pub id: i64,
    pub name: String,
    pub user_stories: Vec<MilestoneNestedStory>,
}

pub async fn get_milestone(id: i64) -> Result<MilestoneDetail, ApiError> {
    authed_get(&format!("/milestones/{id}")).await
}

pub async fn list_tasks_for_milestone(milestone_id: i64) -> Result<Vec<Task>, ApiError> {
    authed_get(&format!("/tasks?milestone={milestone_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TimelineEntry {
    pub id: i64,
    pub event_type: String,
    pub created: String,
    /// Loosely typed on purpose: its shape depends on `event_type` (the
    /// affected object sits under a key named after it - "task", "epic",
    /// "userstory"... - alongside `user` and, for a change event,
    /// `values_diff`). See `timeline::summarize` for how it's read.
    pub data: serde_json::Value,
}

pub async fn get_project_timeline(project_id: i64) -> Result<Vec<TimelineEntry>, ApiError> {
    authed_get(&format!("/timeline/project/{project_id}?only_relevant=1")).await
}

/// `/timeline/profile/{user_id}` is the same `TimelineSerializer` shape as
/// the project timeline, just scoped to one user's own activity across
/// every project they belong to, instead of one project's activity.
pub async fn get_profile_timeline(user_id: i64) -> Result<Vec<TimelineEntry>, ApiError> {
    authed_get(&format!("/timeline/profile/{user_id}?only_relevant=1")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UserStory {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub milestone: Option<i64>,
    pub is_closed: bool,
    pub backlog_order: i64,
    pub kanban_order: i64,
    pub project: i64,
}

/// Stories not yet assigned to a sprint — the backlog pool.
pub async fn list_backlog_user_stories(project_id: i64) -> Result<Vec<UserStory>, ApiError> {
    authed_get(&format!("/userstories?project={project_id}&milestone=null")).await
}

/// All of a project's stories, for grouping by status into kanban columns.
pub async fn list_kanban_user_stories(project_id: i64) -> Result<Vec<UserStory>, ApiError> {
    authed_get(&format!("/userstories?project={project_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UserStoryDetail {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub description: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub milestone: Option<i64>,
    pub is_closed: bool,
    pub project: i64,
    /// Each element is either a plain tag name or a `[name, hex-color-or-null]`
    /// pair (`TagsAndTagsColorsField` accepts and stores either shape) -
    /// `serde_json::Value` so an existing mixed-shape project's tags don't
    /// fail to deserialize. Writes always send the flat name-only form.
    #[serde(default)]
    pub tags: Vec<serde_json::Value>,
    /// `{role_id: points_id}` for every computable role - taiga-back
    /// auto-creates one `RolePoints` row per computable role when the
    /// story is first saved (`UserStory.save()`), defaulting to the
    /// project's `default_points`, so this is never missing an entry for
    /// a role that actually estimates stories.
    #[serde(default)]
    pub points: std::collections::HashMap<String, Option<i64>>,
}

pub fn tag_name(tag: &serde_json::Value) -> String {
    match tag {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(arr) => arr
            .first()
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        _ => String::new(),
    }
}

pub async fn get_user_story(id: i64) -> Result<UserStoryDetail, ApiError> {
    authed_get(&format!("/userstories/{id}")).await
}

pub async fn create_user_story(
    project_id: i64,
    subject: &str,
    status: Option<i64>,
) -> Result<UserStoryDetail, ApiError> {
    let body = serde_json::json!({ "project": project_id, "subject": subject, "status": status });
    authed_post("/userstories", &body).await
}

/// `patch` carries only the fields being changed (`subject`, `description`,
/// `status`, `backlog_order`, `kanban_order`, or `comment` to add one) —
/// the backend only updates what's present.
pub async fn update_user_story(
    id: i64,
    patch: serde_json::Value,
) -> Result<UserStoryDetail, ApiError> {
    authed_patch(&format!("/userstories/{id}"), &patch).await
}

pub async fn delete_user_story(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/userstories/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Issue {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub is_closed: bool,
}

pub async fn list_issues(project_id: i64) -> Result<Vec<Issue>, ApiError> {
    authed_get(&format!("/issues?project={project_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IssueDetail {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub description: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub is_closed: bool,
}

pub async fn get_issue(id: i64) -> Result<IssueDetail, ApiError> {
    authed_get(&format!("/issues/{id}")).await
}

pub async fn create_issue(project_id: i64, subject: &str) -> Result<IssueDetail, ApiError> {
    let body = serde_json::json!({ "project": project_id, "subject": subject });
    authed_post("/issues", &body).await
}

pub async fn update_issue(id: i64, patch: serde_json::Value) -> Result<IssueDetail, ApiError> {
    authed_patch(&format!("/issues/{id}"), &patch).await
}

pub async fn delete_issue(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/issues/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Task {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    // the `/tasks?user_story=` list endpoint omits this (only a single
    // task's own GET includes it) - this struct is only ever used for
    // that list today, so there's nothing to keep it in sync with.
    #[serde(default)]
    pub description: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub is_closed: bool,
    pub user_story: Option<i64>,
}

pub async fn list_tasks_for_story(user_story_id: i64) -> Result<Vec<Task>, ApiError> {
    authed_get(&format!("/tasks?user_story={user_story_id}")).await
}

pub async fn create_task(
    project_id: i64,
    user_story_id: i64,
    subject: &str,
    status: Option<i64>,
) -> Result<Task, ApiError> {
    let body = serde_json::json!({
        "project": project_id,
        "user_story": user_story_id,
        "subject": subject,
        "status": status,
    });
    authed_post("/tasks", &body).await
}

pub async fn update_task(id: i64, patch: serde_json::Value) -> Result<Task, ApiError> {
    authed_patch(&format!("/tasks/{id}"), &patch).await
}

pub async fn delete_task(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/tasks/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CommentAuthor {
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Comment {
    /// A UUID, not Taiga's usual numeric id - the history store assigns
    /// these itself rather than reusing the resource's id sequence.
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub comment_html: String,
    pub user: CommentAuthor,
}

/// `kind` is the history endpoint's resource name: "userstory", "task",
/// "issue" or "epic". Adding a comment is a normal PATCH on the resource
/// itself with a `comment` field — the backend turns that into a history
/// entry, there's no separate "create comment" endpoint.
pub async fn list_comments(kind: &str, id: i64) -> Result<Vec<Comment>, ApiError> {
    authed_get(&format!("/history/{kind}/{id}?type=comment")).await
}

/// Same `/history/{kind}/{id}` endpoint as `list_comments`, without the
/// `?type=comment` filter, so it also returns plain field-change entries
/// (status changes, assignment changes, etc.) - the full history, not
/// just the comment feed already shown inline on the detail page.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HistoryEntry {
    /// A UUID, not Taiga's usual numeric id - same as `Comment::id`.
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub comment_html: String,
    pub user: CommentAuthor,
    #[serde(default)]
    pub values_diff: serde_json::Value,
}

pub async fn list_history(kind: &str, id: i64) -> Result<Vec<HistoryEntry>, ApiError> {
    authed_get(&format!("/history/{kind}/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Epic {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub color: String,
    pub is_closed: bool,
    pub status: Option<i64>,
    pub status_extra_info: Option<StatusExtraInfo>,
}

pub async fn list_epics(project_id: i64) -> Result<Vec<Epic>, ApiError> {
    authed_get(&format!("/epics?project={project_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EpicDetail {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub description: String,
    pub color: String,
    pub is_closed: bool,
    pub status: Option<i64>,
    pub status_extra_info: Option<StatusExtraInfo>,
}

pub async fn get_epic(id: i64) -> Result<EpicDetail, ApiError> {
    authed_get(&format!("/epics/{id}")).await
}

pub async fn create_epic(project_id: i64, subject: &str) -> Result<EpicDetail, ApiError> {
    let body = serde_json::json!({ "project": project_id, "subject": subject });
    authed_post("/epics", &body).await
}

pub async fn update_epic(id: i64, patch: serde_json::Value) -> Result<EpicDetail, ApiError> {
    authed_patch(&format!("/epics/{id}"), &patch).await
}

pub async fn delete_epic(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/epics/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EpicRelatedStory {
    pub user_story: i64,
}

pub async fn list_epic_related_stories(epic_id: i64) -> Result<Vec<EpicRelatedStory>, ApiError> {
    authed_get(&format!("/epics/{epic_id}/related_userstories")).await
}

pub async fn link_epic_to_story(epic_id: i64, user_story_id: i64) -> Result<(), ApiError> {
    let body = serde_json::json!({ "user_story": user_story_id });
    authed_post::<serde_json::Value>(&format!("/epics/{epic_id}/related_userstories"), &body)
        .await?;
    Ok(())
}

pub async fn unlink_epic_from_story(epic_id: i64, user_story_id: i64) -> Result<(), ApiError> {
    authed_delete(&format!(
        "/epics/{epic_id}/related_userstories/{user_story_id}"
    ))
    .await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WikiPage {
    pub id: i64,
    pub slug: String,
    pub content: String,
    pub html: String,
    pub version: i64,
}

pub async fn list_wiki_pages(project_id: i64) -> Result<Vec<WikiPage>, ApiError> {
    authed_get(&format!("/wiki?project={project_id}")).await
}

pub async fn get_wiki_page(id: i64) -> Result<WikiPage, ApiError> {
    authed_get(&format!("/wiki/{id}")).await
}

pub async fn create_wiki_page(
    project_id: i64,
    slug: &str,
    content: &str,
) -> Result<WikiPage, ApiError> {
    let body = serde_json::json!({ "project": project_id, "slug": slug, "content": content });
    authed_post("/wiki", &body).await
}

pub async fn update_wiki_page(id: i64, content: &str) -> Result<WikiPage, ApiError> {
    let body = serde_json::json!({ "content": content });
    authed_patch(&format!("/wiki/{id}"), &body).await
}

pub async fn delete_wiki_page(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/wiki/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UserProfile {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub bio: String,
    pub lang: String,
    pub theme: String,
    pub timezone: String,
}

pub async fn get_my_profile() -> Result<UserProfile, ApiError> {
    authed_get("/users/me").await
}

/// `lang`/`theme`/`timezone` are free-form server-validated strings (no
/// enumerated choices endpoint exists - the language list in particular
/// is a server-side setting, not something the client should hardcode a
/// stale copy of), so they're plain text inputs, validated server-side.
pub async fn update_my_profile(
    id: i64,
    full_name: &str,
    bio: &str,
    lang: &str,
    theme: &str,
    timezone: &str,
) -> Result<UserProfile, ApiError> {
    let body = serde_json::json!({
        "full_name": full_name,
        "bio": bio,
        "lang": lang,
        "theme": theme,
        "timezone": timezone,
    });
    authed_patch(&format!("/users/{id}"), &body).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WebNotification {
    pub id: i64,
    /// A numeric event code (assigned/mentioned/comment/...), not a string.
    pub event_type: i64,
    pub created: String,
    pub read: Option<String>,
    /// Shape varies by `event_type` (assigned/mentioned/comment/...) — not
    /// modeled further here, this is a notification list, not per-type
    /// rendering of every event.
    #[serde(default)]
    pub data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct WebNotificationPage {
    objects: Vec<WebNotification>,
}

pub async fn list_notifications(only_unread: bool) -> Result<Vec<WebNotification>, ApiError> {
    let path = if only_unread {
        "/web-notifications?only_unread=true"
    } else {
        "/web-notifications"
    };
    let page: WebNotificationPage = authed_get(path).await?;
    Ok(page.objects)
}

pub async fn mark_notification_read(id: i64) -> Result<(), ApiError> {
    let body = serde_json::json!({});
    authed_send::<serde_json::Value>(
        gloo_net::http::Method::PATCH,
        &format!("/web-notifications/{id}/set-as-read"),
        &body,
    )
    .await?;
    Ok(())
}

pub async fn mark_all_notifications_read() -> Result<(), ApiError> {
    let body = serde_json::json!({});
    authed_post::<serde_json::Value>("/web-notifications/set-as-read", &body).await?;
    Ok(())
}

pub async fn update_project_settings(
    id: i64,
    name: &str,
    description: &str,
) -> Result<Project, ApiError> {
    let body = serde_json::json!({ "name": name, "description": description });
    authed_patch(&format!("/projects/{id}"), &body).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Role {
    pub id: i64,
    pub name: String,
}

pub async fn list_roles(project_id: i64) -> Result<Vec<Role>, ApiError> {
    authed_get(&format!("/roles?project={project_id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MembershipDetail {
    pub id: i64,
    pub full_name: String,
    pub role_name: Option<String>,
    pub role: i64,
    pub is_owner: bool,
}

pub async fn list_memberships(project_id: i64) -> Result<Vec<MembershipDetail>, ApiError> {
    authed_get(&format!("/memberships?project={project_id}")).await
}

pub async fn invite_member(
    project_id: i64,
    username: &str,
    role_id: i64,
) -> Result<MembershipDetail, ApiError> {
    let body = serde_json::json!({ "project": project_id, "username": username, "role": role_id });
    authed_post("/memberships", &body).await
}

pub async fn remove_membership(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/memberships/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CustomAttributeDef {
    pub id: i64,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub type_: String,
}

/// `kind` is one of "userstory", "task", "issue", "epic" - the singular
/// form used by taiga-back's 4 parallel definition endpoints
/// (`{kind}-custom-attributes`). Values live under the plural resource
/// path instead (`{plural}/custom-attributes-values/{id}`).
fn custom_attributes_plural(kind: &str) -> &'static str {
    match kind {
        "userstory" => "userstories",
        "task" => "tasks",
        "issue" => "issues",
        "epic" => "epics",
        _ => unreachable!("unknown custom attribute kind: {kind}"),
    }
}

pub async fn list_custom_attributes(
    kind: &str,
    project_id: i64,
) -> Result<Vec<CustomAttributeDef>, ApiError> {
    authed_get(&format!("/{kind}-custom-attributes?project={project_id}")).await
}

pub async fn create_custom_attribute(
    kind: &str,
    project_id: i64,
    name: &str,
    type_: &str,
) -> Result<CustomAttributeDef, ApiError> {
    let body = serde_json::json!({ "project": project_id, "name": name, "type": type_, "description": "" });
    authed_post(&format!("/{kind}-custom-attributes"), &body).await
}

pub async fn delete_custom_attribute(kind: &str, id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/{kind}-custom-attributes/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CustomAttributesValues {
    pub attributes_values: serde_json::Value,
    pub version: i64,
}

pub async fn get_custom_attributes_values(
    kind: &str,
    resource_id: i64,
) -> Result<CustomAttributesValues, ApiError> {
    let plural = custom_attributes_plural(kind);
    authed_get(&format!("/{plural}/custom-attributes-values/{resource_id}")).await
}

pub async fn update_custom_attributes_values(
    kind: &str,
    resource_id: i64,
    attributes_values: serde_json::Value,
    version: i64,
) -> Result<CustomAttributesValues, ApiError> {
    let plural = custom_attributes_plural(kind);
    let body = serde_json::json!({ "attributes_values": attributes_values, "version": version });
    authed_patch(
        &format!("/{plural}/custom-attributes-values/{resource_id}"),
        &body,
    )
    .await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Webhook {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub key: String,
}

pub async fn list_webhooks(project_id: i64) -> Result<Vec<Webhook>, ApiError> {
    authed_get(&format!("/webhooks?project={project_id}")).await
}

pub async fn create_webhook(
    project_id: i64,
    name: &str,
    url: &str,
    key: &str,
) -> Result<Webhook, ApiError> {
    let body = serde_json::json!({ "project": project_id, "name": name, "url": url, "key": key });
    authed_post("/webhooks", &body).await
}

pub async fn delete_webhook(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/webhooks/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WebhookLog {
    pub status: i64,
    pub created: String,
}

pub async fn test_webhook(id: i64) -> Result<WebhookLog, ApiError> {
    let body = serde_json::json!({});
    authed_post(&format!("/webhooks/{id}/test"), &body).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Attachment {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub url: String,
    pub description: String,
}

pub async fn list_us_attachments(
    project_id: i64,
    user_story_id: i64,
) -> Result<Vec<Attachment>, ApiError> {
    authed_get(&format!(
        "/userstories/attachments?project={project_id}&object_id={user_story_id}"
    ))
    .await
}

pub async fn delete_us_attachment(id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/userstories/attachments/{id}")).await
}

/// Uploads a file as a user story attachment. `taiga-back` sets the
/// resource's `content_type` from which per-type endpoint is hit
/// (`userstories/attachments` here) - the client only sends `project`,
/// `object_id` and the file itself, as multipart form data (required
/// since `attached_file` is a real file upload, not JSON).
pub async fn upload_us_attachment(
    project_id: i64,
    user_story_id: i64,
    file_name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<Attachment, ApiError> {
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&array);
    let blob_opts = web_sys::BlobPropertyBag::new();
    blob_opts.set_type(content_type);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &blob_opts)
        .map_err(|e| ApiError(format!("{e:?}")))?;

    let form = web_sys::FormData::new().map_err(|e| ApiError(format!("{e:?}")))?;
    form.append_with_str("project", &project_id.to_string())
        .map_err(|e| ApiError(format!("{e:?}")))?;
    form.append_with_str("object_id", &user_story_id.to_string())
        .map_err(|e| ApiError(format!("{e:?}")))?;
    form.append_with_blob_and_filename("attached_file", &blob, file_name)
        .map_err(|e| ApiError(format!("{e:?}")))?;

    authed_upload(
        gloo_net::http::Method::POST,
        "/userstories/attachments",
        form,
    )
    .await
}

/// `path` is one of the 7 status-like/simple lookup-list endpoints
/// (`userstory-statuses`, `task-statuses`, `issue-statuses`,
/// `epic-statuses`, `priorities`, `severities`, `issue-types`) - all 7
/// share the same `{project, name, color}` create shape and `NamedStatus`
/// response shape (priority/severity/issue-type rows simply have no
/// `is_closed`, hence that field's `#[serde(default)]`). Editing an
/// existing row's fields, and reordering, aren't built - add/remove only.
pub async fn list_lookup(path: &str, project_id: i64) -> Result<Vec<NamedStatus>, ApiError> {
    authed_get(&format!("/{path}?project={project_id}")).await
}

pub async fn create_lookup(
    path: &str,
    project_id: i64,
    name: &str,
    color: &str,
) -> Result<NamedStatus, ApiError> {
    let body = serde_json::json!({ "project": project_id, "name": name, "color": color });
    authed_post(&format!("/{path}"), &body).await
}

pub async fn delete_lookup(path: &str, id: i64) -> Result<(), ApiError> {
    authed_delete(&format!("/{path}/{id}")).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Swimlane {
    pub id: i64,
    pub name: String,
    pub order: i64,
}

pub async fn list_swimlanes(project_id: i64) -> Result<Vec<Swimlane>, ApiError> {
    authed_get(&format!("/swimlanes?project={project_id}")).await
}

pub async fn create_swimlane(project_id: i64, name: &str) -> Result<Swimlane, ApiError> {
    let body = serde_json::json!({ "project": project_id, "name": name });
    authed_post("/swimlanes", &body).await
}

/// `move_to` is required by taiga-back's `MoveOnDestroySwimlaneMixin`
/// whenever more than one swimlane remains on the project - its stories
/// need a destination swimlane before this one can go. Deleting the last
/// swimlane needs no `moveTo` (every story's swimlane becomes `None`).
pub async fn delete_swimlane(id: i64, move_to: Option<i64>) -> Result<(), ApiError> {
    let path = match move_to {
        Some(target) => format!("/swimlanes/{id}?moveTo={target}"),
        None => format!("/swimlanes/{id}"),
    };
    authed_delete(&path).await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PointsDef {
    pub id: i64,
    pub name: String,
    pub value: Option<f64>,
}

pub async fn list_points(project_id: i64) -> Result<Vec<PointsDef>, ApiError> {
    authed_get(&format!("/points?project={project_id}")).await
}

pub async fn create_points(
    project_id: i64,
    name: &str,
    value: Option<f64>,
) -> Result<PointsDef, ApiError> {
    let body = serde_json::json!({ "project": project_id, "name": name, "value": value });
    authed_post("/points", &body).await
}

/// The fixed set of per-role permission strings `Role.permissions` accepts
/// (`MEMBERS_PERMISSIONS` in taiga-back's `permissions/choices.py`, a code
/// constant rather than a server setting, so the server validates against
/// this exact list and it's safe to mirror client-side). `ADMINS_PERMISSIONS`
/// (project/member/role admin) aren't included: the model field's `choices`
/// only allows `MEMBERS_PERMISSIONS` values.
pub const MEMBER_PERMISSIONS: &[(&str, &str)] = &[
    ("view_project", "View project"),
    ("view_milestones", "View milestones"),
    ("add_milestone", "Add milestone"),
    ("modify_milestone", "Modify milestone"),
    ("delete_milestone", "Delete milestone"),
    ("view_epics", "View epic"),
    ("add_epic", "Add epic"),
    ("modify_epic", "Modify epic"),
    ("comment_epic", "Comment epic"),
    ("delete_epic", "Delete epic"),
    ("view_us", "View user story"),
    ("add_us", "Add user story"),
    ("modify_us", "Modify user story"),
    ("comment_us", "Comment user story"),
    ("delete_us", "Delete user story"),
    ("view_tasks", "View tasks"),
    ("add_task", "Add task"),
    ("modify_task", "Modify task"),
    ("comment_task", "Comment task"),
    ("delete_task", "Delete task"),
    ("view_issues", "View issues"),
    ("add_issue", "Add issue"),
    ("modify_issue", "Modify issue"),
    ("comment_issue", "Comment issue"),
    ("delete_issue", "Delete issue"),
    ("view_wiki_pages", "View wiki pages"),
    ("add_wiki_page", "Add wiki page"),
    ("modify_wiki_page", "Modify wiki page"),
    ("comment_wiki_page", "Comment wiki page"),
    ("delete_wiki_page", "Delete wiki page"),
    ("view_wiki_links", "View wiki links"),
    ("add_wiki_link", "Add wiki link"),
    ("modify_wiki_link", "Modify wiki link"),
    ("delete_wiki_link", "Delete wiki link"),
];

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RoleDetail {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

pub async fn list_role_details(project_id: i64) -> Result<Vec<RoleDetail>, ApiError> {
    authed_get(&format!("/roles?project={project_id}")).await
}

pub async fn update_role_permissions(
    id: i64,
    permissions: Vec<String>,
) -> Result<RoleDetail, ApiError> {
    let body = serde_json::json!({ "permissions": permissions });
    authed_patch(&format!("/roles/{id}"), &body).await
}

pub async fn update_project_privacy(
    id: i64,
    is_private: bool,
    is_looking_for_people: bool,
    looking_for_people_note: &str,
) -> Result<Project, ApiError> {
    let body = serde_json::json!({
        "is_private": is_private,
        "is_looking_for_people": is_looking_for_people,
        "looking_for_people_note": looking_for_people_note,
    });
    authed_patch(&format!("/projects/{id}"), &body).await
}

/// `defaults` is built by the caller as `{field_name: id_or_null}` for
/// whichever of the 8 `default_*` fields changed - PATCH only ever needs
/// the changed fields, not the whole set.
pub async fn update_project_defaults(
    id: i64,
    defaults: serde_json::Value,
) -> Result<Project, ApiError> {
    authed_patch(&format!("/projects/{id}"), &defaults).await
}

/// One shared shape for every search-result category - taiga-back's
/// serializers for epic/task/issue all return `{id, ref, subject, status}`,
/// user story adds fields this UI doesn't need, and wiki pages are just
/// `{id, slug}`, hence `ref_`/`subject` being optional.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SearchResultItem {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: Option<i64>,
    pub subject: Option<String>,
    pub slug: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SearchResults {
    #[serde(default)]
    pub epics: Vec<SearchResultItem>,
    #[serde(default)]
    pub userstories: Vec<SearchResultItem>,
    #[serde(default)]
    pub tasks: Vec<SearchResultItem>,
    #[serde(default)]
    pub issues: Vec<SearchResultItem>,
    #[serde(default)]
    pub wikipages: Vec<SearchResultItem>,
}

pub async fn search_project(project_id: i64, text: &str) -> Result<SearchResults, ApiError> {
    let encoded = js_sys::encode_uri_component(text)
        .as_string()
        .unwrap_or_default();
    authed_get(&format!("/search?project={project_id}&text={encoded}")).await
}

/// `GET /projects?discover_mode=true&q=...` - taiga-back's
/// `DiscoverModeFilterBackend` restricts this to projects visible even to
/// an anonymous user (`anon_permissions` contains `view_project`), which is
/// exactly "public projects", without needing a separate public/private
/// flag check client-side.
pub async fn discover_projects(query: &str) -> Result<Vec<Project>, ApiError> {
    let encoded = js_sys::encode_uri_component(query)
        .as_string()
        .unwrap_or_default();
    authed_get(&format!("/projects?discover_mode=true&q={encoded}")).await
}

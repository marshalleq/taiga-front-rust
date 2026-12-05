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
}

#[derive(Debug, Clone)]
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
        return Err(ApiError(format!(
            "Login failed ({})",
            resp.status()
        )));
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
    if is_hex_color { color } else { "#888888" }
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

pub async fn list_projects() -> Result<Vec<Project>, ApiError> {
    authed_get("/projects?member=me").await
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Membership {
    pub id: i64,
    pub full_name_display: String,
    pub role_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsStatus {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub order: i64,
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
}

pub async fn get_project(id: i64) -> Result<ProjectDetail, ApiError> {
    authed_get(&format!("/projects/{id}")).await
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
pub struct UserStory {
    pub id: i64,
    #[serde(rename = "ref")]
    pub ref_: i64,
    pub subject: String,
    pub status: i64,
    pub status_extra_info: Option<StatusExtraInfo>,
    pub milestone: Option<i64>,
    pub is_closed: bool,
}

/// Stories not yet assigned to a sprint — the backlog pool.
pub async fn list_backlog_user_stories(project_id: i64) -> Result<Vec<UserStory>, ApiError> {
    authed_get(&format!(
        "/userstories?project={project_id}&milestone=null"
    ))
    .await
}

/// All of a project's stories, for grouping by status into kanban columns.
pub async fn list_kanban_user_stories(project_id: i64) -> Result<Vec<UserStory>, ApiError> {
    authed_get(&format!("/userstories?project={project_id}")).await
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

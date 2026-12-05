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

pub async fn list_projects() -> Result<Vec<Project>, ApiError> {
    let token = stored_token().ok_or_else(|| ApiError("not logged in".to_string()))?;
    let resp = gloo_net::http::Request::get(&format!("{}/projects?member=me", api_base()))
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| ApiError(e.to_string()))?;

    if resp.status() == 401 {
        clear_token();
        return Err(ApiError("session expired, please log in again".to_string()));
    }
    if !resp.ok() {
        return Err(ApiError(format!(
            "Could not load projects ({})",
            resp.status()
        )));
    }

    resp.json().await.map_err(|e| ApiError(e.to_string()))
}

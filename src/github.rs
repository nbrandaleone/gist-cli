use chrono::{DateTime, Utc};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

const API_BASE_URL: &str = "https://api.github.com";
const API_VERSION: &str = "2022-11-28";
const USER_AGENT_VAL: &str = "gist-cli-rs";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default, rename = "type")]
    pub file_type: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub raw_url: Option<String>,
    #[serde(default)]
    pub size: Option<usize>,
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gist {
    pub id: String,
    #[serde(default)]
    pub description: Option<String>,
    pub public: bool,
    pub html_url: String,
    #[serde(default)]
    pub files: BTreeMap<String, File>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Gist {
    pub fn filenames(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    pub fn title(&self) -> String {
        if let Some(ref desc) = self.description {
            let trimmed = desc.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        if let Some(first_filename) = self.files.keys().next() {
            return first_filename.clone();
        }
        self.id.clone()
    }
}

#[derive(Debug, Clone)]
pub struct CreateGistInput {
    pub description: String,
    pub public: bool,
    pub filename: String,
    pub content: String,
}

#[derive(Clone)]
pub struct Client {
    client: reqwest::Client,
    token: String,
}

#[derive(Deserialize)]
struct ApiErrorResponse {
    message: Option<String>,
}

impl Client {
    pub fn new(token: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            token: token.trim().to_string(),
        }
    }

    fn default_headers(&self) -> Result<HeaderMap, String> {
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/vnd.github+json"),
        );
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT_VAL));
        headers.insert(
            "X-GitHub-Api-Version",
            HeaderValue::from_static(API_VERSION),
        );
        let auth_val = format!("Bearer {}", self.token);
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&auth_val).map_err(|e| format!("Invalid auth header: {}", e))?,
        );
        Ok(headers)
    }

    async fn handle_error(&self, resp: reqwest::Response) -> String {
        let status = resp.status();
        if let Ok(err_resp) = resp.json::<ApiErrorResponse>().await {
            if let Some(msg) = err_resp.message {
                return format!("github api: {} (status {})", msg, status.as_u16());
            }
        }
        format!("github api: unexpected status {}", status.as_u16())
    }

    pub async fn list_gists(&self) -> Result<Vec<Gist>, String> {
        let mut all = Vec::new();
        let mut page = 1;
        loop {
            let url = format!("{}/gists?per_page=100&page={}", API_BASE_URL, page);
            let headers = self.default_headers()?;
            let resp = self
                .client
                .get(&url)
                .headers(headers)
                .send()
                .await
                .map_err(|e| format!("Request failed: {}", e))?;

            if !resp.status().is_success() {
                return Err(self.handle_error(resp).await);
            }

            let batch: Vec<Gist> = resp
                .json()
                .await
                .map_err(|e| format!("Failed to parse gists list: {}", e))?;

            let batch_len = batch.len();
            all.extend(batch);

            if batch_len < 100 {
                break;
            }
            page += 1;
        }
        Ok(all)
    }

    pub async fn get_gist(&self, id: &str) -> Result<Gist, String> {
        let url = format!("{}/gists/{}", API_BASE_URL, id);
        let headers = self.default_headers()?;
        let resp = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !resp.status().is_success() {
            return Err(self.handle_error(resp).await);
        }

        let gist: Gist = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse gist detail: {}", e))?;
        Ok(gist)
    }

    pub async fn create_gist(&self, input: CreateGistInput) -> Result<Gist, String> {
        let url = format!("{}/gists", API_BASE_URL);
        let mut headers = self.default_headers()?;
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let payload = serde_json::json!({
            "description": input.description,
            "public": input.public,
            "files": {
                input.filename: {
                    "content": input.content
                }
            }
        });

        let resp = self
            .client
            .post(&url)
            .headers(headers)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        // GitHub returns 201 Created on success; match the Go client which
        // treats any other status as an error.
        if resp.status() != reqwest::StatusCode::CREATED {
            return Err(self.handle_error(resp).await);
        }

        let gist: Gist = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse created gist: {}", e))?;
        Ok(gist)
    }
}

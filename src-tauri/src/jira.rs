use crate::models::{BugIssue, ConnectionTestResult, JiraProject};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{NaiveDate, Utc};
use reqwest::{header, Client, Response, StatusCode};
use serde::Deserialize;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum JiraError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Authentication failed (HTTP {0}): check your email and API token")]
    Unauthorized(u16),
    #[error("Jira API error (HTTP {0}): {1}")]
    Api(u16, String),
    #[error("Rate limited by Jira API after retries")]
    RateLimited,
    #[error("Invalid Jira base URL: {0}")]
    InvalidUrl(String),
}

#[derive(Clone)]
pub struct JiraClient {
    client: Client,
    base_url: String,
    auth_header: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MyselfResponse {
    account_id: String,
    display_name: String,
    email_address: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProjectSearchResponse {
    values: Vec<JiraProjectRaw>,
    #[serde(rename = "isLast")]
    is_last: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct JiraProjectRaw {
    id: String,
    key: String,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchJqlResponse {
    issues: Vec<RawIssue>,
    next_page_token: Option<String>,
    #[serde(default)]
    is_last: bool,
}

#[derive(Debug, Deserialize)]
struct RawIssue {
    id: String,
    key: String,
    fields: RawFields,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFields {
    summary: Option<String>,
    priority: Option<RawPriority>,
    status: Option<RawStatus>,
    assignee: Option<RawUser>,
    reporter: Option<RawUser>,
    created: Option<String>,
    updated: Option<String>,
    duedate: Option<String>,
    comment: Option<RawCommentContainer>,
    project: Option<RawProjectField>,
}

#[derive(Debug, Deserialize)]
struct RawPriority {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStatus {
    name: String,
    status_category: Option<RawStatusCategory>,
}

#[derive(Debug, Deserialize)]
struct RawStatusCategory {
    key: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawUser {
    account_id: Option<String>,
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawCommentContainer {
    total: Option<i64>,
    comments: Option<Vec<RawComment>>,
}

#[derive(Debug, Deserialize)]
struct RawComment {
    author: Option<RawUser>,
    created: Option<String>,
    body: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct RawProjectField {
    key: String,
}

impl JiraClient {
    pub fn new(base_url: &str, email: &str, api_token: &str) -> Result<Self, JiraError> {
        let normalized = normalize_base_url(base_url)?;
        let credentials = format!("{}:{}", email.trim(), api_token.trim());
        let encoded = STANDARD.encode(credentials.as_bytes());
        let auth_header = format!("Basic {}", encoded);

        let mut builder = Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("JiraBugWatcher-macOS/0.1.0");
        if normalized.contains("127.0.0.1") || normalized.contains("localhost") {
            builder = builder.no_proxy();
        }
        let client = builder.build()?;

        Ok(Self {
            client,
            base_url: normalized,
            auth_header,
        })
    }

    async fn get_with_retry(&self, url: &str, query: &[(&str, String)]) -> Result<Response, JiraError> {
        let mut attempts = 0;
        let max_attempts = 4;

        loop {
            attempts += 1;
            let resp = self
                .client
                .get(url)
                .header(header::AUTHORIZATION, &self.auth_header)
                .header(header::ACCEPT, "application/json")
                .query(query)
                .send()
                .await;

            match resp {
                Ok(r) => {
                    let status = r.status();
                    if status.is_success() {
                        return Ok(r);
                    }
                    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                        return Err(JiraError::Unauthorized(status.as_u16()));
                    }
                    if status == StatusCode::TOO_MANY_REQUESTS {
                        if attempts >= max_attempts {
                            return Err(JiraError::RateLimited);
                        }
                        let wait_secs = r
                            .headers()
                            .get(header::RETRY_AFTER)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| s.parse::<u64>().ok())
                            .unwrap_or(5)
                            .min(30);
                        tokio::time::sleep(Duration::from_secs(wait_secs)).await;
                        continue;
                    }
                    if status.is_server_error() && attempts < max_attempts {
                        tokio::time::sleep(Duration::from_secs(1 << (attempts - 1))).await;
                        continue;
                    }
                    let body = r.text().await.unwrap_or_default();
                    return Err(JiraError::Api(status.as_u16(), body));
                }
                Err(e) => {
                    if attempts < max_attempts && (e.is_timeout() || e.is_connect()) {
                        tokio::time::sleep(Duration::from_secs(1 << (attempts - 1))).await;
                        continue;
                    }
                    return Err(JiraError::Http(e));
                }
            }
        }
    }

    pub async fn test_connection(&self) -> ConnectionTestResult {
        let url = format!("{}/rest/api/3/myself", self.base_url);
        match self.get_with_retry(&url, &[]).await {
            Ok(resp) => match resp.json::<MyselfResponse>().await {
                Ok(me) => ConnectionTestResult {
                    success: true,
                    display_name: Some(me.display_name),
                    account_id: Some(me.account_id),
                    email: me.email_address,
                    error: None,
                },
                Err(e) => ConnectionTestResult {
                    success: false,
                    display_name: None,
                    account_id: None,
                    email: None,
                    error: Some(format!("Invalid response from Jira: {}", e)),
                },
            },
            Err(e) => ConnectionTestResult {
                success: false,
                display_name: None,
                account_id: None,
                email: None,
                error: Some(e.to_string()),
            },
        }
    }

    pub async fn list_projects(&self) -> Result<Vec<JiraProject>, JiraError> {
        let mut projects = Vec::new();
        let mut start_at = 0usize;
        let max_results = 50usize;

        loop {
            let url = format!("{}/rest/api/3/project/search", self.base_url);
            let resp = self
                .get_with_retry(
                    &url,
                    &[
                        ("startAt", start_at.to_string()),
                        ("maxResults", max_results.to_string()),
                    ],
                )
                .await?;
            let page: ProjectSearchResponse = resp.json().await?;
            let count = page.values.len();
            for p in page.values {
                projects.push(JiraProject {
                    id: p.id,
                    key: p.key,
                    name: p.name,
                });
            }
            if page.is_last.unwrap_or(true) || count == 0 {
                break;
            }
            start_at += count;
        }
        Ok(projects)
    }

    pub async fn fetch_bugs(
        &self,
        jql: &str,
        current_account_id: &str,
        current_display_name: &str,
    ) -> Result<Vec<BugIssue>, JiraError> {
        let mut all_issues = Vec::new();
        let mut next_page_token: Option<String> = None;
        let fields = "summary,priority,status,assignee,reporter,created,updated,duedate,comment,project";
        let today = Utc::now().date_naive();

        loop {
            let url = format!("{}/rest/api/3/search/jql", self.base_url);
            let mut query = vec![
                ("jql", jql.to_string()),
                ("maxResults", "50".to_string()),
                ("fields", fields.to_string()),
            ];
            if let Some(ref token) = next_page_token {
                query.push(("nextPageToken", token.clone()));
            }

            let resp = self.get_with_retry(&url, &query).await?;
            let page: SearchJqlResponse = resp.json().await?;

            for raw in page.issues {
                all_issues.push(map_raw_issue(
                    raw,
                    &self.base_url,
                    current_account_id,
                    current_display_name,
                    today,
                ));
            }

            if page.is_last || page.next_page_token.is_none() {
                break;
            }
            next_page_token = page.next_page_token;
        }

        Ok(all_issues)
    }
}

pub fn normalize_base_url(raw: &str) -> Result<String, JiraError> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(JiraError::InvalidUrl("URL cannot be empty".to_string()));
    }
    let with_scheme = if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        trimmed.to_string()
    } else {
        format!("https://{}", trimmed)
    };
    if !with_scheme.contains('.') && !with_scheme.contains("localhost") && !with_scheme.contains("127.0.0.1") {
        return Err(JiraError::InvalidUrl(with_scheme));
    }
    Ok(with_scheme)
}

pub fn build_bug_jql(selected_projects: &[String], custom_jql: &str) -> String {
    let trimmed = custom_jql.trim();
    if !trimmed.is_empty() {
        if trimmed.to_lowercase().contains("currentuser()") {
            return trimmed.to_string();
        }
        // Always scope custom JQL to the logged-in user's tickets
        let lower = trimmed.to_lowercase();
        if let Some(idx) = lower.find("order by") {
            let (cond, order) = trimmed.split_at(idx);
            return format!(
                "({}) AND (assignee = currentUser() OR reporter = currentUser() OR comment ~ currentUser()) {}",
                cond.trim(),
                order.trim()
            );
        }
        return format!(
            "({}) AND (assignee = currentUser() OR reporter = currentUser() OR comment ~ currentUser()) ORDER BY updated DESC",
            trimmed
        );
    }

    let mut clauses = vec![
        "issuetype = Bug".to_string(),
        "(assignee = currentUser() OR reporter = currentUser() OR comment ~ currentUser())"
            .to_string(),
    ];

    if !selected_projects.is_empty() {
        let joined = selected_projects
            .iter()
            .map(|p| format!("\"{}\"", p.replace('"', "")))
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!("project IN ({})", joined));
    }

    format!("{} ORDER BY updated DESC", clauses.join(" AND "))
}

fn map_raw_issue(
    raw: RawIssue,
    base_url: &str,
    current_account_id: &str,
    current_display_name: &str,
    today: NaiveDate,
) -> BugIssue {
    let f = raw.fields;
    let priority = f
        .priority
        .map(|p| p.name)
        .unwrap_or_else(|| "Medium".to_string());
    let (status, status_category) = match f.status {
        Some(s) => (
            s.name,
            s.status_category
                .map(|c| c.key)
                .unwrap_or_else(|| "new".to_string()),
        ),
        None => ("Unknown".to_string(), "new".to_string()),
    };

    let assignee_account_id = f.assignee.as_ref().and_then(|u| u.account_id.clone());
    let assignee_name = f.assignee.and_then(|u| u.display_name);
    let reporter_account_id = f.reporter.as_ref().and_then(|u| u.account_id.clone());
    let reporter_name = f.reporter.and_then(|u| u.display_name);

    let is_assigned_to_me = assignee_account_id
        .as_deref()
        .map(|id| !current_account_id.is_empty() && id == current_account_id)
        .unwrap_or(false);

    let is_reported_by_me = reporter_account_id
        .as_deref()
        .map(|id| !current_account_id.is_empty() && id == current_account_id)
        .unwrap_or(false);

    let is_critical = priority.eq_ignore_ascii_case("Critical")
        || priority.eq_ignore_ascii_case("Highest");

    let is_overdue = f
        .duedate
        .as_deref()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .map(|due| due < today && !status_category.eq_ignore_ascii_case("done"))
        .unwrap_or(false);

    let (comment_count, last_comment_author, last_comment_at, is_mentioned_to_me) = match f.comment
    {
        Some(c) => {
            let total = c.total.unwrap_or(0);
            let mut comments = c.comments.unwrap_or_default();
            let mentioned = comments.iter().any(|cm| {
                cm.body
                    .as_ref()
                    .map(|b| {
                        let s = b.to_string().to_lowercase();
                        (!current_account_id.is_empty()
                            && s.contains(&current_account_id.to_lowercase()))
                            || (!current_display_name.is_empty()
                                && s.contains(&current_display_name.to_lowercase()))
                    })
                    .unwrap_or(false)
            });
            let last = comments.pop();
            let author = last
                .as_ref()
                .and_then(|cm| cm.author.as_ref())
                .and_then(|a| a.display_name.clone());
            let created = last.and_then(|cm| cm.created);
            (total, author, created, mentioned)
        }
        None => (0, None, None, false),
    };

    let project_key = f
        .project
        .map(|p| p.key)
        .unwrap_or_else(|| raw.key.split('-').next().unwrap_or("").to_string());

    BugIssue {
        url: format!("{}/browse/{}", base_url, raw.key),
        key: raw.key,
        id: raw.id,
        summary: f.summary.unwrap_or_else(|| "(No summary)".to_string()),
        priority,
        status,
        status_category,
        assignee_name,
        assignee_account_id,
        reporter_name,
        reporter_account_id,
        created_at: f.created.unwrap_or_default(),
        updated_at: f.updated.unwrap_or_default(),
        due_date: f.duedate,
        comment_count,
        last_comment_author,
        last_comment_at,
        project_key,
        is_overdue,
        is_assigned_to_me,
        is_reported_by_me,
        is_mentioned_to_me,
        is_critical,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn test_build_bug_jql_default_and_custom() {
        let jql = build_bug_jql(&[], "");
        assert!(jql.contains("issuetype = Bug"));
        assert!(jql.contains("ORDER BY updated DESC"));

        let scoped = build_bug_jql(&["ENG".to_string(), "OPS".to_string()], "");
        assert!(scoped.contains("project IN (\"ENG\", \"OPS\")"));

        let custom = build_bug_jql(&["ENG".to_string()], "project = SEC AND priority = Highest");
        assert!(custom.contains("currentUser()"));
        assert!(custom.contains("project = SEC AND priority = Highest"));
    }

    #[test]
    fn test_normalize_base_url() {
        assert_eq!(
            normalize_base_url("acme.atlassian.net/").unwrap(),
            "https://acme.atlassian.net"
        );
        assert_eq!(
            normalize_base_url("https://acme.atlassian.net///").unwrap(),
            "https://acme.atlassian.net"
        );
        assert!(normalize_base_url("").is_err());
    }

    #[tokio::test]
    async fn test_jira_client_pagination_with_wiremock() {
        let server = MockServer::start().await;

        let page1 = serde_json::json!({
            "issues": [{
                "id": "1",
                "key": "ENG-101",
                "fields": {
                    "summary": "Login crash",
                    "priority": { "name": "Critical" },
                    "status": { "name": "Open", "statusCategory": { "key": "new" } },
                    "assignee": { "accountId": "me-123", "displayName": "Vel" },
                    "reporter": { "displayName": "QA" },
                    "created": "2026-12-20T00:00:00Z",
                    "updated": "2026-12-22T00:00:00Z",
                    "duedate": "2026-12-01",
                    "comment": { "total": 2, "comments": [{ "author": { "displayName": "QA" }, "created": "2026-12-22T00:00:00Z" }] },
                    "project": { "key": "ENG" }
                }
            }],
            "nextPageToken": "page-2",
            "isLast": false
        });

        let page2 = serde_json::json!({
            "issues": [{
                "id": "2",
                "key": "ENG-102",
                "fields": {
                    "summary": "Minor typo",
                    "priority": { "name": "Low" },
                    "status": { "name": "Done", "statusCategory": { "key": "done" } },
                    "project": { "key": "ENG" }
                }
            }],
            "isLast": true
        });

        Mock::given(method("GET"))
            .and(path("/rest/api/3/search/jql"))
            .and(wiremock::matchers::query_param("nextPageToken", "page-2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page2))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/rest/api/3/search/jql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page1))
            .mount(&server)
            .await;

        let client = JiraClient::new(&server.uri(), "dev@example.com", "secret-token").unwrap();
        let issues = client
            .fetch_bugs("issuetype = Bug", "me-123", "Vel")
            .await
            .unwrap();

        assert_eq!(issues.len(), 2);
        assert_eq!(issues[0].key, "ENG-101");
        assert!(issues[0].is_critical);
        assert!(issues[0].is_assigned_to_me);
        assert!(issues[0].is_overdue);
        assert_eq!(issues[0].comment_count, 2);

        assert_eq!(issues[1].key, "ENG-102");
        assert!(!issues[1].is_overdue);
    }
}

use crate::models::{BugIssue, ReleaseTicketItem, ReleaseTrackerReport};
use chrono::Utc;
use reqwest::{header, Client, StatusCode};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitHubError {
    #[error("HTTP request failed: {0}")]
    Http(String),
    #[error("GitHub authentication failed (HTTP {0}): check your token and repo access")]
    Unauthorized(u16),
    #[error("GitHub API error (HTTP {0}): {1}")]
    Api(u16, String),
}

impl From<reqwest::Error> for GitHubError {
    fn from(err: reqwest::Error) -> Self {
        let mut msg = err.to_string();
        let mut src = std::error::Error::source(&err);
        while let Some(s) = src {
            msg.push_str(&format!(" -> {}", s));
            src = s.source();
        }
        Self::Http(msg)
    }
}

#[derive(Debug, Deserialize)]
struct CompareResponse {
    ahead_by: usize,
    behind_by: usize,
    commits: Vec<GhCommit>,
}

#[derive(Debug, Deserialize, Clone)]
struct GhCommit {
    sha: String,
    html_url: String,
    commit: GhCommitDetail,
}

#[derive(Debug, Deserialize, Clone)]
struct GhCommitDetail {
    message: String,
    author: Option<GhCommitAuthor>,
}

#[derive(Debug, Deserialize, Clone)]
struct GhCommitAuthor {
    name: Option<String>,
    date: Option<String>,
}

pub struct GitHubClient {
    client: Client,
    token: String,
}

pub fn normalize_owner_repo(owner: &str, repo: &str) -> (String, String) {
    let clean_owner = owner
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_matches('/');
    let clean_repo = repo
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_end_matches(".git")
        .trim_matches('/');

    // If user pasted "owner/repo" into the owner field and left repo or duplicated it
    if let Some((o, r)) = clean_owner.split_once('/') {
        if clean_repo.is_empty() || clean_repo == r {
            return (o.to_string(), r.to_string());
        }
        return (o.to_string(), clean_repo.to_string());
    }

    (clean_owner.to_string(), clean_repo.to_string())
}

fn load_macos_root_certs(mut builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    let keychains = [
        "/Library/Keychains/System.keychain",
        "/System/Library/Keychains/SystemRootCertificates.keychain",
    ];
    for kc in keychains {
        if let Ok(output) = std::process::Command::new("/usr/bin/security")
            .args(["find-certificate", "-a", "-p", kc])
            .output()
        {
            if output.status.success() {
                let pem_text = String::from_utf8_lossy(&output.stdout);
                let marker = "-----BEGIN CERTIFICATE-----";
                for part in pem_text.split(marker).skip(1) {
                    if let Some(end_idx) = part.find("-----END CERTIFICATE-----") {
                        let block = format!(
                            "{}{}-----END CERTIFICATE-----\n",
                            marker,
                            &part[..end_idx]
                        );
                        if let Ok(cert) = reqwest::Certificate::from_pem(block.as_bytes()) {
                            builder = builder.add_root_certificate(cert);
                        }
                    }
                }
            }
        }
    }
    builder
}

impl GitHubClient {
    pub fn new(token: &str) -> Result<Self, GitHubError> {
        let builder = Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("JiraBugWatcher-macOS/0.1.0");
        let client = load_macos_root_certs(builder).build()?;
        Ok(Self {
            client,
            token: token.trim().to_string(),
        })
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T, GitHubError> {
        let resp = self
            .client
            .get(url)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token))
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .await?;

        let status = resp.status();
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            return Err(GitHubError::Unauthorized(status.as_u16()));
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(GitHubError::Api(status.as_u16(), body));
        }
        Ok(resp.json::<T>().await?)
    }

    pub async fn fetch_release_report(
        &self,
        owner: &str,
        repo: &str,
        base_branch: &str,
        head_branch: &str,
        jira_issues: &[BugIssue],
    ) -> Result<ReleaseTrackerReport, GitHubError> {
        let (owner_clean, repo_clean) = normalize_owner_repo(owner, repo);
        if owner_clean.is_empty() || repo_clean.is_empty() {
            return Err(GitHubError::Api(
                400,
                "Owner and Repository are required (e.g. Owner: 'my-org', Repo: 'sales-web')".to_string(),
            ));
        }

        let compare_url = format!(
            "https://api.github.com/repos/{}/{}/compare/{}...{}",
            owner_clean,
            repo_clean,
            base_branch.trim(),
            head_branch.trim()
        );
        let compare: CompareResponse = self.get_json(&compare_url).await?;

        let stage_commits_url = format!(
            "https://api.github.com/repos/{}/{}/commits?sha={}&per_page=100",
            owner_clean,
            repo_clean,
            base_branch.trim()
        );
        let stage_commits: Vec<GhCommit> = self.get_json(&stage_commits_url).await?;

        Ok(build_release_report(
            &owner_clean,
            &repo_clean,
            base_branch.trim(),
            head_branch.trim(),
            compare.ahead_by,
            compare.behind_by,
            &compare.commits,
            &stage_commits,
            jira_issues,
        ))
    }
}

/// Extracts Jira issue keys matching `[A-Z][A-Z0-9]+-\d+` from a commit message or PR title.
pub fn extract_jira_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut seen = HashSet::new();

    for token in text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
        let trimmed = token.trim_matches('-');
        if let Some((proj, num)) = trimmed.split_once('-') {
            if proj.len() >= 2
                && proj.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false)
                && proj.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && !num.is_empty()
                && num.chars().all(|c| c.is_ascii_digit())
            {
                if seen.insert(trimmed.to_string()) {
                    keys.push(trimmed.to_string());
                }
            }
        }
    }

    keys
}

fn build_release_report(
    owner: &str,
    repo: &str,
    base_branch: &str,
    head_branch: &str,
    ahead_by: usize,
    behind_by: usize,
    pending_commits: &[GhCommit],
    stage_commits: &[GhCommit],
    jira_issues: &[BugIssue],
) -> ReleaseTrackerReport {
    let jira_map: HashMap<&str, &BugIssue> =
        jira_issues.iter().map(|i| (i.key.as_str(), i)).collect();

    let mut ticket_map: HashMap<String, ReleaseTicketItem> = HashMap::new();

    // 1. Commits in head (develop-v2) that are NOT yet in base (stage-v2)
    for c in pending_commits {
        let first_line = c.commit.message.lines().next().unwrap_or("").to_string();
        let keys = extract_jira_keys(&c.commit.message);
        for key in keys {
            if ticket_map.contains_key(&key) {
                continue;
            }
            let jira = jira_map.get(key.as_str()).copied();
            let jira_status = jira.map(|j| j.status.clone());
            let drift_reason = jira_status.as_deref().and_then(|st| {
                let low = st.to_lowercase();
                if low.contains("stage")
                    || low.contains("uat")
                    || low.contains("qa")
                    || low == "done"
                    || low == "resolved"
                    || low == "closed"
                {
                    Some(format!(
                        "Jira is '{}', but commit is not yet in {}",
                        st, base_branch
                    ))
                } else {
                    None
                }
            });

            let promotion_state = if drift_reason.is_some() {
                "drift".to_string()
            } else {
                "pending".to_string()
            };

            ticket_map.insert(
                key.clone(),
                ReleaseTicketItem {
                    issue_key: key,
                    summary: jira.map(|j| j.summary.clone()),
                    jira_status,
                    assignee_name: jira.and_then(|j| j.assignee_name.clone()),
                    in_develop: true,
                    in_stage: false,
                    promotion_state,
                    drift_reason,
                    commit_sha: c.sha.chars().take(7).collect(),
                    commit_message: first_line.clone(),
                    commit_author: c
                        .commit
                        .author
                        .as_ref()
                        .and_then(|a| a.name.clone())
                        .unwrap_or_else(|| "Unknown".to_string()),
                    commit_date: c
                        .commit
                        .author
                        .as_ref()
                        .and_then(|a| a.date.clone())
                        .unwrap_or_default(),
                    commit_url: c.html_url.clone(),
                },
            );
        }
    }

    // 2. Recent commits already on base (stage-v2)
    for c in stage_commits {
        let first_line = c.commit.message.lines().next().unwrap_or("").to_string();
        let keys = extract_jira_keys(&c.commit.message);
        for key in keys {
            if ticket_map.contains_key(&key) {
                continue;
            }
            let jira = jira_map.get(key.as_str()).copied();
            ticket_map.insert(
                key.clone(),
                ReleaseTicketItem {
                    issue_key: key,
                    summary: jira.map(|j| j.summary.clone()),
                    jira_status: jira.map(|j| j.status.clone()),
                    assignee_name: jira.and_then(|j| j.assignee_name.clone()),
                    in_develop: true,
                    in_stage: true,
                    promotion_state: "promoted".to_string(),
                    drift_reason: None,
                    commit_sha: c.sha.chars().take(7).collect(),
                    commit_message: first_line.clone(),
                    commit_author: c
                        .commit
                        .author
                        .as_ref()
                        .and_then(|a| a.name.clone())
                        .unwrap_or_else(|| "Unknown".to_string()),
                    commit_date: c
                        .commit
                        .author
                        .as_ref()
                        .and_then(|a| a.date.clone())
                        .unwrap_or_default(),
                    commit_url: c.html_url.clone(),
                },
            );
        }
    }

    let mut items: Vec<ReleaseTicketItem> = ticket_map.into_values().collect();
    items.sort_by(|a, b| b.commit_date.cmp(&a.commit_date));

    let pending_count = items
        .iter()
        .filter(|i| i.promotion_state == "pending")
        .count();
    let promoted_count = items
        .iter()
        .filter(|i| i.promotion_state == "promoted")
        .count();
    let drift_count = items
        .iter()
        .filter(|i| i.promotion_state == "drift")
        .count();

    ReleaseTrackerReport {
        owner: owner.to_string(),
        repo: repo.to_string(),
        base_branch: base_branch.to_string(),
        head_branch: head_branch.to_string(),
        ahead_by,
        behind_by,
        pending_count,
        promoted_count,
        drift_count,
        items,
        synced_at: Utc::now().to_rfc3339(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_jira_keys() {
        let msg = "feat(CHOL-142): fix streaming timeout (#44) and CHOL-143";
        let keys = extract_jira_keys(msg);
        assert_eq!(keys, vec!["CHOL-142", "CHOL-143"]);

        assert!(extract_jira_keys("chore: bump deps").is_empty());
        assert!(extract_jira_keys("fix-123 lowercase").is_empty());
    }

    #[test]
    fn test_normalize_owner_repo() {
        assert_eq!(
            normalize_owner_repo("https://github.com/vivegam/", "sales-web"),
            ("vivegam".to_string(), "sales-web".to_string())
        );
        assert_eq!(
            normalize_owner_repo("vivegam/sales-web", "sales-web"),
            ("vivegam".to_string(), "sales-web".to_string())
        );
    }
}

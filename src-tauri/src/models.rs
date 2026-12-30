use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationCategory {
    NewBugAssigned,
    MentionedInTicket,
    CriticalBugCreated,
    BugPriorityChanged,
    BugStatusChanged,
    NewCommentReceived,
    BugResolved,
}

impl NotificationCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NewBugAssigned => "new_bug_assigned",
            Self::MentionedInTicket => "mentioned_in_ticket",
            Self::CriticalBugCreated => "critical_bug_created",
            Self::BugPriorityChanged => "bug_priority_changed",
            Self::BugStatusChanged => "bug_status_changed",
            Self::NewCommentReceived => "new_comment_received",
            Self::BugResolved => "bug_resolved",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "new_bug_assigned" => Self::NewBugAssigned,
            "mentioned_in_ticket" => Self::MentionedInTicket,
            "critical_bug_created" => Self::CriticalBugCreated,
            "bug_priority_changed" => Self::BugPriorityChanged,
            "bug_status_changed" => Self::BugStatusChanged,
            "new_comment_received" => Self::NewCommentReceived,
            "bug_resolved" => Self::BugResolved,
            _ => Self::BugStatusChanged,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPreferences {
    pub new_bug_assigned: bool,
    pub mentioned_in_ticket: bool,
    pub critical_bug_created: bool,
    pub bug_priority_changed: bool,
    pub bug_status_changed: bool,
    pub new_comment_received: bool,
    pub bug_resolved: bool,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self {
            new_bug_assigned: true,
            mentioned_in_ticket: true,
            critical_bug_created: true,
            bug_priority_changed: true,
            bug_status_changed: true,
            new_comment_received: true,
            bug_resolved: true,
        }
    }
}

impl NotificationPreferences {
    pub fn is_enabled(&self, category: &NotificationCategory) -> bool {
        match category {
            NotificationCategory::NewBugAssigned => self.new_bug_assigned,
            NotificationCategory::MentionedInTicket => self.mentioned_in_ticket,
            NotificationCategory::CriticalBugCreated => self.critical_bug_created,
            NotificationCategory::BugPriorityChanged => self.bug_priority_changed,
            NotificationCategory::BugStatusChanged => self.bug_status_changed,
            NotificationCategory::NewCommentReceived => self.new_comment_received,
            NotificationCategory::BugResolved => self.bug_resolved,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub selected_projects: Vec<String>,
    pub custom_jql: String,
    pub poll_interval_seconds: u64,
    pub reminder_enabled: bool,
    pub reminder_interval_minutes: u64,
    pub launch_at_startup: bool,
    pub is_paused: bool,
    pub theme: String,
    pub notifications: NotificationPreferences,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_projects: vec!["CHOL".to_string()],
            custom_jql: String::new(),
            poll_interval_seconds: 120,
            reminder_enabled: true,
            reminder_interval_minutes: 30,
            launch_at_startup: false,
            is_paused: false,
            theme: "system".to_string(),
            notifications: NotificationPreferences::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraConnectionStatus {
    pub base_url: String,
    pub email: String,
    pub account_id: String,
    pub display_name: String,
    pub has_token: bool,
    pub is_connected: bool,
}

impl Default for JiraConnectionStatus {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            email: String::new(),
            account_id: String::new(),
            display_name: String::new(),
            has_token: false,
            is_connected: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestResult {
    pub success: bool,
    pub display_name: Option<String>,
    pub account_id: Option<String>,
    pub email: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraProject {
    pub id: String,
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BugIssue {
    pub key: String,
    pub id: String,
    pub summary: String,
    pub priority: String,
    pub status: String,
    pub status_category: String,
    pub assignee_name: Option<String>,
    pub assignee_account_id: Option<String>,
    pub reporter_name: Option<String>,
    pub reporter_account_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub due_date: Option<String>,
    pub comment_count: i64,
    pub last_comment_author: Option<String>,
    pub last_comment_at: Option<String>,
    pub project_key: String,
    pub url: String,
    pub is_overdue: bool,
    pub is_assigned_to_me: bool,
    pub is_reported_by_me: bool,
    pub is_mentioned_to_me: bool,
    pub is_critical: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationEvent {
    pub id: i64,
    pub issue_key: String,
    pub category: NotificationCategory,
    pub title: String,
    pub body: String,
    pub state_hash: String,
    pub created_at: String,
    pub is_read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub total_open: i64,
    pub in_progress: i64,
    pub critical: i64,
    pub resolved: i64,
    pub overdue: i64,
    pub unread_notifications: i64,
    pub last_poll_at: Option<String>,
    pub last_error: Option<String>,
    pub is_paused: bool,
    pub is_connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollSummary {
    pub fetched_count: usize,
    pub new_notifications: usize,
    pub polled_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubConnectionStatus {
    pub owner: String,
    pub repo: String,
    pub base_branch: String,
    pub head_branch: String,
    pub has_token: bool,
    pub is_connected: bool,
}

impl Default for GitHubConnectionStatus {
    fn default() -> Self {
        Self {
            owner: String::new(),
            repo: String::new(),
            base_branch: "stage-v2".to_string(),
            head_branch: "develop-v2".to_string(),
            has_token: false,
            is_connected: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTicketItem {
    pub issue_key: String,
    pub summary: Option<String>,
    pub jira_status: Option<String>,
    pub assignee_name: Option<String>,
    pub in_develop: bool,
    pub in_stage: bool,
    pub promotion_state: String,
    pub drift_reason: Option<String>,
    pub commit_sha: String,
    pub commit_message: String,
    pub commit_author: String,
    pub commit_date: String,
    pub commit_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackerReport {
    pub owner: String,
    pub repo: String,
    pub base_branch: String,
    pub head_branch: String,
    pub ahead_by: usize,
    pub behind_by: usize,
    pub pending_count: usize,
    pub promoted_count: usize,
    pub drift_count: usize,
    pub items: Vec<ReleaseTicketItem>,
    pub synced_at: String,
}

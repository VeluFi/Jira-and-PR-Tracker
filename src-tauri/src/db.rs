use crate::models::{
    AppSettings, BugIssue, DashboardStats, GitHubConnectionStatus, JiraConnectionStatus,
    NotificationCategory, NotificationEvent,
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Database lock poisoned")]
    Lock,
}

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, DbError> {
        if let Some(parent) = path.as_ref().parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;",
        )?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS kv_store (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS issues (
                issue_key TEXT PRIMARY KEY,
                id TEXT NOT NULL,
                summary TEXT NOT NULL,
                priority TEXT NOT NULL,
                status TEXT NOT NULL,
                status_category TEXT NOT NULL,
                assignee_name TEXT,
                assignee_account_id TEXT,
                reporter_name TEXT,
                reporter_account_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                due_date TEXT,
                comment_count INTEGER NOT NULL DEFAULT 0,
                last_comment_author TEXT,
                last_comment_at TEXT,
                project_key TEXT NOT NULL,
                url TEXT NOT NULL,
                is_overdue INTEGER NOT NULL DEFAULT 0,
                is_assigned_to_me INTEGER NOT NULL DEFAULT 0,
                is_reported_by_me INTEGER NOT NULL DEFAULT 0,
                is_mentioned_to_me INTEGER NOT NULL DEFAULT 0,
                is_critical INTEGER NOT NULL DEFAULT 0,
                last_seen_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_issues_updated_at ON issues(updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_issues_status_cat ON issues(status_category);

            CREATE TABLE IF NOT EXISTS notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                issue_key TEXT NOT NULL,
                category TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                state_hash TEXT NOT NULL,
                created_at TEXT NOT NULL,
                is_read INTEGER NOT NULL DEFAULT 0,
                UNIQUE(issue_key, category, state_hash)
            );

            CREATE INDEX IF NOT EXISTS idx_notifications_read_created
                ON notifications(is_read, created_at DESC);
            ",
        )?;
        let _ = conn.execute("ALTER TABLE issues ADD COLUMN reporter_account_id TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE issues ADD COLUMN is_reported_by_me INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE issues ADD COLUMN is_mentioned_to_me INTEGER NOT NULL DEFAULT 0",
            [],
        );
        Ok(())
    }

    fn get_kv(&self, key: &str) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let val = conn
            .query_row("SELECT value FROM kv_store WHERE key = ?1", params![key], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(val)
    }

    fn set_kv(&self, key: &str, value: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT INTO kv_store (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn delete_kv(&self, key: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("DELETE FROM kv_store WHERE key = ?1", params![key])?;
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, DbError> {
        match self.get_kv("app_settings")? {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), DbError> {
        let json = serde_json::to_string(settings)?;
        self.set_kv("app_settings", &json)
    }

    pub fn get_connection_meta(&self) -> Result<JiraConnectionStatus, DbError> {
        match self.get_kv("jira_connection")? {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(JiraConnectionStatus::default()),
        }
    }

    pub fn save_connection_meta(&self, meta: &JiraConnectionStatus) -> Result<(), DbError> {
        let json = serde_json::to_string(meta)?;
        self.set_kv("jira_connection", &json)
    }

    pub fn get_github_meta(&self) -> Result<GitHubConnectionStatus, DbError> {
        match self.get_kv("github_connection")? {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(GitHubConnectionStatus::default()),
        }
    }

    pub fn save_github_meta(&self, meta: &GitHubConnectionStatus) -> Result<(), DbError> {
        let json = serde_json::to_string(meta)?;
        self.set_kv("github_connection", &json)
    }

    pub fn clear_github_meta(&self) -> Result<(), DbError> {
        self.delete_kv("github_connection")
    }

    pub fn clear_connection_and_issues(&self) -> Result<(), DbError> {
        self.delete_kv("jira_connection")?;
        self.delete_kv("last_poll_at")?;
        self.delete_kv("last_error")?;
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("DELETE FROM issues", [])?;
        conn.execute("DELETE FROM notifications", [])?;
        Ok(())
    }

    pub fn set_last_poll(&self, timestamp: &str, error: Option<&str>) -> Result<(), DbError> {
        self.set_kv("last_poll_at", timestamp)?;
        match error {
            Some(err) => self.set_kv("last_error", err)?,
            None => self.delete_kv("last_error")?,
        }
        Ok(())
    }

    pub fn set_last_error(&self, error: Option<&str>) -> Result<(), DbError> {
        match error {
            Some(err) => self.set_kv("last_error", err),
            None => self.delete_kv("last_error"),
        }
    }

    pub fn get_last_reminder_at(&self) -> Result<Option<String>, DbError> {
        self.get_kv("last_reminder_at")
    }

    pub fn set_last_reminder_at(&self, timestamp: &str) -> Result<(), DbError> {
        self.set_kv("last_reminder_at", timestamp)
    }

    pub fn get_all_issues(&self) -> Result<Vec<BugIssue>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT issue_key, id, summary, priority, status, status_category,
                    assignee_name, assignee_account_id, reporter_name, reporter_account_id,
                    created_at, updated_at, due_date, comment_count, last_comment_author,
                    last_comment_at, project_key, url, is_overdue,
                    is_assigned_to_me, is_reported_by_me, is_mentioned_to_me, is_critical
             FROM issues
             WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1)
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(BugIssue {
                key: row.get(0)?,
                id: row.get(1)?,
                summary: row.get(2)?,
                priority: row.get(3)?,
                status: row.get(4)?,
                status_category: row.get(5)?,
                assignee_name: row.get(6)?,
                assignee_account_id: row.get(7)?,
                reporter_name: row.get(8)?,
                reporter_account_id: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                due_date: row.get(12)?,
                comment_count: row.get(13)?,
                last_comment_author: row.get(14)?,
                last_comment_at: row.get(15)?,
                project_key: row.get(16)?,
                url: row.get(17)?,
                is_overdue: row.get::<_, i64>(18)? != 0,
                is_assigned_to_me: row.get::<_, i64>(19)? != 0,
                is_reported_by_me: row.get::<_, i64>(20)? != 0,
                is_mentioned_to_me: row.get::<_, i64>(21)? != 0,
                is_critical: row.get::<_, i64>(22)? != 0,
            })
        })?;
        let mut issues = Vec::new();
        for row in rows {
            issues.push(row?);
        }
        Ok(issues)
    }

    pub fn replace_issues(&self, issues: &[BugIssue]) -> Result<(), DbError> {
        let mut conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let tx = conn.transaction()?;
        let now = Utc::now().to_rfc3339();
        tx.execute("DELETE FROM issues", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO issues (
                    issue_key, id, summary, priority, status, status_category,
                    assignee_name, assignee_account_id, reporter_name, reporter_account_id,
                    created_at, updated_at, due_date, comment_count, last_comment_author,
                    last_comment_at, project_key, url, is_overdue,
                    is_assigned_to_me, is_reported_by_me, is_mentioned_to_me, is_critical, last_seen_at
                ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6,
                    ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18, ?19,
                    ?20, ?21, ?22, ?23, ?24
                )
                ON CONFLICT(issue_key) DO UPDATE SET
                    id = excluded.id,
                    summary = excluded.summary,
                    priority = excluded.priority,
                    status = excluded.status,
                    status_category = excluded.status_category,
                    assignee_name = excluded.assignee_name,
                    assignee_account_id = excluded.assignee_account_id,
                    reporter_name = excluded.reporter_name,
                    reporter_account_id = excluded.reporter_account_id,
                    updated_at = excluded.updated_at,
                    due_date = excluded.due_date,
                    comment_count = excluded.comment_count,
                    last_comment_author = excluded.last_comment_author,
                    last_comment_at = excluded.last_comment_at,
                    project_key = excluded.project_key,
                    url = excluded.url,
                    is_overdue = excluded.is_overdue,
                    is_assigned_to_me = excluded.is_assigned_to_me,
                    is_reported_by_me = excluded.is_reported_by_me,
                    is_mentioned_to_me = excluded.is_mentioned_to_me,
                    is_critical = excluded.is_critical,
                    last_seen_at = excluded.last_seen_at",
            )?;

            for issue in issues {
                stmt.execute(params![
                    issue.key,
                    issue.id,
                    issue.summary,
                    issue.priority,
                    issue.status,
                    issue.status_category,
                    issue.assignee_name,
                    issue.assignee_account_id,
                    issue.reporter_name,
                    issue.reporter_account_id,
                    issue.created_at,
                    issue.updated_at,
                    issue.due_date,
                    issue.comment_count,
                    issue.last_comment_author,
                    issue.last_comment_at,
                    issue.project_key,
                    issue.url,
                    if issue.is_overdue { 1 } else { 0 },
                    if issue.is_assigned_to_me { 1 } else { 0 },
                    if issue.is_reported_by_me { 1 } else { 0 },
                    if issue.is_mentioned_to_me { 1 } else { 0 },
                    if issue.is_critical { 1 } else { 0 },
                    now,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn insert_notification_if_new(
        &self,
        issue_key: &str,
        category: &NotificationCategory,
        title: &str,
        body: &str,
        state_hash: &str,
    ) -> Result<Option<NotificationEvent>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let now = Utc::now().to_rfc3339();
        let inserted = conn.execute(
            "INSERT OR IGNORE INTO notifications (
                issue_key, category, title, body, state_hash, created_at, is_read
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
            params![
                issue_key,
                category.as_str(),
                title,
                body,
                state_hash,
                now
            ],
        )?;

        if inserted == 0 {
            return Ok(None);
        }

        let id = conn.last_insert_rowid();
        Ok(Some(NotificationEvent {
            id,
            issue_key: issue_key.to_string(),
            category: category.clone(),
            title: title.to_string(),
            body: body.to_string(),
            state_hash: state_hash.to_string(),
            created_at: now,
            is_read: false,
        }))
    }

    pub fn get_notifications(&self, limit: i64) -> Result<Vec<NotificationEvent>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT id, issue_key, category, title, body, state_hash, created_at, is_read
             FROM notifications
             ORDER BY id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            let cat_str: String = row.get(2)?;
            Ok(NotificationEvent {
                id: row.get(0)?,
                issue_key: row.get(1)?,
                category: NotificationCategory::from_str(&cat_str),
                title: row.get(3)?,
                body: row.get(4)?,
                state_hash: row.get(5)?,
                created_at: row.get(6)?,
                is_read: row.get::<_, i64>(7)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn unread_notification_count(&self) -> Result<i64, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM notifications WHERE is_read = 0",
            [],
            |r| r.get(0),
        )?;
        Ok(count)
    }

    pub fn mark_notification_read(&self, id: i64) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("UPDATE notifications SET is_read = 1 WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn mark_all_notifications_read(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("UPDATE notifications SET is_read = 1 WHERE is_read = 0", [])?;
        Ok(())
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, DbError> {
        let settings = self.get_settings()?;
        let conn_meta = self.get_connection_meta()?;
        let last_poll_at = self.get_kv("last_poll_at")?;
        let last_error = self.get_kv("last_error")?;
        let unread_notifications = self.unread_notification_count()?;

        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let total_open: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1) AND LOWER(status_category) != 'done'",
            [],
            |r| r.get(0),
        )?;
        let in_progress: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1) AND LOWER(status_category) = 'indeterminate'",
            [],
            |r| r.get(0),
        )?;
        let critical: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1) AND is_critical = 1 AND LOWER(status_category) != 'done'",
            [],
            |r| r.get(0),
        )?;
        let resolved: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1) AND LOWER(status_category) = 'done'",
            [],
            |r| r.get(0),
        )?;
        let overdue: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues WHERE (is_assigned_to_me = 1 OR is_reported_by_me = 1 OR is_mentioned_to_me = 1) AND is_overdue = 1 AND LOWER(status_category) != 'done'",
            [],
            |r| r.get(0),
        )?;

        Ok(DashboardStats {
            total_open,
            in_progress,
            critical,
            resolved,
            overdue,
            unread_notifications,
            last_poll_at,
            last_error,
            is_paused: settings.is_paused,
            is_connected: conn_meta.is_connected,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_issue(key: &str, status_cat: &str, is_critical: bool) -> BugIssue {
        BugIssue {
            key: key.to_string(),
            id: "10001".to_string(),
            summary: format!("Sample bug {}", key),
            priority: if is_critical { "Critical" } else { "High" }.to_string(),
            status: "In Progress".to_string(),
            status_category: status_cat.to_string(),
            assignee_name: Some("Alice".to_string()),
            assignee_account_id: Some("acc-1".to_string()),
            reporter_name: Some("Bob".to_string()),
            reporter_account_id: Some("acc-2".to_string()),
            created_at: "2026-12-20T10:00:00Z".to_string(),
            updated_at: "2026-12-22T10:00:00Z".to_string(),
            due_date: None,
            comment_count: 1,
            last_comment_author: Some("Bob".to_string()),
            last_comment_at: Some("2026-12-22T09:00:00Z".to_string()),
            project_key: "ENG".to_string(),
            url: format!("https://example.atlassian.net/browse/{}", key),
            is_overdue: false,
            is_assigned_to_me: true,
            is_reported_by_me: false,
            is_mentioned_to_me: false,
            is_critical,
        }
    }

    #[test]
    fn test_issue_upsert_and_stats() {
        let db = Database::open_in_memory().unwrap();
        let issues = vec![
            sample_issue("ENG-1", "indeterminate", true),
            sample_issue("ENG-2", "done", false),
            sample_issue("ENG-3", "new", false),
        ];
        db.replace_issues(&issues).unwrap();

        let all = db.get_all_issues().unwrap();
        assert_eq!(all.len(), 3);

        let stats = db.get_dashboard_stats().unwrap();
        assert_eq!(stats.total_open, 2);
        assert_eq!(stats.in_progress, 1);
        assert_eq!(stats.critical, 1);
        assert_eq!(stats.resolved, 1);
    }

    #[test]
    fn test_notification_deduplication_and_read() {
        let db = Database::open_in_memory().unwrap();
        let first = db
            .insert_notification_if_new(
                "ENG-1",
                &NotificationCategory::CriticalBugCreated,
                "Critical Bug",
                "Crash on launch",
                "hash-1",
            )
            .unwrap();
        assert!(first.is_some());

        // Duplicate with same key + category + state_hash must be ignored
        let dup = db
            .insert_notification_if_new(
                "ENG-1",
                &NotificationCategory::CriticalBugCreated,
                "Critical Bug",
                "Crash on launch",
                "hash-1",
            )
            .unwrap();
        assert!(dup.is_none());
        assert_eq!(db.unread_notification_count().unwrap(), 1);

        db.mark_all_notifications_read().unwrap();
        assert_eq!(db.unread_notification_count().unwrap(), 0);
    }
}

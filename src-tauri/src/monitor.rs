use crate::models::{BugIssue, NotificationCategory};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct DetectedChange {
    pub issue_key: String,
    pub issue_url: String,
    pub category: NotificationCategory,
    pub title: String,
    pub body: String,
    pub state_hash: String,
}

fn compute_hash(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
        hasher.update(b"|");
    }
    let result = hasher.finalize();
    result.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn diff_issues(
    previous: &[BugIssue],
    current: &[BugIssue],
    current_account_id: &str,
    current_display_name: &str,
    open_assigned_count: usize,
) -> Vec<DetectedChange> {
    let is_initial_baseline = previous.is_empty();
    let prev_map: HashMap<&str, &BugIssue> =
        previous.iter().map(|i| (i.key.as_str(), i)).collect();

    let mut changes = Vec::new();

    for issue in current {
        let assigned_to_me = issue.is_assigned_to_me
            || (!current_display_name.is_empty()
                && issue
                    .assignee_name
                    .as_deref()
                    .map(|n| n.eq_ignore_ascii_case(current_display_name))
                    .unwrap_or(false));

        let mentioned_me = issue.is_mentioned_to_me;

        if !assigned_to_me && !mentioned_me {
            continue;
        }

        match prev_map.get(issue.key.as_str()) {
            None => {
                // Skip flooding notifications on the very first baseline sync
                if is_initial_baseline {
                    continue;
                }

                if assigned_to_me
                    && issue.is_critical
                    && !issue.status_category.eq_ignore_ascii_case("done")
                {
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::CriticalBugCreated,
                        title: format!("Critical Bug: {}", issue.key),
                        body: format!("[{}] {}", issue.priority, issue.summary),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "critical_created",
                            &issue.priority,
                            &issue.created_at,
                        ]),
                    });
                }

                if assigned_to_me {
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::NewBugAssigned,
                        title: format!("Bug Assigned: {} [{}]", issue.key, issue.priority),
                        body: format!(
                            "{} (Assigned open bugs: {})",
                            issue.summary, open_assigned_count
                        ),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "assigned",
                            current_account_id,
                            &issue.updated_at,
                        ]),
                    });
                }

                if mentioned_me {
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::MentionedInTicket,
                        title: format!("Mentioned You: {} [{}]", issue.key, issue.priority),
                        body: issue.summary.clone(),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "mentioned_new",
                            &issue.comment_count.to_string(),
                        ]),
                    });
                }
            }
            Some(prev) => {
                let was_mine = prev.is_assigned_to_me
                    || (!current_display_name.is_empty()
                        && prev
                            .assignee_name
                            .as_deref()
                            .map(|n| n.eq_ignore_ascii_case(current_display_name))
                            .unwrap_or(false));

                // Mentioned in a new comment (even if ticket is not assigned to user)
                if mentioned_me && issue.comment_count > prev.comment_count {
                    let author = issue
                        .last_comment_author
                        .as_deref()
                        .unwrap_or("Someone");
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::MentionedInTicket,
                        title: format!("Mentioned You: {} [{}]", issue.key, issue.priority),
                        body: format!("{} mentioned you on: {}", author, issue.summary),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "mentioned",
                            &issue.comment_count.to_string(),
                        ]),
                    });
                }

                if !assigned_to_me {
                    continue;
                }

                // 1. Reassigned to current user
                if !was_mine && assigned_to_me {
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::NewBugAssigned,
                        title: format!("Bug Assigned to You: {} [{}]", issue.key, issue.priority),
                        body: format!(
                            "{} (Assigned open bugs: {})",
                            issue.summary, open_assigned_count
                        ),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "reassigned",
                            current_account_id,
                            &issue.updated_at,
                        ]),
                    });
                }

                // 2. Priority changed / moved
                if prev.priority != issue.priority {
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::BugPriorityChanged,
                        title: format!(
                            "Priority Moved: {} ({} -> {})",
                            issue.key, prev.priority, issue.priority
                        ),
                        body: format!(
                            "{} (Assigned open bugs: {})",
                            issue.summary, open_assigned_count
                        ),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "priority",
                            &prev.priority,
                            &issue.priority,
                            &issue.updated_at,
                        ]),
                    });
                }

                // 3. Status changed / Resolved
                if prev.status != issue.status {
                    let was_done = prev.status_category.eq_ignore_ascii_case("done");
                    let is_done = issue.status_category.eq_ignore_ascii_case("done");

                    if !was_done && is_done {
                        changes.push(DetectedChange {
                            issue_key: issue.key.clone(),
                            issue_url: issue.url.clone(),
                            category: NotificationCategory::BugResolved,
                            title: format!("Bug Resolved: {}", issue.key),
                            body: format!("{} ({})", issue.summary, issue.status),
                            state_hash: compute_hash(&[
                                &issue.key,
                                "resolved",
                                &issue.status,
                                &issue.updated_at,
                            ]),
                        });
                    } else {
                        changes.push(DetectedChange {
                            issue_key: issue.key.clone(),
                            issue_url: issue.url.clone(),
                            category: NotificationCategory::BugStatusChanged,
                            title: format!("Status Changed: {}", issue.key),
                            body: format!("{} -> {} | {}", prev.status, issue.status, issue.summary),
                            state_hash: compute_hash(&[
                                &issue.key,
                                "status",
                                &prev.status,
                                &issue.status,
                                &issue.updated_at,
                            ]),
                        });
                    }
                }

                // 4. New comment received
                if issue.comment_count > prev.comment_count && !mentioned_me {
                    let author = issue
                        .last_comment_author
                        .as_deref()
                        .unwrap_or("Someone");
                    changes.push(DetectedChange {
                        issue_key: issue.key.clone(),
                        issue_url: issue.url.clone(),
                        category: NotificationCategory::NewCommentReceived,
                        title: format!("New Comment on {}", issue.key),
                        body: format!("{} commented on: {}", author, issue.summary),
                        state_hash: compute_hash(&[
                            &issue.key,
                            "comment",
                            &issue.comment_count.to_string(),
                        ]),
                    });
                }
            }
        }
    }

    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_issue(key: &str) -> BugIssue {
        BugIssue {
            key: key.to_string(),
            id: "1".to_string(),
            summary: "Checkout fails on Safari".to_string(),
            priority: "Medium".to_string(),
            status: "To Do".to_string(),
            status_category: "new".to_string(),
            assignee_name: Some("Other".to_string()),
            assignee_account_id: Some("other-1".to_string()),
            reporter_name: Some("QA".to_string()),
            reporter_account_id: Some("qa-1".to_string()),
            created_at: "2026-12-20T10:00:00Z".to_string(),
            updated_at: "2026-12-20T10:00:00Z".to_string(),
            due_date: None,
            comment_count: 0,
            last_comment_author: None,
            last_comment_at: None,
            project_key: "WEB".to_string(),
            url: format!("https://example.atlassian.net/browse/{}", key),
            is_overdue: false,
            is_assigned_to_me: false,
            is_reported_by_me: false,
            is_mentioned_to_me: false,
            is_critical: false,
        }
    }

    #[test]
    fn test_initial_baseline_does_not_spam() {
        let current = vec![make_issue("WEB-1")];
        let changes = diff_issues(&[], &current, "me-1", "Vel", 1);
        assert!(changes.is_empty());
    }

    #[test]
    fn test_unassigned_or_other_user_bugs_do_not_notify() {
        let prev = vec![make_issue("WEB-1")];
        let mut other_bug = make_issue("WEB-2");
        other_bug.priority = "Critical".to_string();
        other_bug.is_critical = true;
        other_bug.is_assigned_to_me = false;
        other_bug.assignee_name = Some("Someone Else".to_string());

        let changes = diff_issues(&prev, &[make_issue("WEB-1"), other_bug], "me-1", "Vel", 0);
        assert!(changes.is_empty());
    }

    #[test]
    fn test_new_critical_and_assigned_bug() {
        let prev = vec![make_issue("WEB-1")];
        let mut new_bug = make_issue("WEB-2");
        new_bug.priority = "Critical".to_string();
        new_bug.is_critical = true;
        new_bug.is_assigned_to_me = true;
        new_bug.assignee_account_id = Some("me-1".to_string());

        let changes = diff_issues(&prev, &[make_issue("WEB-1"), new_bug], "me-1", "Vel", 3);
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].category, NotificationCategory::CriticalBugCreated);
        assert_eq!(changes[1].category, NotificationCategory::NewBugAssigned);
        assert!(changes[1].title.contains("[Critical]"));
        assert!(changes[1].body.contains("Assigned open bugs: 3"));
    }

    #[test]
    fn test_mentioned_in_ticket_notifies_even_if_unassigned() {
        let prev = make_issue("WEB-1");
        let mut updated = prev.clone();
        updated.comment_count = 1;
        updated.last_comment_author = Some("QA".to_string());
        updated.is_mentioned_to_me = true;

        let changes = diff_issues(&[prev], &[updated], "me-1", "Vel", 0);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].category, NotificationCategory::MentionedInTicket);
    }

    #[test]
    fn test_existing_issue_priority_status_comment_and_resolved() {
        let prev_issue = make_issue("WEB-1");
        let mut updated = prev_issue.clone();
        updated.priority = "Highest".to_string();
        updated.status = "Done".to_string();
        updated.status_category = "done".to_string();
        updated.comment_count = 1;
        updated.last_comment_author = Some("Alice".to_string());
        updated.is_assigned_to_me = false;
        updated.assignee_name = Some("Vel".to_string());
        updated.updated_at = "2026-12-22T12:00:00Z".to_string();

        let changes = diff_issues(&[prev_issue], &[updated], "me-1", "Vel", 2);
        let cats: Vec<NotificationCategory> = changes.iter().map(|c| c.category.clone()).collect();
        assert!(cats.contains(&NotificationCategory::BugPriorityChanged));
        assert!(cats.contains(&NotificationCategory::BugResolved));
        assert!(cats.contains(&NotificationCategory::NewCommentReceived));
    }
}

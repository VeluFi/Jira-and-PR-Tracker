pub mod db;
pub mod github;
pub mod jira;
pub mod keychain;
pub mod models;
pub mod monitor;
pub mod notifications;

use chrono::Utc;
use db::Database;
use github::GitHubClient;
use jira::{build_bug_jql, normalize_base_url, JiraClient};
use models::{
    AppSettings, BugIssue, ConnectionTestResult, DashboardStats, GitHubConnectionStatus,
    JiraConnectionStatus, JiraProject, NotificationEvent, PollSummary, ReleaseTrackerReport,
};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{Mutex, Notify};

pub struct AppState {
    pub db: Database,
    pub poll_notify: Arc<Notify>,
    pub poll_lock: Arc<Mutex<()>>,
}

const TRAY_ID: &str = "main-tray";

fn build_tray_menu(app: &AppHandle, db: &Database) -> tauri::Result<Menu<tauri::Wry>> {
    let settings = db.get_settings().unwrap_or_default();
    let issues = db.get_all_issues().unwrap_or_default();

    let open_item = MenuItem::with_id(app, "open", "Open Dashboard", true, None::<&str>)?;
    let poll_item = MenuItem::with_id(app, "poll_now", "Sync Now", true, None::<&str>)?;
    let pause_label = if settings.is_paused {
        "Resume Monitoring"
    } else {
        "Pause Monitoring"
    };
    let pause_item = MenuItem::with_id(app, "toggle_pause", pause_label, true, None::<&str>)?;

    let recent_submenu = Submenu::new(app, "Recent Bugs", true)?;
    let my_issues: Vec<_> = issues
        .iter()
        .filter(|i| i.is_assigned_to_me || i.is_reported_by_me)
        .collect();
    if my_issues.is_empty() {
        let empty = MenuItem::with_id(app, "no_bugs", "No bugs synced yet", false, None::<&str>)?;
        recent_submenu.append(&empty)?;
    } else {
        for issue in my_issues.iter().take(6) {
            let short_summary: String = issue.summary.chars().take(42).collect();
            let label = format!("[{}] {}", issue.key, short_summary);
            let id = format!("issue::{}", issue.url);
            let item = MenuItem::with_id(app, id, label, true, None::<&str>)?;
            recent_submenu.append(&item)?;
        }
    }

    let quit_item = MenuItem::with_id(app, "quit", "Quit Jira Bug Watcher", true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &open_item,
            &PredefinedMenuItem::separator(app)?,
            &poll_item,
            &pause_item,
            &PredefinedMenuItem::separator(app)?,
            &recent_submenu,
            &PredefinedMenuItem::separator(app)?,
            &quit_item,
        ],
    )
}

pub fn refresh_tray(app: &AppHandle, db: &Database) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let settings = db.get_settings().unwrap_or_default();
        let title = if settings.is_paused {
            " ⏸".to_string()
        } else {
            String::new()
        };
        let _ = tray.set_title(Some(&title));
        if let Ok(menu) = build_tray_menu(app, db) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

async fn run_poll_cycle(app: &AppHandle, state: &AppState) -> Result<PollSummary, String> {
    let _guard = state.poll_lock.lock().await;

    let conn_meta = state.db.get_connection_meta().map_err(|e| e.to_string())?;
    let token = keychain::get_api_token();

    // If not yet connected in SQLite, check dev env fallback
    let (base_url, email, account_id, display_name, api_token) = if conn_meta.is_connected {
        let tok = token.ok_or_else(|| "Missing API token in Keychain".to_string())?;
        (
            conn_meta.base_url.clone(),
            conn_meta.email.clone(),
            conn_meta.account_id.clone(),
            conn_meta.display_name.clone(),
            tok,
        )
    } else {
        let (env_url, env_email, env_tok) = keychain::get_dev_env_defaults();
        match (env_url, env_email, env_tok) {
            (Some(u), Some(e), Some(t)) => (u, e, String::new(), String::new(), t),
            _ => return Err("Jira is not connected".to_string()),
        }
    };

    let client = JiraClient::new(&base_url, &email, &api_token).map_err(|e| e.to_string())?;
    let (account_id, display_name) = if account_id.is_empty() {
        let me = client.test_connection().await;
        (
            me.account_id.unwrap_or_default(),
            me.display_name.unwrap_or_default(),
        )
    } else {
        (account_id, display_name)
    };

    let settings = state.db.get_settings().map_err(|e| e.to_string())?;
    let jql = build_bug_jql(&settings.selected_projects, &settings.custom_jql);

    let previous = state.db.get_all_issues().map_err(|e| e.to_string())?;
    match client.fetch_bugs(&jql, &account_id, &display_name).await {
        Ok(current) => {
            let open_assigned: Vec<&BugIssue> = current
                .iter()
                .filter(|i| {
                    let mine = i.is_assigned_to_me
                        || (!display_name.is_empty()
                            && i.assignee_name
                                .as_deref()
                                .map(|n| n.eq_ignore_ascii_case(&display_name))
                                .unwrap_or(false));
                    mine && !i.status_category.eq_ignore_ascii_case("done")
                })
                .collect();

            let changes = monitor::diff_issues(
                &previous,
                &current,
                &account_id,
                &display_name,
                open_assigned.len(),
            );
            state.db.replace_issues(&current).map_err(|e| e.to_string())?;

            let mut new_notifications = 0usize;
            for change in changes {
                let issue_url = change.issue_url.clone();
                if let Ok(Some(event)) = state.db.insert_notification_if_new(
                    &change.issue_key,
                    &change.category,
                    &change.title,
                    &change.body,
                    &change.state_hash,
                ) {
                    new_notifications += 1;
                    if settings.notifications.is_enabled(&event.category) {
                        notifications::show_alert_popup(
                            app,
                            &event.title,
                            &event.body,
                            Some(issue_url),
                        );
                    }
                    let _ = app.emit("notification-added", &event);
                }
            }

            // Reminder flow for open assigned bugs
            if settings.reminder_enabled && !open_assigned.is_empty() {
                let now_dt = Utc::now();
                let interval_mins = settings.reminder_interval_minutes.max(5) as i64;
                let should_remind = match state.db.get_last_reminder_at().ok().flatten() {
                    Some(ts) => chrono::DateTime::parse_from_rfc3339(&ts)
                        .map(|last| (now_dt - last.with_timezone(&Utc)).num_minutes() >= interval_mins)
                        .unwrap_or(true),
                    None => true,
                };

                if should_remind {
                    let critical_count = open_assigned.iter().filter(|i| i.is_critical).count();
                    let top = open_assigned[0];
                    let title = format!(
                        "Bug Reminder: {} open assigned bug{}",
                        open_assigned.len(),
                        if open_assigned.len() == 1 { "" } else { "s" }
                    );
                    let body = if critical_count > 0 {
                        format!(
                            "{} critical — Top: {} [{}] {}",
                            critical_count, top.key, top.priority, top.summary
                        )
                    } else {
                        format!("Top: {} [{}] {}", top.key, top.priority, top.summary)
                    };
                    notifications::show_alert_popup(app, &title, &body, Some(top.url.clone()));
                    let _ = state.db.set_last_reminder_at(&now_dt.to_rfc3339());
                }
            }

            let now = Utc::now().to_rfc3339();
            let _ = state.db.set_last_poll(&now, None);
            refresh_tray(app, &state.db);
            let _ = app.emit("bugs-updated", ());

            Ok(PollSummary {
                fetched_count: current.len(),
                new_notifications,
                polled_at: now,
            })
        }
        Err(e) => {
            let msg = e.to_string();
            let _ = state.db.set_last_error(Some(&msg));
            let _ = app.emit("bugs-updated", ());
            Err(msg)
        }
    }
}

#[tauri::command]
async fn get_connection_status(state: State<'_, AppState>) -> Result<JiraConnectionStatus, String> {
    let mut meta = state.db.get_connection_meta().map_err(|e| e.to_string())?;
    meta.has_token = keychain::get_api_token().is_some();
    Ok(meta)
}

#[tauri::command]
async fn test_jira_connection(
    base_url: String,
    email: String,
    api_token: String,
) -> Result<ConnectionTestResult, String> {
    let effective_token = if api_token.trim().is_empty() {
        keychain::get_api_token().unwrap_or_default()
    } else {
        api_token
    };

    if effective_token.is_empty() {
        return Ok(ConnectionTestResult {
            success: false,
            display_name: None,
            account_id: None,
            email: None,
            error: Some("API token is required".to_string()),
        });
    }

    let client = match JiraClient::new(&base_url, &email, &effective_token) {
        Ok(c) => c,
        Err(e) => {
            return Ok(ConnectionTestResult {
                success: false,
                display_name: None,
                account_id: None,
                email: None,
                error: Some(e.to_string()),
            })
        }
    };

    Ok(client.test_connection().await)
}

#[tauri::command]
async fn save_jira_connection(
    app: AppHandle,
    state: State<'_, AppState>,
    base_url: String,
    email: String,
    api_token: String,
) -> Result<JiraConnectionStatus, String> {
    let effective_token = if api_token.trim().is_empty() {
        keychain::get_api_token().ok_or_else(|| "API token is required".to_string())?
    } else {
        api_token
    };

    let normalized = normalize_base_url(&base_url).map_err(|e| e.to_string())?;
    let client = JiraClient::new(&normalized, &email, &effective_token).map_err(|e| e.to_string())?;
    let test = client.test_connection().await;
    if !test.success {
        return Err(test
            .error
            .unwrap_or_else(|| "Connection verification failed".to_string()));
    }

    keychain::save_api_token(&effective_token).map_err(|e| e.to_string())?;

    let meta = JiraConnectionStatus {
        base_url: normalized,
        email: email.trim().to_string(),
        account_id: test.account_id.unwrap_or_default(),
        display_name: test.display_name.unwrap_or_else(|| email.clone()),
        has_token: true,
        is_connected: true,
    };

    state
        .db
        .save_connection_meta(&meta)
        .map_err(|e| e.to_string())?;
    let _ = app.emit("connection-updated", &meta);

    // Trigger an immediate sync
    state.poll_notify.notify_one();
    Ok(meta)
}

#[tauri::command]
async fn disconnect_jira(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let _ = keychain::delete_api_token();
    state
        .db
        .clear_connection_and_issues()
        .map_err(|e| e.to_string())?;
    refresh_tray(&app, &state.db);
    let _ = app.emit("connection-updated", &JiraConnectionStatus::default());
    let _ = app.emit("bugs-updated", ());
    Ok(())
}

#[tauri::command]
async fn list_jira_projects(state: State<'_, AppState>) -> Result<Vec<JiraProject>, String> {
    let meta = state.db.get_connection_meta().map_err(|e| e.to_string())?;
    if !meta.is_connected {
        return Err("Not connected to Jira".to_string());
    }
    let token = keychain::get_api_token().ok_or_else(|| "Missing API token".to_string())?;
    let client = JiraClient::new(&meta.base_url, &meta.email, &token).map_err(|e| e.to_string())?;
    client.list_projects().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_issues(state: State<'_, AppState>) -> Result<Vec<BugIssue>, String> {
    state.db.get_all_issues().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_dashboard_stats(state: State<'_, AppState>) -> Result<DashboardStats, String> {
    state.db.get_dashboard_stats().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_notifications(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<NotificationEvent>, String> {
    state
        .db
        .get_notifications(limit.unwrap_or(100))
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn mark_notification_read(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> Result<(), String> {
    state
        .db
        .mark_notification_read(id)
        .map_err(|e| e.to_string())?;
    refresh_tray(&app, &state.db);
    let _ = app.emit("bugs-updated", ());
    Ok(())
}

#[tauri::command]
async fn mark_all_notifications_read(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .db
        .mark_all_notifications_read()
        .map_err(|e| e.to_string())?;
    refresh_tray(&app, &state.db);
    let _ = app.emit("bugs-updated", ());
    Ok(())
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let clamped = AppSettings {
        poll_interval_seconds: settings.poll_interval_seconds.max(30),
        ..settings
    };
    state
        .db
        .save_settings(&clamped)
        .map_err(|e| e.to_string())?;

    // Sync macOS autostart preference
    let autostart = app.autolaunch();
    if clamped.launch_at_startup {
        let _ = autostart.enable();
    } else {
        let _ = autostart.disable();
    }

    refresh_tray(&app, &state.db);
    state.poll_notify.notify_one();
    let _ = app.emit("settings-updated", &clamped);
    Ok(clamped)
}

#[tauri::command]
async fn toggle_pause(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let mut settings = state.db.get_settings().map_err(|e| e.to_string())?;
    settings.is_paused = !settings.is_paused;
    state
        .db
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;
    refresh_tray(&app, &state.db);
    if !settings.is_paused {
        state.poll_notify.notify_one();
    }
    let _ = app.emit("settings-updated", &settings);
    let _ = app.emit("bugs-updated", ());
    Ok(settings)
}

#[tauri::command]
async fn poll_now(app: AppHandle, state: State<'_, AppState>) -> Result<PollSummary, String> {
    run_poll_cycle(&app, &state).await
}

#[tauri::command]
async fn open_issue_url(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Invalid URL scheme".to_string());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_github_status(state: State<'_, AppState>) -> Result<GitHubConnectionStatus, String> {
    let mut meta = state.db.get_github_meta().map_err(|e| e.to_string())?;
    meta.has_token = keychain::get_github_token().is_some();
    Ok(meta)
}

#[tauri::command]
async fn save_github_config(
    state: State<'_, AppState>,
    owner: String,
    repo: String,
    base_branch: String,
    head_branch: String,
    token: String,
) -> Result<GitHubConnectionStatus, String> {
    let effective_token = if token.trim().is_empty() {
        keychain::get_github_token().ok_or_else(|| "GitHub token is required".to_string())?
    } else {
        token.trim().to_string()
    };

    let client = GitHubClient::new(&effective_token).map_err(|e| e.to_string())?;
    let issues = state.db.get_all_issues().unwrap_or_default();
    client
        .fetch_release_report(&owner, &repo, &base_branch, &head_branch, &issues)
        .await
        .map_err(|e| e.to_string())?;

    keychain::save_github_token(&effective_token).map_err(|e| e.to_string())?;

    let meta = GitHubConnectionStatus {
        owner: owner.trim().to_string(),
        repo: repo.trim().to_string(),
        base_branch: base_branch.trim().to_string(),
        head_branch: head_branch.trim().to_string(),
        has_token: true,
        is_connected: true,
    };
    state
        .db
        .save_github_meta(&meta)
        .map_err(|e| e.to_string())?;
    Ok(meta)
}

#[tauri::command]
async fn disconnect_github(state: State<'_, AppState>) -> Result<(), String> {
    let _ = keychain::delete_github_token();
    state
        .db
        .clear_github_meta()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn fetch_release_tracker(state: State<'_, AppState>) -> Result<ReleaseTrackerReport, String> {
    let meta = state.db.get_github_meta().map_err(|e| e.to_string())?;
    if !meta.is_connected {
        return Err("GitHub repository is not connected".to_string());
    }
    let token =
        keychain::get_github_token().ok_or_else(|| "Missing GitHub token in Keychain".to_string())?;
    let client = GitHubClient::new(&token).map_err(|e| e.to_string())?;
    let issues = state.db.get_all_issues().unwrap_or_default();
    client
        .fetch_release_report(
            &meta.owner,
            &meta.repo,
            &meta.base_branch,
            &meta.head_branch,
            &issues,
        )
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let db_path = data_dir.join("jira_bug_watcher.db");
            let db = Database::open(&db_path).expect("failed to open SQLite database");

            let poll_notify = Arc::new(Notify::new());
            let app_state = AppState {
                db: db.clone(),
                poll_notify: poll_notify.clone(),
                poll_lock: Arc::new(Mutex::new(())),
            };
            app.manage(app_state);

            // Build macOS menu bar tray icon
            let menu = build_tray_menu(app.handle(), &db)?;
            let tray_icon_bytes = include_bytes!("../icons/tray-icon.png");
            let tray_image = tauri::image::Image::from_bytes(tray_icon_bytes)?;

            TrayIconBuilder::with_id(TRAY_ID)
                .icon(tray_image)
                .icon_as_template(true)
                .menu(&menu)
                .tooltip("Jira Bug Watcher")
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if id == "open" {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    } else if id == "poll_now" {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = handle.state::<AppState>();
                            let _ = run_poll_cycle(&handle, &state).await;
                        });
                    } else if id == "toggle_pause" {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = handle.state::<AppState>();
                            if let Ok(mut settings) = state.db.get_settings() {
                                settings.is_paused = !settings.is_paused;
                                let _ = state.db.save_settings(&settings);
                                refresh_tray(&handle, &state.db);
                                let _ = handle.emit("settings-updated", &settings);
                                let _ = handle.emit("bugs-updated", ());
                                if !settings.is_paused {
                                    state.poll_notify.notify_one();
                                }
                            }
                        });
                    } else if id == "mark_read" {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = handle.state::<AppState>();
                            let _ = state.db.mark_all_notifications_read();
                            refresh_tray(&handle, &state.db);
                            let _ = handle.emit("bugs-updated", ());
                        });
                    } else if id == "quit" {
                        app.exit(0);
                    } else if let Some(url) = id.strip_prefix("issue::") {
                        let _ = app.opener().open_url(url, None::<&str>);
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                })
                .build(app)?;

            refresh_tray(app.handle(), &db);

            // Start background monitoring loop
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let state = handle.state::<AppState>();
                    let settings = state.db.get_settings().unwrap_or_default();
                    let interval = settings.poll_interval_seconds.max(30);

                    if !settings.is_paused {
                        let _ = run_poll_cycle(&handle, &state).await;
                    }

                    tokio::select! {
                        _ = tokio::time::sleep(std::time::Duration::from_secs(interval)) => {}
                        _ = state.poll_notify.notified() => {}
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep menu bar app running when main window is closed
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_connection_status,
            test_jira_connection,
            save_jira_connection,
            disconnect_jira,
            list_jira_projects,
            get_issues,
            get_dashboard_stats,
            get_notifications,
            mark_notification_read,
            mark_all_notifications_read,
            get_settings,
            save_settings,
            toggle_pause,
            poll_now,
            open_issue_url,
            get_github_status,
            save_github_config,
            disconnect_github,
            fetch_release_tracker,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Jira Bug Watcher");
}

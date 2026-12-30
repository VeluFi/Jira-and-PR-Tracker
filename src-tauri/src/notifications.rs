use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertPopupPayload {
    pub title: String,
    pub body: String,
    pub issue_url: Option<String>,
}

fn escape_applescript(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
        .replace('\r', " ")
}

/// Displays a native macOS modal alert popup (using `osascript display alert`)
/// and emits an `alert-popup` event for the main window if open.
pub fn show_alert_popup(app: &AppHandle, title: &str, body: &str, issue_url: Option<String>) {
    let payload = AlertPopupPayload {
        title: title.to_string(),
        body: body.to_string(),
        issue_url: issue_url.clone(),
    };
    let _ = app.emit("alert-popup", &payload);

    let app_handle = app.clone();
    let title_owned = escape_applescript(title);
    let body_owned = escape_applescript(body);

    tokio::spawn(async move {
        let clicked_open = tokio::task::spawn_blocking(move || {
            let script = if issue_url.is_some() {
                format!(
                    r#"set res to display alert "{}" message "{}" as informational buttons {{"Dismiss", "Open in Jira"}} default button "Open in Jira"
return button returned of res"#,
                    title_owned, body_owned
                )
            } else {
                format!(
                    r#"display alert "{}" message "{}" as informational buttons {{"OK"}} default button "OK"
return "OK""#,
                    title_owned, body_owned
                )
            };

            match std::process::Command::new("osascript")
                .arg("-e")
                .arg(&script)
                .output()
            {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    stdout.trim() == "Open in Jira"
                }
                Err(e) => {
                    log::warn!("Failed to display macOS alert popup: {}", e);
                    false
                }
            }
        })
        .await
        .unwrap_or(false);

        if clicked_open {
            if let Some(url) = payload.issue_url {
                let _ = app_handle.opener().open_url(url, None::<&str>);
            }
        }
    });
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    jira_bug_watcher_lib::run();
}

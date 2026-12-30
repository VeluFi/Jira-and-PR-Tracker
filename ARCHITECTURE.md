# Jira Bug Watcher for macOS — Architecture

## Overview
A lightweight macOS menu-bar desktop application built with **Tauri v2**, **Next.js (Static Export)**, **React**, **TypeScript**, **Tailwind CSS**, **SQLite**, and **Rust**.

## Security Boundary
- **API Credentials (Jira API Token)** never leave the Rust backend.
- Stored in **macOS Keychain** (`security-framework` / `keyring` crate) with an optional `.env` fallback for local development (`JIRA_BASE_URL`, `JIRA_EMAIL`, `JIRA_API_TOKEN` in Rust only, never prefixed with `NEXT_PUBLIC_`).
- All Jira REST API v3 calls are executed in Rust via `reqwest`, keeping tokens completely out of the WebView / frontend JavaScript.

## Directory Structure
```
jira-bug-watcher/
├── src/                        # Next.js App Router frontend (TypeScript + Tailwind CSS)
│   ├── app/
│   │   ├── layout.tsx          # Theme provider + root layout
│   │   └── page.tsx            # Main shell (Sidebar + Dashboard / Issues / Activity / Settings)
│   ├── components/
│   │   ├── Sidebar.tsx         # Navigation + connection status + pause/resume
│   │   ├── Dashboard.tsx       # Metrics cards + recent bugs + charts/indicators
│   │   ├── IssueList.tsx       # Searchable, filterable bug list + compact cards
│   │   ├── IssueDetailModal.tsx# Issue details & comment preview
│   │   ├── NotificationsView.tsx# Notification history & unread management
│   │   └── SettingsView.tsx    # Jira auth, projects, JQL, notifications, polling, startup
│   ├── lib/
│   │   ├── tauri.ts            # Typed Tauri invoke() wrappers & event listeners
│   │   └── types.ts            # Shared TypeScript interfaces
│   └── ...
├── src-tauri/                  # Rust backend (Tauri v2)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json        # Tauri v2 permissions (notification, autostart, tray, etc.)
│   └── src/
│       ├── lib.rs              # Tauri app setup, tray menu, background poller, commands
│       ├── main.rs             # Binary entry point
│       ├── db.rs               # SQLite schema, migrations, issue state & notification CRUD
│       ├── keychain.rs         # macOS Keychain credential storage + dev env fallback
│       ├── jira.rs             # Jira Cloud REST API v3 client (auth, projects, paginated JQL, rate-limits)
│       ├── monitor.rs          # State comparison engine & diff detection
│       ├── notifications.rs    # Native macOS notification dispatcher & category filtering
│       └── models.rs           # Serde structs for Jira, DB, Settings, and IPC
└── ...
```

## Monitoring & Diffing Engine
1. Background Tokio task runs every `poll_interval_seconds` (default: 120s / 2 minutes) when not paused.
2. Fetches issues using Jira REST API v3 `/rest/api/3/search/jql` with pagination (`nextPageToken` / `maxResults`), respecting `Retry-After` on HTTP 429 and exponential backoff on transient network errors.
3. Compares each fetched issue against its stored snapshot in SQLite (`issues` table):
   - **New issue**:
     - Assigned to current user -> `new_bug_assigned`
     - Priority is `Critical` or `Highest` -> `critical_bug_created`
   - **Existing issue**:
     - Assignee changed to current user -> `new_bug_assigned`
     - Priority changed -> `bug_priority_changed`
     - Status changed to resolved/done category -> `bug_resolved`
     - Status changed (other) -> `bug_status_changed`
     - Comment count increased (or latest comment timestamp newer & author != current user) -> `new_comment_received`
4. Deduplication: Each generated notification event is keyed by `(issue_key, event_type, state_hash)` in SQLite `notifications` table so identical transitions never fire twice.
5. Updates macOS menu-bar tray title/badge with unread count and emits `bugs-updated` / `notification-added` events to the React frontend.

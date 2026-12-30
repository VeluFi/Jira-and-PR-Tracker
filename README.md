# Jira & PR Tracker (Jira Bug Watcher for macOS)

A lightweight, production-quality macOS menu-bar desktop application built with **Tauri v2**, **Next.js**, **React**, **TypeScript**, **Tailwind CSS**, **SQLite**, and **Rust**. It monitors your Jira Cloud bugs, sends native macOS alert popups, and tracks GitHub branch promotions (`develop-v2` → `stage-v2`).

---

## Features

### 1. Jira Cloud Monitoring (Profile-Scoped)
- **Secure Authentication**: Stores your Jira API token in **macOS Keychain** (`com.jirabugwatcher.macos`)—API credentials never leave the Rust backend or touch frontend JavaScript.
- **Test Connection & Disconnect**: Verify credentials against `/rest/api/3/myself` before saving, and disconnect/clear local data at any time.
- **Profile-Only Dashboard**: Tracks bugs assigned to you, reported by you, or `@mentioning` you (default project: `CHOL — Chola AI`).
- **Dashboard Metrics**: Open bugs, In Progress, Critical / Highest, Resolved, and Overdue counts with compact issue cards and search/filters.

### 2. Native macOS Alert Popups & Reminder Flow
- **Alert Popups**: Displays native macOS modal alert dialogs (`Open in Jira` / `Dismiss`) when:
  - A bug is assigned or reassigned to you (includes priority & current open assigned bug count)
  - Someone `@mentions` you in a ticket comment
  - A bug's priority moves
  - A bug's status changes or is resolved
  - A critical bug is created
- **Periodic Reminder Flow**: Configurable reminder alerts (default: every 30 minutes) summarizing your open assigned bugs.
- **Category Toggles**: Enable or disable individual alert categories in **Settings**.

### 3. GitHub Release Tracker (`develop-v2` → `stage-v2`)
- **Branch Comparison**: Uses GitHub's Compare API (`/repos/{owner}/{repo}/compare/{base}...{head}`) and recent base commits to verify whether Jira tickets (`[A-Z][A-Z0-9]+-\d+`) merged in `develop-v2` have been promoted to `stage-v2`.
- **Jira / Git Drift Detection**: Flags tickets whose Jira status indicates QA/Stage/Done while the commit is still missing from `stage-v2`.
- **User & Status Filtering**: Filter by promotion state (`All`, `Pending`, `In stage-v2`, `Drift`), by **User / Author** dropdown, **My Tickets**, or keyword search.
- **Corporate TLS Support**: Loads macOS System Keychain root certificates (`System.keychain` & `SystemRootCertificates.keychain`) for environments behind corporate SSL inspection.

### 4. macOS Menu Bar Integration
- Runs quietly in the macOS menu bar with **Open Dashboard**, **Sync Now**, **Pause / Resume Monitoring**, **Recent Bugs** submenu, and **Quit**.
- Supports **Launch at macOS login** (`tauri-plugin-autostart`).
- Light, Dark, and System themes.

---

## Tech Stack
- **Desktop Framework**: Tauri v2 (Rust)
- **Frontend**: Next.js 15 (Static Export), React 19, TypeScript, Tailwind CSS v4, Lucide Icons
- **Persistence & Secrets**: SQLite (`rusqlite`, WAL mode) & macOS Keychain (`keyring`)
- **Testing**: Vitest + React Testing Library (frontend), `cargo test` + `wiremock` (Rust backend)

---

## Getting Started

### Prerequisites
- macOS 12.0+
- Node.js 20+ & npm
- Rust (`rustc` & `cargo`)
- Xcode Command Line Tools

### Install & Run Tests
```bash
# Install frontend dependencies
npm install

# Run frontend unit & component tests
npm test

# Run Rust unit & integration tests
cd src-tauri && cargo test
```

### Development & Production Build
```bash
# Run in development mode
npx tauri dev

# Build macOS .app bundle
npx tauri build --bundles app
```

The built macOS bundle is output to:
`src-tauri/target/release/bundle/macos/Jira Bug Watcher.app`

---

## Configuration
1. **Jira Cloud**:
   - Create an Atlassian API token at `https://id.atlassian.com/manage-profile/security/api-tokens`.
   - Open **Settings → Jira Cloud Connection**, enter your Jira Base URL, Email, and API Token, then click **Test Connection** → **Save & Connect**.
2. **GitHub Release Tracker**:
   - Create a read-only GitHub Personal Access Token (PAT) with `Contents: Read-only` (or classic `repo` scope).
   - Open **Release Tracker → GitHub Config**, enter Owner/Org, Repository, Source Branch (`develop-v2`), Target Branch (`stage-v2`), and PAT, then click **Connect & Compare**.

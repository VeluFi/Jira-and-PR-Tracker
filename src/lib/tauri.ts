import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AlertPopupPayload,
  AppSettings,
  BugIssue,
  ConnectionTestResult,
  DashboardStats,
  GitHubConnectionStatus,
  JiraConnectionStatus,
  JiraProject,
  NotificationEvent,
  PollSummary,
  ReleaseTrackerReport,
} from "./types";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new Error("Tauri runtime is not available in browser preview.");
  }
  return invoke<T>(cmd, args);
}

export const api = {
  getConnectionStatus: () => safeInvoke<JiraConnectionStatus>("get_connection_status"),
  testJiraConnection: (baseUrl: string, email: string, apiToken: string) =>
    safeInvoke<ConnectionTestResult>("test_jira_connection", {
      baseUrl,
      email,
      apiToken,
    }),
  saveJiraConnection: (baseUrl: string, email: string, apiToken: string) =>
    safeInvoke<JiraConnectionStatus>("save_jira_connection", {
      baseUrl,
      email,
      apiToken,
    }),
  disconnectJira: () => safeInvoke<void>("disconnect_jira"),
  listJiraProjects: () => safeInvoke<JiraProject[]>("list_jira_projects"),
  getIssues: () => safeInvoke<BugIssue[]>("get_issues"),
  getDashboardStats: () => safeInvoke<DashboardStats>("get_dashboard_stats"),
  getNotifications: (limit = 100) =>
    safeInvoke<NotificationEvent[]>("get_notifications", { limit }),
  markNotificationRead: (id: number) =>
    safeInvoke<void>("mark_notification_read", { id }),
  markAllNotificationsRead: () => safeInvoke<void>("mark_all_notifications_read"),
  getSettings: () => safeInvoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    safeInvoke<AppSettings>("save_settings", { settings }),
  togglePause: () => safeInvoke<AppSettings>("toggle_pause"),
  pollNow: () => safeInvoke<PollSummary>("poll_now"),
  openIssueUrl: (url: string) => safeInvoke<void>("open_issue_url", { url }),
  getGitHubStatus: () => safeInvoke<GitHubConnectionStatus>("get_github_status"),
  saveGitHubConfig: (params: {
    owner: string;
    repo: string;
    baseBranch: string;
    headBranch: string;
    token: string;
  }) => safeInvoke<GitHubConnectionStatus>("save_github_config", params),
  disconnectGitHub: () => safeInvoke<void>("disconnect_github"),
  fetchReleaseTracker: () => safeInvoke<ReleaseTrackerReport>("fetch_release_tracker"),
};

export async function subscribeToEvents(handlers: {
  onBugsUpdated?: () => void;
  onNotificationAdded?: (event: NotificationEvent) => void;
  onAlertPopup?: (payload: AlertPopupPayload) => void;
  onSettingsUpdated?: (settings: AppSettings) => void;
  onConnectionUpdated?: (status: JiraConnectionStatus) => void;
}): Promise<UnlistenFn[]> {
  if (!isTauri()) return [];
  const unlisteners: UnlistenFn[] = [];
  if (handlers.onBugsUpdated) {
    unlisteners.push(await listen("bugs-updated", handlers.onBugsUpdated));
  }
  if (handlers.onNotificationAdded) {
    unlisteners.push(
      await listen<NotificationEvent>("notification-added", (e) =>
        handlers.onNotificationAdded?.(e.payload)
      )
    );
  }
  if (handlers.onAlertPopup) {
    unlisteners.push(
      await listen<AlertPopupPayload>("alert-popup", (e) =>
        handlers.onAlertPopup?.(e.payload)
      )
    );
  }
  if (handlers.onSettingsUpdated) {
    unlisteners.push(
      await listen<AppSettings>("settings-updated", (e) =>
        handlers.onSettingsUpdated?.(e.payload)
      )
    );
  }
  if (handlers.onConnectionUpdated) {
    unlisteners.push(
      await listen<JiraConnectionStatus>("connection-updated", (e) =>
        handlers.onConnectionUpdated?.(e.payload)
      )
    );
  }
  return unlisteners;
}

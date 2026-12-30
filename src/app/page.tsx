"use client";

import React, { useCallback, useEffect, useState } from "react";
import { Sidebar } from "@/components/Sidebar";
import { Dashboard } from "@/components/Dashboard";
import { IssueList } from "@/components/IssueList";
import { IssueDetailModal } from "@/components/IssueDetailModal";
import { ReleaseTrackerView } from "@/components/ReleaseTrackerView";
import { SettingsView } from "@/components/SettingsView";
import { api, subscribeToEvents } from "@/lib/tauri";
import type {
  AlertPopupPayload,
  AppSettings,
  BugIssue,
  DashboardStats,
  GitHubConnectionStatus,
  JiraConnectionStatus,
  JiraProject,
  NavTab,
  ReleaseTrackerReport,
} from "@/lib/types";

const DEFAULT_SETTINGS: AppSettings = {
  selectedProjects: ["CHOL"],
  customJql: "",
  pollIntervalSeconds: 120,
  reminderEnabled: true,
  reminderIntervalMinutes: 30,
  launchAtStartup: false,
  isPaused: false,
  theme: "system",
  notifications: {
    newBugAssigned: true,
    mentionedInTicket: true,
    criticalBugCreated: true,
    bugPriorityChanged: true,
    bugStatusChanged: true,
    newCommentReceived: true,
    bugResolved: true,
  },
};

const DEFAULT_STATS: DashboardStats = {
  totalOpen: 0,
  inProgress: 0,
  critical: 0,
  resolved: 0,
  overdue: 0,
  unreadNotifications: 0,
  lastPollAt: null,
  lastError: null,
  isPaused: false,
  isConnected: false,
};

const DEFAULT_CONNECTION: JiraConnectionStatus = {
  baseUrl: "",
  email: "",
  accountId: "",
  displayName: "",
  hasToken: false,
  isConnected: false,
};

const DEFAULT_GITHUB: GitHubConnectionStatus = {
  owner: "",
  repo: "",
  baseBranch: "stage-v2",
  headBranch: "develop-v2",
  hasToken: false,
  isConnected: false,
};

export default function HomePage() {
  const [activeTab, setActiveTab] = useState<NavTab>("dashboard");
  const [stats, setStats] = useState<DashboardStats>(DEFAULT_STATS);
  const [issues, setIssues] = useState<BugIssue[]>([]);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [connection, setConnection] =
    useState<JiraConnectionStatus>(DEFAULT_CONNECTION);
  const [githubStatus, setGithubStatus] =
    useState<GitHubConnectionStatus>(DEFAULT_GITHUB);
  const [releaseReport, setReleaseReport] =
    useState<ReleaseTrackerReport | null>(null);
  const [releaseLoading, setReleaseLoading] = useState(false);
  const [releaseError, setReleaseError] = useState<string | null>(null);
  const [projects, setProjects] = useState<JiraProject[]>([]);
  const [selectedIssue, setSelectedIssue] = useState<BugIssue | null>(null);
  const [alertPopup, setAlertPopup] = useState<AlertPopupPayload | null>(null);
  const [isSyncing, setIsSyncing] = useState(false);

  const refreshData = useCallback(async () => {
    try {
      const [s, i, cfg, conn, gh] = await Promise.all([
        api.getDashboardStats(),
        api.getIssues(),
        api.getSettings(),
        api.getConnectionStatus(),
        api.getGitHubStatus(),
      ]);
      setStats(s);
      setIssues(i);
      setSettings(cfg);
      setConnection(conn);
      setGithubStatus(gh);
    } catch {
      // Browser preview fallback (no Tauri runtime)
    }
  }, []);

  useEffect(() => {
    refreshData();
    let unlisteners: Array<() => void> = [];
    subscribeToEvents({
      onBugsUpdated: () => {
        refreshData();
      },
      onNotificationAdded: () => {
        refreshData();
      },
      onAlertPopup: (payload) => {
        setAlertPopup(payload);
      },
      onSettingsUpdated: (updated) => {
        setSettings(updated);
      },
      onConnectionUpdated: (conn) => {
        setConnection(conn);
        refreshData();
      },
    }).then((fns) => {
      unlisteners = fns;
    });

    return () => {
      unlisteners.forEach((fn) => fn());
    };
  }, [refreshData]);

  // Apply light/dark/system theme class
  useEffect(() => {
    const root = document.documentElement;
    const apply = (dark: boolean) => {
      root.classList.toggle("dark", dark);
    };
    if (settings.theme === "dark") {
      apply(true);
      return;
    }
    if (settings.theme === "light") {
      apply(false);
      return;
    }
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    apply(mq.matches);
    const handler = (e: MediaQueryListEvent) => apply(e.matches);
    mq.addEventListener("change", handler);
    return () => mq.removeEventListener("change", handler);
  }, [settings.theme]);

  const handleSyncNow = async () => {
    setIsSyncing(true);
    try {
      await api.pollNow();
      await refreshData();
    } catch {
      await refreshData();
    } finally {
      setIsSyncing(false);
    }
  };

  const handleTogglePause = async () => {
    try {
      const updated = await api.togglePause();
      setSettings(updated);
      await refreshData();
    } catch {
      // ignore outside Tauri
    }
  };

  const handleChangeTheme = async (theme: "system" | "light" | "dark") => {
    const updated = { ...settings, theme };
    setSettings(updated);
    try {
      await api.saveSettings(updated);
    } catch {
      // ignore outside Tauri
    }
  };

  const handleLoadProjects = async () => {
    try {
      const list = await api.listJiraProjects();
      setProjects(list);
    } catch {
      // ignore
    }
  };

  const handleRefreshReleaseTracker = async () => {
    setReleaseLoading(true);
    setReleaseError(null);
    try {
      const rep = await api.fetchReleaseTracker();
      setReleaseReport(rep);
    } catch (err) {
      setReleaseError(err instanceof Error ? err.message : String(err));
    } finally {
      setReleaseLoading(false);
    }
  };

  return (
    <div className="h-screen w-screen flex bg-[var(--bg-app)] text-[var(--text-primary)] overflow-hidden">
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        stats={stats}
        isSyncing={isSyncing}
        onSyncNow={handleSyncNow}
        onTogglePause={handleTogglePause}
        theme={settings.theme}
        onChangeTheme={handleChangeTheme}
      />

      <main className="flex-1 flex flex-col min-w-0 overflow-hidden">
        {/* Top drag region for macOS overlay titlebar */}
        <div className="h-8 shrink-0 titlebar-drag" />

        <div className="flex-1 overflow-y-auto px-6 pb-8">
          {activeTab === "dashboard" && (
            <Dashboard
              stats={stats}
              issues={issues}
              onSelectIssue={setSelectedIssue}
              onOpenExternal={(url) => api.openIssueUrl(url).catch(() => {})}
              onGoToSettings={() => setActiveTab("settings")}
              onViewAllBugs={() => setActiveTab("bugs")}
            />
          )}

          {activeTab === "bugs" && (
            <IssueList
              issues={issues}
              onSelectIssue={setSelectedIssue}
              onOpenExternal={(url) => api.openIssueUrl(url).catch(() => {})}
            />
          )}

          {activeTab === "releases" && (
            <ReleaseTrackerView
              status={githubStatus}
              report={releaseReport}
              currentUserName={connection.displayName}
              isLoading={releaseLoading}
              error={releaseError}
              onSaveConfig={async (params) => {
                setReleaseError(null);
                try {
                  const saved = await api.saveGitHubConfig(params);
                  setGithubStatus(saved);
                  await handleRefreshReleaseTracker();
                } catch (err) {
                  setReleaseError(err instanceof Error ? err.message : String(err));
                  throw err;
                }
              }}
              onDisconnect={async () => {
                await api.disconnectGitHub();
                setGithubStatus(DEFAULT_GITHUB);
                setReleaseReport(null);
              }}
              onRefresh={handleRefreshReleaseTracker}
              onOpenExternal={(url) => api.openIssueUrl(url).catch(() => {})}
            />
          )}

          {activeTab === "settings" && (
            <SettingsView
              connection={connection}
              settings={settings}
              projects={projects}
              onTestConnection={api.testJiraConnection}
              onSaveConnection={async (url, mail, tok) => {
                const conn = await api.saveJiraConnection(url, mail, tok);
                setConnection(conn);
                await handleLoadProjects();
                await refreshData();
              }}
              onDisconnect={async () => {
                await api.disconnectJira();
                setProjects([]);
                await refreshData();
              }}
              onLoadProjects={handleLoadProjects}
              onSaveSettings={async (updated) => {
                const saved = await api.saveSettings(updated);
                setSettings(saved);
                await refreshData();
              }}
            />
          )}
        </div>
      </main>

      <IssueDetailModal
        issue={selectedIssue}
        onClose={() => setSelectedIssue(null)}
        onOpenExternal={(url) => api.openIssueUrl(url).catch(() => {})}
      />

      {alertPopup && (
        <div
          className="fixed inset-0 z-50 bg-black/50 backdrop-blur-xs flex items-center justify-center p-4"
          onClick={() => setAlertPopup(null)}
        >
          <div
            className="w-full max-w-md rounded-2xl bg-[var(--bg-card)] border border-blue-500/30 shadow-2xl p-5 space-y-3"
            onClick={(e) => e.stopPropagation()}
          >
            <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
              {alertPopup.title}
            </h3>
            <p className="text-xs text-slate-600 dark:text-slate-300 leading-relaxed">
              {alertPopup.body}
            </p>
            <div className="flex justify-end gap-2 pt-2">
              <button
                onClick={() => setAlertPopup(null)}
                className="px-3 py-1.5 rounded-lg text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-white/10"
              >
                Dismiss
              </button>
              {alertPopup.issueUrl && (
                <button
                  onClick={() => {
                    const url = alertPopup.issueUrl;
                    setAlertPopup(null);
                    if (url) api.openIssueUrl(url).catch(() => {});
                  }}
                  className="px-3.5 py-1.5 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 transition"
                >
                  Open in Jira
                </button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

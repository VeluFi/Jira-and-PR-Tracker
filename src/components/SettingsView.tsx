"use client";

import React, { useEffect, useState } from "react";
import {
  CheckCircle2,
  KeyRound,
  LogOut,
  RefreshCw,
  ShieldCheck,
  XCircle,
} from "lucide-react";
import type {
  AppSettings,
  ConnectionTestResult,
  JiraConnectionStatus,
  JiraProject,
  NotificationPreferences,
} from "@/lib/types";

interface SettingsViewProps {
  connection: JiraConnectionStatus;
  settings: AppSettings;
  projects: JiraProject[];
  onTestConnection: (
    baseUrl: string,
    email: string,
    apiToken: string
  ) => Promise<ConnectionTestResult>;
  onSaveConnection: (
    baseUrl: string,
    email: string,
    apiToken: string
  ) => Promise<void>;
  onDisconnect: () => Promise<void>;
  onLoadProjects: () => Promise<void>;
  onSaveSettings: (settings: AppSettings) => Promise<void>;
}

const NOTIFICATION_ITEMS: Array<{
  key: keyof NotificationPreferences;
  label: string;
  desc: string;
}> = [
  {
    key: "newBugAssigned",
    label: "New bug assigned",
    desc: "Show alert popup when a bug is newly assigned to your account",
  },
  {
    key: "mentionedInTicket",
    label: "Mentioned in a ticket",
    desc: "Show alert popup when someone @mentions you in a ticket comment",
  },
  {
    key: "criticalBugCreated",
    label: "Critical bug created",
    desc: "Notify when a Critical or Highest priority bug is created",
  },
  {
    key: "bugPriorityChanged",
    label: "Bug priority changed",
    desc: "Notify when a tracked bug's priority changes",
  },
  {
    key: "bugStatusChanged",
    label: "Bug status changed",
    desc: "Notify when a bug moves between workflow statuses",
  },
  {
    key: "newCommentReceived",
    label: "New comment received",
    desc: "Notify when a new comment is added to a tracked bug",
  },
  {
    key: "bugResolved",
    label: "Bug resolved",
    desc: "Notify when a bug transitions to Done / Resolved",
  },
];

export function SettingsView({
  connection,
  settings,
  projects,
  onTestConnection,
  onSaveConnection,
  onDisconnect,
  onLoadProjects,
  onSaveSettings,
}: SettingsViewProps) {
  const [baseUrl, setBaseUrl] = useState(connection.baseUrl);
  const [email, setEmail] = useState(connection.email);
  const [apiToken, setApiToken] = useState("");
  const [testResult, setTestResult] = useState<ConnectionTestResult | null>(null);
  const [isTesting, setIsTesting] = useState(false);
  const [isSavingConn, setIsSavingConn] = useState(false);
  const [connError, setConnError] = useState<string | null>(null);

  const [draft, setDraft] = useState<AppSettings>(settings);
  const [isSavingSettings, setIsSavingSettings] = useState(false);
  const [savedBanner, setSavedBanner] = useState(false);

  useEffect(() => {
    setBaseUrl(connection.baseUrl);
    setEmail(connection.email);
  }, [connection.baseUrl, connection.email]);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const handleTest = async () => {
    setIsTesting(true);
    setTestResult(null);
    setConnError(null);
    try {
      const res = await onTestConnection(baseUrl, email, apiToken);
      setTestResult(res);
    } catch (err) {
      setConnError(err instanceof Error ? err.message : String(err));
    } finally {
      setIsTesting(false);
    }
  };

  const handleSaveConn = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsSavingConn(true);
    setConnError(null);
    try {
      await onSaveConnection(baseUrl, email, apiToken);
      setApiToken("");
    } catch (err) {
      setConnError(err instanceof Error ? err.message : String(err));
    } finally {
      setIsSavingConn(false);
    }
  };

  const handleSavePrefs = async () => {
    setIsSavingSettings(true);
    try {
      await onSaveSettings(draft);
      setSavedBanner(true);
      setTimeout(() => setSavedBanner(false), 2500);
    } finally {
      setIsSavingSettings(false);
    }
  };

  const toggleProject = (key: string) => {
    setDraft((prev) => {
      const exists = prev.selectedProjects.includes(key);
      return {
        ...prev,
        selectedProjects: exists
          ? prev.selectedProjects.filter((p) => p !== key)
          : [...prev.selectedProjects, key],
      };
    });
  };

  return (
    <div className="space-y-6 max-w-3xl">
      <div>
        <h1 className="text-xl font-semibold tracking-tight">Settings</h1>
        <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
          Configure Jira Cloud credentials, monitoring filters, and native macOS notifications.
        </p>
      </div>

      {/* Jira Authentication Card */}
      <form
        onSubmit={handleSaveConn}
        className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-5 space-y-4"
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <KeyRound className="w-4 h-4 text-blue-500" />
            <h2 className="text-sm font-semibold">Jira Cloud Connection</h2>
          </div>
          {connection.isConnected && (
            <span className="inline-flex items-center gap-1.5 text-xs font-medium text-emerald-600 dark:text-emerald-400">
              <ShieldCheck className="w-4 h-4" />
              Connected as {connection.displayName}
            </span>
          )}
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div>
            <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
              Jira Base URL
            </label>
            <input
              type="text"
              required
              value={baseUrl}
              onChange={(e) => setBaseUrl(e.target.value)}
              placeholder="https://your-org.atlassian.net"
              className="w-full px-3 py-2 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
              Atlassian Email
            </label>
            <input
              type="email"
              required
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="you@company.com"
              className="w-full px-3 py-2 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
            />
          </div>
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
            API Token (stored in macOS Keychain)
          </label>
          <input
            type="password"
            value={apiToken}
            onChange={(e) => setApiToken(e.target.value)}
            placeholder={
              connection.hasToken
                ? "•••••••••••••••• (leave blank to keep existing Keychain token)"
                : "Paste your Atlassian API token"
            }
            className="w-full px-3 py-2 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
          />
        </div>

        {testResult && (
          <div
            className={`rounded-lg p-3 text-xs flex items-center gap-2 ${
              testResult.success
                ? "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/10 dark:text-emerald-300"
                : "bg-red-50 text-red-700 dark:bg-red-500/10 dark:text-red-300"
            }`}
          >
            {testResult.success ? (
              <>
                <CheckCircle2 className="w-4 h-4 shrink-0" />
                <span>
                  Verified! Authenticated as <strong>{testResult.displayName}</strong>
                </span>
              </>
            ) : (
              <>
                <XCircle className="w-4 h-4 shrink-0" />
                <span>{testResult.error ?? "Connection test failed"}</span>
              </>
            )}
          </div>
        )}

        {connError && (
          <div className="rounded-lg p-3 text-xs bg-red-50 text-red-700 dark:bg-red-500/10 dark:text-red-300">
            {connError}
          </div>
        )}

        <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleTest}
              disabled={isTesting || !baseUrl || !email}
              className="px-3.5 py-2 rounded-lg text-xs font-medium bg-[var(--bg-subtle)] hover:bg-slate-200 dark:hover:bg-white/10 disabled:opacity-40 transition"
            >
              {isTesting ? "Testing..." : "Test Connection"}
            </button>
            <button
              type="submit"
              disabled={isSavingConn || !baseUrl || !email}
              className="px-4 py-2 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40 transition"
            >
              {isSavingConn ? "Saving..." : "Save & Connect"}
            </button>
          </div>

          {connection.isConnected && (
            <button
              type="button"
              onClick={onDisconnect}
              className="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg text-xs font-medium text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-500/10 transition"
            >
              <LogOut className="w-3.5 h-3.5" />
              Disconnect
            </button>
          )}
        </div>
      </form>

      {/* Projects & JQL */}
      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold">Projects & JQL Filter</h2>
          {connection.isConnected && (
            <button
              type="button"
              onClick={onLoadProjects}
              className="inline-flex items-center gap-1 text-xs font-medium text-blue-600 dark:text-blue-400 hover:underline"
            >
              <RefreshCw className="w-3 h-3" />
              Refresh Projects
            </button>
          )}
        </div>

        <div className="flex flex-wrap gap-2">
          {(projects.length > 0
            ? projects
            : [{ id: "chol-default", key: "CHOL", name: "Chola AI" }]
          ).map((p) => {
            const selected = draft.selectedProjects.includes(p.key);
            return (
              <button
                key={p.id}
                type="button"
                onClick={() => toggleProject(p.key)}
                className={`px-2.5 py-1 rounded-lg text-xs font-medium border transition ${
                  selected
                    ? "bg-blue-600 text-white border-blue-600"
                    : "bg-[var(--bg-subtle)] border-transparent text-slate-700 dark:text-slate-300"
                }`}
              >
                {p.key} — {p.name}
              </button>
            );
          })}
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
            Custom JQL Filter (optional — overrides default bug query)
          </label>
          <input
            type="text"
            value={draft.customJql}
            onChange={(e) => setDraft((d) => ({ ...d, customJql: e.target.value }))}
            placeholder="issuetype = Bug AND (assignee = currentUser() OR reporter = currentUser()) ORDER BY updated DESC"
            className="w-full px-3 py-2 text-xs font-mono rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
          />
        </div>
      </div>

      {/* Monitoring & Startup */}
      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-5 space-y-4">
        <h2 className="text-sm font-semibold">Monitoring & Startup</h2>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
              Polling Interval
            </label>
            <select
              value={draft.pollIntervalSeconds}
              onChange={(e) =>
                setDraft((d) => ({
                  ...d,
                  pollIntervalSeconds: Number(e.target.value),
                }))
              }
              className="w-full px-3 py-2 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
            >
              <option value={60}>Every 1 minute</option>
              <option value={120}>Every 2 minutes (Default)</option>
              <option value={300}>Every 5 minutes</option>
              <option value={600}>Every 10 minutes</option>
            </select>
          </div>

          <div className="flex flex-col justify-end space-y-2">
            <label className="flex items-center gap-2 text-xs cursor-pointer">
              <input
                type="checkbox"
                checked={draft.launchAtStartup}
                onChange={(e) =>
                  setDraft((d) => ({ ...d, launchAtStartup: e.target.checked }))
                }
                className="rounded border-slate-300 text-blue-600"
              />
              Launch at macOS login
            </label>

            <label className="flex items-center gap-2 text-xs cursor-pointer">
              <input
                type="checkbox"
                checked={draft.isPaused}
                onChange={(e) =>
                  setDraft((d) => ({ ...d, isPaused: e.target.checked }))
                }
                className="rounded border-slate-300 text-blue-600"
              />
              Pause background monitoring
            </label>
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2 border-t border-[var(--border-subtle)]">
          <label className="flex items-center gap-2 text-xs cursor-pointer">
            <input
              type="checkbox"
              checked={draft.reminderEnabled}
              onChange={(e) =>
                setDraft((d) => ({ ...d, reminderEnabled: e.target.checked }))
              }
              className="rounded border-slate-300 text-blue-600"
            />
            Enable periodic reminder for open assigned bugs
          </label>

          <div>
            <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 mb-1">
              Reminder Interval
            </label>
            <select
              disabled={!draft.reminderEnabled}
              value={draft.reminderIntervalMinutes}
              onChange={(e) =>
                setDraft((d) => ({
                  ...d,
                  reminderIntervalMinutes: Number(e.target.value),
                }))
              }
              className="w-full px-3 py-2 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none disabled:opacity-40"
            >
              <option value={15}>Every 15 minutes</option>
              <option value={30}>Every 30 minutes (Default)</option>
              <option value={60}>Every 1 hour</option>
              <option value={120}>Every 2 hours</option>
            </select>
          </div>
        </div>
      </div>

      {/* Notification Categories */}
      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-5 space-y-3">
        <h2 className="text-sm font-semibold">macOS Notification Categories</h2>
        <div className="divide-y divide-[var(--border-subtle)]">
          {NOTIFICATION_ITEMS.map((item) => (
            <label
              key={item.key}
              className="py-2.5 flex items-center justify-between gap-4 cursor-pointer"
            >
              <div>
                <p className="text-xs font-medium">{item.label}</p>
                <p className="text-[11px] text-slate-500 dark:text-slate-400">
                  {item.desc}
                </p>
              </div>
              <input
                type="checkbox"
                checked={draft.notifications[item.key]}
                onChange={(e) =>
                  setDraft((d) => ({
                    ...d,
                    notifications: {
                      ...d.notifications,
                      [item.key]: e.target.checked,
                    },
                  }))
                }
                className="h-4 w-4 rounded border-slate-300 text-blue-600"
              />
            </label>
          ))}
        </div>
      </div>

      <div className="flex items-center justify-end gap-3">
        {savedBanner && (
          <span className="text-xs font-medium text-emerald-600 dark:text-emerald-400">
            Preferences saved
          </span>
        )}
        <button
          type="button"
          onClick={handleSavePrefs}
          disabled={isSavingSettings}
          className="px-4 py-2 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40 transition"
        >
          {isSavingSettings ? "Saving..." : "Save Preferences"}
        </button>
      </div>
    </div>
  );
}

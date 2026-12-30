"use client";

import React, { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  ExternalLink,
  GitBranch,
  LogOut,
  RefreshCw,
  Search,
} from "lucide-react";
import type {
  GitHubConnectionStatus,
  ReleaseTrackerReport,
} from "@/lib/types";
import { formatRelativeTime } from "@/lib/filters";

interface ReleaseTrackerViewProps {
  status: GitHubConnectionStatus;
  report: ReleaseTrackerReport | null;
  currentUserName?: string;
  isLoading: boolean;
  error: string | null;
  onSaveConfig: (params: {
    owner: string;
    repo: string;
    baseBranch: string;
    headBranch: string;
    token: string;
  }) => Promise<void>;
  onDisconnect: () => Promise<void>;
  onRefresh: () => Promise<void>;
  onOpenExternal: (url: string) => void;
}

export function ReleaseTrackerView({
  status,
  report,
  currentUserName,
  isLoading,
  error,
  onSaveConfig,
  onDisconnect,
  onRefresh,
  onOpenExternal,
}: ReleaseTrackerViewProps) {
  const [owner, setOwner] = useState(status.owner);
  const [repo, setRepo] = useState(status.repo);
  const [headBranch, setHeadBranch] = useState(status.headBranch || "develop-v2");
  const [baseBranch, setBaseBranch] = useState(status.baseBranch || "stage-v2");
  const [token, setToken] = useState("");
  const [showConfig, setShowConfig] = useState(!status.isConnected);
  const [filterState, setFilterState] = useState<
    "all" | "pending" | "promoted" | "drift"
  >("all");
  const [selectedUser, setSelectedUser] = useState<string>("all");
  const [onlyMine, setOnlyMine] = useState(false);
  const [search, setSearch] = useState("");
  const [saving, setSaving] = useState(false);

  const uniqueUsers = useMemo(() => {
    if (!report) return [];
    const set = new Set<string>();
    for (const item of report.items) {
      if (item.commitAuthor && item.commitAuthor !== "Unknown") {
        set.add(item.commitAuthor);
      }
      if (item.assigneeName) {
        set.add(item.assigneeName);
      }
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }, [report]);

  useEffect(() => {
    setOwner(status.owner);
    setRepo(status.repo);
    setHeadBranch(status.headBranch || "develop-v2");
    setBaseBranch(status.baseBranch || "stage-v2");
  }, [status.owner, status.repo, status.headBranch, status.baseBranch]);

  const filteredItems = useMemo(() => {
    if (!report) return [];
    const q = search.trim().toLowerCase();
    const me = currentUserName?.trim().toLowerCase() ?? "";
    return report.items.filter((item) => {
      if (filterState !== "all" && item.promotionState !== filterState) {
        return false;
      }
      if (selectedUser !== "all") {
        const matchesUser =
          item.commitAuthor === selectedUser || item.assigneeName === selectedUser;
        if (!matchesUser) return false;
      }
      if (onlyMine && me) {
        const isMine =
          item.commitAuthor.toLowerCase().includes(me) ||
          (item.assigneeName?.toLowerCase().includes(me) ?? false);
        if (!isMine) return false;
      }
      if (q) {
        const hay = [
          item.issueKey,
          item.summary ?? "",
          item.commitMessage,
          item.commitAuthor,
          item.assigneeName ?? "",
          item.jiraStatus ?? "",
        ]
          .join(" ")
          .toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [report, filterState, selectedUser, onlyMine, currentUserName, search]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    try {
      const cleanOwner = owner
        .trim()
        .replace(/^https?:\/\/github\.com\//i, "")
        .replace(/^\/+|\/+$/g, "");
      const cleanRepo = repo
        .trim()
        .replace(/^https?:\/\/github\.com\//i, "")
        .replace(/\.git$/i, "")
        .replace(/^\/+|\/+$/g, "");
      await onSaveConfig({
        owner: cleanOwner,
        repo: cleanRepo,
        baseBranch: baseBranch.trim(),
        headBranch: headBranch.trim(),
        token,
      });
      setOwner(cleanOwner);
      setRepo(cleanRepo);
      setToken("");
      setShowConfig(false);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">
            Release Tracker ({headBranch || "develop-v2"} →{" "}
            {baseBranch || "stage-v2"})
          </h1>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
            {report
              ? `${report.owner}/${report.repo} • ${report.aheadBy} commits ahead • Synced ${formatRelativeTime(report.syncedAt)}`
              : "Compare develop-v2 against stage-v2 to verify whether your Jira tickets were promoted."}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setShowConfig((s) => !s)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-[var(--bg-card)] border border-[var(--border-subtle)] hover:bg-slate-50 dark:hover:bg-white/5 transition"
          >
            {showConfig ? "Hide Config" : "GitHub Config"}
          </button>
          {status.isConnected && (
            <button
              type="button"
              onClick={onRefresh}
              disabled={isLoading}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40 transition"
            >
              <RefreshCw
                className={`w-3.5 h-3.5 ${isLoading ? "animate-spin" : ""}`}
              />
              Compare Branches
            </button>
          )}
        </div>
      </div>

      {/* GitHub Configuration Panel */}
      {showConfig && (
        <form
          onSubmit={handleSubmit}
          className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-4 space-y-3"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <GitBranch className="w-4 h-4 text-blue-500" />
              <h2 className="text-sm font-semibold">GitHub Repository</h2>
            </div>
            {status.isConnected && (
              <button
                type="button"
                onClick={onDisconnect}
                className="inline-flex items-center gap-1 text-xs font-medium text-red-600 dark:text-red-400 hover:underline"
              >
                <LogOut className="w-3.5 h-3.5" />
                Disconnect
              </button>
            )}
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
            <div>
              <label className="block text-[11px] font-medium text-slate-500 mb-1">
                Owner / Org
              </label>
              <input
                type="text"
                required
                value={owner}
                onChange={(e) => setOwner(e.target.value)}
                placeholder="your-org"
                className="w-full px-3 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              />
            </div>
            <div>
              <label className="block text-[11px] font-medium text-slate-500 mb-1">
                Repository
              </label>
              <input
                type="text"
                required
                value={repo}
                onChange={(e) => setRepo(e.target.value)}
                placeholder="your-repo"
                className="w-full px-3 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              />
            </div>
            <div>
              <label className="block text-[11px] font-medium text-slate-500 mb-1">
                Source Branch (Head)
              </label>
              <input
                type="text"
                required
                value={headBranch}
                onChange={(e) => setHeadBranch(e.target.value)}
                placeholder="develop-v2"
                className="w-full px-3 py-1.5 text-xs font-mono rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              />
            </div>
            <div>
              <label className="block text-[11px] font-medium text-slate-500 mb-1">
                Target Branch (Base)
              </label>
              <input
                type="text"
                required
                value={baseBranch}
                onChange={(e) => setBaseBranch(e.target.value)}
                placeholder="stage-v2"
                className="w-full px-3 py-1.5 text-xs font-mono rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              />
            </div>
          </div>

          <div className="flex flex-wrap items-end gap-3">
            <div className="flex-1 min-w-[240px]">
              <label className="block text-[11px] font-medium text-slate-500 mb-1">
                GitHub PAT (repo read scope, stored in macOS Keychain)
              </label>
              <input
                type="password"
                value={token}
                onChange={(e) => setToken(e.target.value)}
                placeholder={
                  status.hasToken
                    ? "•••••••••••••••• (leave blank to keep existing Keychain token)"
                    : "ghp_..."
                }
                className="w-full px-3 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              />
            </div>
            <button
              type="submit"
              disabled={saving || !owner || !repo}
              className="px-4 py-1.5 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40 transition"
            >
              {saving ? "Connecting..." : "Connect & Compare"}
            </button>
          </div>
        </form>
      )}

      {error && (
        <div className="rounded-xl border border-red-200 dark:border-red-500/30 bg-red-50/80 dark:bg-red-500/10 p-3.5 flex items-start gap-2.5">
          <AlertTriangle className="w-4 h-4 text-red-500 shrink-0 mt-0.5" />
          <div className="text-xs text-red-700 dark:text-red-300">{error}</div>
        </div>
      )}

      {/* Summary Cards */}
      {report && (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] border-l-4 border-l-amber-500 p-4 shadow-xs">
              <div className="flex items-center justify-between">
                <span className="text-xs font-medium text-slate-500 dark:text-slate-400">
                  Pending in {report.headBranch}
                </span>
                <Clock className="w-4 h-4 text-amber-500" />
              </div>
              <div className="mt-2 text-2xl font-bold">{report.pendingCount}</div>
            </div>

            <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] border-l-4 border-l-emerald-500 p-4 shadow-xs">
              <div className="flex items-center justify-between">
                <span className="text-xs font-medium text-slate-500 dark:text-slate-400">
                  Promoted to {report.baseBranch}
                </span>
                <CheckCircle2 className="w-4 h-4 text-emerald-500" />
              </div>
              <div className="mt-2 text-2xl font-bold">
                {report.promotedCount}
              </div>
            </div>

            <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] border-l-4 border-l-red-500 p-4 shadow-xs">
              <div className="flex items-center justify-between">
                <span className="text-xs font-medium text-slate-500 dark:text-slate-400">
                  Jira / Git Drift
                </span>
                <AlertTriangle className="w-4 h-4 text-red-500" />
              </div>
              <div className="mt-2 text-2xl font-bold">{report.driftCount}</div>
            </div>
          </div>

          {/* Filter & Search Bar */}
          <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-3 flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-1.5">
              {(
                [
                  { id: "all", label: `All (${report.items.length})` },
                  { id: "pending", label: `Pending (${report.pendingCount})` },
                  { id: "promoted", label: `In ${report.baseBranch} (${report.promotedCount})` },
                  { id: "drift", label: `Drift (${report.driftCount})` },
                ] as const
              ).map((tab) => (
                <button
                  key={tab.id}
                  onClick={() => setFilterState(tab.id)}
                  className={`px-2.5 py-1 rounded-lg text-xs font-medium transition ${
                    filterState === tab.id
                      ? "bg-blue-600 text-white"
                      : "bg-[var(--bg-subtle)] text-slate-600 dark:text-slate-300"
                  }`}
                >
                  {tab.label}
                </button>
              ))}
            </div>

            <div className="flex flex-wrap items-center gap-2 flex-1 justify-end">
              <select
                aria-label="Filter by user"
                value={selectedUser}
                onChange={(e) => setSelectedUser(e.target.value)}
                className="px-2.5 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
              >
                <option value="all">All Users</option>
                {uniqueUsers.map((u) => (
                  <option key={u} value={u}>
                    {u}
                  </option>
                ))}
              </select>

              {currentUserName && (
                <label className="inline-flex items-center gap-1.5 text-xs cursor-pointer select-none px-2">
                  <input
                    type="checkbox"
                    checked={onlyMine}
                    onChange={(e) => setOnlyMine(e.target.checked)}
                    className="rounded border-slate-300 text-blue-600"
                  />
                  My Tickets
                </label>
              )}

              <div className="relative min-w-[180px] flex-1 max-w-xs">
                <Search className="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                <input
                  type="text"
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder="Filter by key, summary, author..."
                  className="w-full pl-8 pr-3 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
                />
              </div>
            </div>
          </div>

          {/* Ticket Promotion List */}
          <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] overflow-hidden divide-y divide-[var(--border-subtle)]">
            {filteredItems.length === 0 ? (
              <div className="p-8 text-center text-xs text-slate-500 dark:text-slate-400">
                No matching tickets found between {report.headBranch} and{" "}
                {report.baseBranch}.
              </div>
            ) : (
              filteredItems.map((item) => (
                <div
                  key={`${item.issueKey}-${item.commitSha}`}
                  className="px-4 py-3 flex items-center justify-between gap-4 hover:bg-slate-50 dark:hover:bg-white/[0.03] transition"
                >
                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex items-center gap-2 flex-wrap">
                      <span className="text-xs font-mono font-semibold text-blue-600 dark:text-blue-400">
                        {item.issueKey}
                      </span>
                      {item.jiraStatus && (
                        <span className="px-2 py-0.5 rounded text-[11px] font-medium bg-slate-100 text-slate-700 dark:bg-white/10 dark:text-slate-300">
                          Jira: {item.jiraStatus}
                        </span>
                      )}
                      {item.promotionState === "promoted" && (
                        <span className="px-2 py-0.5 rounded text-[11px] font-semibold bg-emerald-100 text-emerald-700 dark:bg-emerald-500/20 dark:text-emerald-300">
                          In {report.baseBranch}
                        </span>
                      )}
                      {item.promotionState === "pending" && (
                        <span className="px-2 py-0.5 rounded text-[11px] font-semibold bg-amber-100 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
                          Only in {report.headBranch}
                        </span>
                      )}
                      {item.promotionState === "drift" && (
                        <span className="px-2 py-0.5 rounded text-[11px] font-semibold bg-red-100 text-red-700 dark:bg-red-500/20 dark:text-red-300">
                          Drift: Not in {report.baseBranch}
                        </span>
                      )}
                    </div>

                    <p className="text-sm font-medium truncate">
                      {item.summary ?? item.commitMessage}
                    </p>

                    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] text-slate-500 dark:text-slate-400">
                      <span className="font-mono">{item.commitSha}</span>
                      <span>{item.commitAuthor}</span>
                      {item.assigneeName && <span>Assignee: {item.assigneeName}</span>}
                      {item.commitDate && (
                        <span>{formatRelativeTime(item.commitDate)}</span>
                      )}
                      {item.driftReason && (
                        <span className="text-red-600 dark:text-red-400 font-medium">
                          {item.driftReason}
                        </span>
                      )}
                    </div>
                  </div>

                  <button
                    onClick={() => onOpenExternal(item.commitUrl)}
                    title="Open commit on GitHub"
                    className="p-2 rounded-lg text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-white/10"
                  >
                    <ExternalLink className="w-4 h-4" />
                  </button>
                </div>
              ))
            )}
          </div>
        </>
      )}
    </div>
  );
}

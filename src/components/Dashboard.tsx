"use client";

import React from "react";
import {
  AlertTriangle,
  Bug,
  CheckCircle2,
  Clock,
  ExternalLink,
  Flame,
  MessageSquare,
  Settings,
  User,
} from "lucide-react";
import type { BugIssue, DashboardStats } from "@/lib/types";
import { filterMyTickets, formatRelativeTime } from "@/lib/filters";

interface DashboardProps {
  stats: DashboardStats;
  issues: BugIssue[];
  onSelectIssue: (issue: BugIssue) => void;
  onOpenExternal: (url: string) => void;
  onGoToSettings: () => void;
  onViewAllBugs: () => void;
}

export function PriorityBadge({ priority }: { priority: string }) {
  const p = priority.toLowerCase();
  let cls = "bg-slate-100 text-slate-700 dark:bg-white/10 dark:text-slate-300";
  if (p === "critical" || p === "highest") {
    cls = "bg-red-100 text-red-700 dark:bg-red-500/20 dark:text-red-300";
  } else if (p === "high") {
    cls = "bg-orange-100 text-orange-700 dark:bg-orange-500/20 dark:text-orange-300";
  } else if (p === "low" || p === "lowest") {
    cls = "bg-sky-100 text-sky-700 dark:bg-sky-500/20 dark:text-sky-300";
  }
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded-md text-[11px] font-semibold ${cls}`}>
      {priority}
    </span>
  );
}

export function StatusBadge({
  status,
  category,
}: {
  status: string;
  category: string;
}) {
  const c = category.toLowerCase();
  let cls = "bg-slate-100 text-slate-700 dark:bg-white/10 dark:text-slate-300";
  if (c === "done") {
    cls = "bg-emerald-100 text-emerald-700 dark:bg-emerald-500/20 dark:text-emerald-300";
  } else if (c === "indeterminate") {
    cls = "bg-blue-100 text-blue-700 dark:bg-blue-500/20 dark:text-blue-300";
  }
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded-md text-[11px] font-medium ${cls}`}>
      {status}
    </span>
  );
}

export function Dashboard({
  stats,
  issues,
  onSelectIssue,
  onOpenExternal,
  onGoToSettings,
  onViewAllBugs,
}: DashboardProps) {
  const myIssues = filterMyTickets(issues);
  const recentIssues = myIssues.slice(0, 8);

  const openCount = myIssues.filter(
    (i) => i.statusCategory.toLowerCase() !== "done"
  ).length;
  const inProgressCount = myIssues.filter(
    (i) => i.statusCategory.toLowerCase() === "indeterminate"
  ).length;
  const criticalCount = myIssues.filter(
    (i) => i.isCritical && i.statusCategory.toLowerCase() !== "done"
  ).length;
  const resolvedCount = myIssues.filter(
    (i) => i.statusCategory.toLowerCase() === "done"
  ).length;
  const overdueCount = myIssues.filter(
    (i) => i.isOverdue && i.statusCategory.toLowerCase() !== "done"
  ).length;

  const cards = [
    {
      label: "Total Open Bugs",
      value: openCount,
      icon: <Bug className="w-4 h-4 text-blue-500" />,
      accent: "border-l-blue-500",
    },
    {
      label: "In Progress",
      value: inProgressCount,
      icon: <Clock className="w-4 h-4 text-indigo-500" />,
      accent: "border-l-indigo-500",
    },
    {
      label: "Critical / Highest",
      value: criticalCount,
      icon: <Flame className="w-4 h-4 text-red-500" />,
      accent: "border-l-red-500",
    },
    {
      label: "Resolved Bugs",
      value: resolvedCount,
      icon: <CheckCircle2 className="w-4 h-4 text-emerald-500" />,
      accent: "border-l-emerald-500",
    },
  ];

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Overview</h1>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
            {stats.lastPollAt
              ? `Last synced ${formatRelativeTime(stats.lastPollAt)}`
              : "Waiting for initial Jira sync"}
            {overdueCount > 0 ? ` • ${overdueCount} overdue` : ""}
          </p>
        </div>
      </div>

      {/* Onboarding CTA if not connected */}
      {!stats.isConnected && (
        <div className="rounded-xl border border-blue-200 dark:border-blue-500/30 bg-blue-50/70 dark:bg-blue-500/10 p-4 flex items-center justify-between gap-4">
          <div>
            <h2 className="text-sm font-semibold text-blue-900 dark:text-blue-200">
              Connect your Jira Cloud workspace
            </h2>
            <p className="text-xs text-blue-700 dark:text-blue-300 mt-0.5">
              Add your Jira base URL, email, and API token in Settings to start monitoring bugs in real time.
            </p>
          </div>
          <button
            onClick={onGoToSettings}
            className="shrink-0 inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 transition"
          >
            <Settings className="w-3.5 h-3.5" />
            Configure Jira
          </button>
        </div>
      )}

      {/* Error Banner */}
      {stats.lastError && (
        <div className="rounded-xl border border-red-200 dark:border-red-500/30 bg-red-50/80 dark:bg-red-500/10 p-3.5 flex items-start gap-2.5">
          <AlertTriangle className="w-4 h-4 text-red-500 shrink-0 mt-0.5" />
          <div className="text-xs text-red-700 dark:text-red-300">
            <span className="font-semibold">Sync Error: </span>
            {stats.lastError}
          </div>
        </div>
      )}

      {/* Metric Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        {cards.map((c) => (
          <div
            key={c.label}
            className={`rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] border-l-4 ${c.accent} p-4 shadow-xs`}
          >
            <div className="flex items-center justify-between">
              <span className="text-xs font-medium text-slate-500 dark:text-slate-400">
                {c.label}
              </span>
              {c.icon}
            </div>
            <div className="mt-2 text-2xl font-bold tracking-tight">
              {c.value}
            </div>
          </div>
        ))}
      </div>

      {/* Recently Updated Bugs */}
      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] shadow-xs overflow-hidden">
        <div className="px-4 py-3 border-b border-[var(--border-subtle)] flex items-center justify-between">
          <h2 className="text-sm font-semibold">
            My Bugs (Assigned or Reported)
          </h2>
          {myIssues.length > 0 && (
            <button
              onClick={onViewAllBugs}
              className="text-xs font-medium text-blue-600 dark:text-blue-400 hover:underline"
            >
              View all ({myIssues.length})
            </button>
          )}
        </div>

        {recentIssues.length === 0 ? (
          <div className="p-8 text-center text-xs text-slate-500 dark:text-slate-400">
            No bugs synced yet. Connect Jira and click Sync to fetch issues.
          </div>
        ) : (
          <div className="divide-y divide-[var(--border-subtle)]">
            {recentIssues.map((issue) => (
              <div
                key={issue.key}
                onClick={() => onSelectIssue(issue)}
                className="px-4 py-3 hover:bg-slate-50 dark:hover:bg-white/[0.03] cursor-pointer transition flex items-center justify-between gap-4"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2 flex-wrap">
                    <span className="text-xs font-mono font-semibold text-blue-600 dark:text-blue-400">
                      {issue.key}
                    </span>
                    <PriorityBadge priority={issue.priority} />
                    <StatusBadge status={issue.status} category={issue.statusCategory} />
                    {issue.isOverdue && (
                      <span className="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-amber-100 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
                        Overdue
                      </span>
                    )}
                  </div>
                  <p className="text-sm font-medium mt-1 truncate">
                    {issue.summary}
                  </p>
                  <div className="flex items-center gap-4 mt-1 text-[11px] text-slate-500 dark:text-slate-400">
                    <span className="inline-flex items-center gap-1">
                      <User className="w-3 h-3" />
                      {issue.assigneeName ?? "Unassigned"}
                    </span>
                    <span>Reporter: {issue.reporterName ?? "—"}</span>
                    {issue.commentCount > 0 && (
                      <span className="inline-flex items-center gap-1">
                        <MessageSquare className="w-3 h-3" />
                        {issue.commentCount}
                      </span>
                    )}
                    <span>Updated {formatRelativeTime(issue.updatedAt)}</span>
                  </div>
                </div>
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onOpenExternal(issue.url);
                  }}
                  title="Open in Jira"
                  className="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-white/10"
                >
                  <ExternalLink className="w-4 h-4" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

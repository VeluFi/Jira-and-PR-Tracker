"use client";

import React, { useMemo, useState } from "react";
import { ExternalLink, MessageSquare, Search, User } from "lucide-react";
import type { BugIssue, IssueFilterState } from "@/lib/types";
import { filterIssues, filterMyTickets, formatRelativeTime } from "@/lib/filters";
import { PriorityBadge, StatusBadge } from "./Dashboard";

interface IssueListProps {
  issues: BugIssue[];
  onSelectIssue: (issue: BugIssue) => void;
  onOpenExternal: (url: string) => void;
}

export function IssueList({
  issues,
  onSelectIssue,
  onOpenExternal,
}: IssueListProps) {
  const [filter, setFilter] = useState<IssueFilterState>({
    search: "",
    priority: "all",
    statusCategory: "all",
    onlyMine: false,
    onlyOverdue: false,
  });

  const myIssues = useMemo(() => filterMyTickets(issues), [issues]);
  const filtered = useMemo(() => filterIssues(myIssues, filter), [myIssues, filter]);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">My Tracked Bugs</h1>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
            Showing {filtered.length} of {myIssues.length} of your synced issues
          </p>
        </div>
      </div>

      {/* Filter Bar */}
      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-3 flex flex-wrap items-center gap-3">
        <div className="relative flex-1 min-w-[200px]">
          <Search className="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            value={filter.search}
            onChange={(e) => setFilter((f) => ({ ...f, search: e.target.value }))}
            placeholder="Search key, summary, assignee, reporter..."
            className="w-full pl-9 pr-3 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
          />
        </div>

        <select
          value={filter.priority}
          onChange={(e) =>
            setFilter((f) => ({
              ...f,
              priority: e.target.value as IssueFilterState["priority"],
            }))
          }
          className="px-2.5 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
        >
          <option value="all">All Priorities</option>
          <option value="critical">Critical / Highest</option>
          <option value="high">High</option>
          <option value="medium">Medium</option>
          <option value="low">Low</option>
        </select>

        <select
          value={filter.statusCategory}
          onChange={(e) =>
            setFilter((f) => ({
              ...f,
              statusCategory: e.target.value as IssueFilterState["statusCategory"],
            }))
          }
          className="px-2.5 py-1.5 text-xs rounded-lg bg-[var(--bg-subtle)] border border-transparent focus:border-blue-500 focus:outline-none"
        >
          <option value="all">All Statuses</option>
          <option value="new">To Do / Open</option>
          <option value="indeterminate">In Progress</option>
          <option value="done">Resolved / Done</option>
        </select>

        <label className="inline-flex items-center gap-1.5 text-xs cursor-pointer select-none">
          <input
            type="checkbox"
            checked={filter.onlyMine}
            onChange={(e) =>
              setFilter((f) => ({ ...f, onlyMine: e.target.checked }))
            }
            className="rounded border-slate-300 text-blue-600"
          />
          Assigned to me
        </label>

        <label className="inline-flex items-center gap-1.5 text-xs cursor-pointer select-none">
          <input
            type="checkbox"
            checked={filter.onlyOverdue}
            onChange={(e) =>
              setFilter((f) => ({ ...f, onlyOverdue: e.target.checked }))
            }
            className="rounded border-slate-300 text-blue-600"
          />
          Overdue
        </label>
      </div>

      {/* Issue Cards */}
      <div className="space-y-2">
        {filtered.length === 0 ? (
          <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-10 text-center text-xs text-slate-500 dark:text-slate-400">
            No bugs match your current filters.
          </div>
        ) : (
          filtered.map((issue) => (
            <div
              key={issue.key}
              onClick={() => onSelectIssue(issue)}
              className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] p-3.5 hover:border-blue-500/40 cursor-pointer transition flex items-center justify-between gap-4"
            >
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-2 flex-wrap">
                  <span className="text-xs font-mono font-semibold text-blue-600 dark:text-blue-400">
                    {issue.key}
                  </span>
                  <PriorityBadge priority={issue.priority} />
                  <StatusBadge status={issue.status} category={issue.statusCategory} />
                  {issue.isAssignedToMe && (
                    <span className="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-indigo-100 text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300">
                      Mine
                    </span>
                  )}
                  {issue.isOverdue && (
                    <span className="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-amber-100 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
                      Overdue
                    </span>
                  )}
                </div>
                <p className="text-sm font-medium mt-1 truncate">
                  {issue.summary}
                </p>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-1 mt-1.5 text-[11px] text-slate-500 dark:text-slate-400">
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
                className="p-2 rounded-lg text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-white/10"
              >
                <ExternalLink className="w-4 h-4" />
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}

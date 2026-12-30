"use client";

import React from "react";
import { ExternalLink, X } from "lucide-react";
import type { BugIssue } from "@/lib/types";
import { PriorityBadge, StatusBadge } from "./Dashboard";

interface IssueDetailModalProps {
  issue: BugIssue | null;
  onClose: () => void;
  onOpenExternal: (url: string) => void;
}

export function IssueDetailModal({
  issue,
  onClose,
  onOpenExternal,
}: IssueDetailModalProps) {
  if (!issue) return null;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/40 backdrop-blur-xs flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-lg rounded-2xl bg-[var(--bg-card)] border border-[var(--border-subtle)] shadow-2xl overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-5 py-4 border-b border-[var(--border-subtle)] flex items-center justify-between">
          <div className="flex items-center gap-2">
            <span className="text-xs font-mono font-semibold text-blue-600 dark:text-blue-400">
              {issue.key}
            </span>
            <PriorityBadge priority={issue.priority} />
            <StatusBadge status={issue.status} category={issue.statusCategory} />
          </div>
          <button
            onClick={onClose}
            className="p-1 rounded-lg text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-5 space-y-4">
          <h3 className="text-base font-semibold leading-snug">
            {issue.summary}
          </h3>

          <div className="grid grid-cols-2 gap-3 text-xs bg-[var(--bg-subtle)] rounded-xl p-3.5">
            <div>
              <span className="text-slate-500 dark:text-slate-400">Assignee</span>
              <p className="font-medium mt-0.5">
                {issue.assigneeName ?? "Unassigned"}
              </p>
            </div>
            <div>
              <span className="text-slate-500 dark:text-slate-400">Reporter</span>
              <p className="font-medium mt-0.5">{issue.reporterName ?? "—"}</p>
            </div>
            <div>
              <span className="text-slate-500 dark:text-slate-400">Project</span>
              <p className="font-medium mt-0.5">{issue.projectKey}</p>
            </div>
            <div>
              <span className="text-slate-500 dark:text-slate-400">Due Date</span>
              <p className="font-medium mt-0.5">{issue.dueDate ?? "None"}</p>
            </div>
            <div>
              <span className="text-slate-500 dark:text-slate-400">Created</span>
              <p className="font-medium mt-0.5">
                {new Date(issue.createdAt).toLocaleString()}
              </p>
            </div>
            <div>
              <span className="text-slate-500 dark:text-slate-400">Updated</span>
              <p className="font-medium mt-0.5">
                {new Date(issue.updatedAt).toLocaleString()}
              </p>
            </div>
          </div>

          {issue.commentCount > 0 && (
            <div className="text-xs rounded-xl border border-[var(--border-subtle)] p-3">
              <span className="font-semibold">
                {issue.commentCount} Comment{issue.commentCount === 1 ? "" : "s"}
              </span>
              {issue.lastCommentAuthor && (
                <p className="text-slate-500 dark:text-slate-400 mt-1">
                  Latest comment by {issue.lastCommentAuthor}
                  {issue.lastCommentAt
                    ? ` on ${new Date(issue.lastCommentAt).toLocaleString()}`
                    : ""}
                </p>
              )}
            </div>
          )}
        </div>

        <div className="px-5 py-3 border-t border-[var(--border-subtle)] flex justify-end gap-2">
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-white/10"
          >
            Close
          </button>
          <button
            onClick={() => onOpenExternal(issue.url)}
            className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-xs font-semibold bg-blue-600 text-white hover:bg-blue-700 transition"
          >
            <ExternalLink className="w-3.5 h-3.5" />
            Open in Jira
          </button>
        </div>
      </div>
    </div>
  );
}

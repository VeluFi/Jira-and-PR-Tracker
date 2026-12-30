"use client";

import React from "react";
import { Bell, Check, CheckCheck } from "lucide-react";
import type { NotificationCategory, NotificationEvent } from "@/lib/types";
import { formatRelativeTime } from "@/lib/filters";

interface NotificationsViewProps {
  notifications: NotificationEvent[];
  onMarkRead: (id: number) => void;
  onMarkAllRead: () => void;
}

const CATEGORY_LABELS: Record<NotificationCategory, { label: string; cls: string }> = {
  new_bug_assigned: {
    label: "Assigned",
    cls: "bg-indigo-100 text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300",
  },
  mentioned_in_ticket: {
    label: "Mentioned",
    cls: "bg-amber-100 text-amber-700 dark:bg-amber-500/20 dark:text-amber-300",
  },
  critical_bug_created: {
    label: "Critical",
    cls: "bg-red-100 text-red-700 dark:bg-red-500/20 dark:text-red-300",
  },
  bug_priority_changed: {
    label: "Priority",
    cls: "bg-orange-100 text-orange-700 dark:bg-orange-500/20 dark:text-orange-300",
  },
  bug_status_changed: {
    label: "Status",
    cls: "bg-blue-100 text-blue-700 dark:bg-blue-500/20 dark:text-blue-300",
  },
  new_comment_received: {
    label: "Comment",
    cls: "bg-purple-100 text-purple-700 dark:bg-purple-500/20 dark:text-purple-300",
  },
  bug_resolved: {
    label: "Resolved",
    cls: "bg-emerald-100 text-emerald-700 dark:bg-emerald-500/20 dark:text-emerald-300",
  },
};

export function NotificationsView({
  notifications,
  onMarkRead,
  onMarkAllRead,
}: NotificationsViewProps) {
  const unreadCount = notifications.filter((n) => !n.isRead).length;

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Notifications</h1>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
            {unreadCount} unread alert{unreadCount === 1 ? "" : "s"}
          </p>
        </div>

        {unreadCount > 0 && (
          <button
            onClick={onMarkAllRead}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-[var(--bg-card)] border border-[var(--border-subtle)] hover:bg-slate-50 dark:hover:bg-white/5 transition"
          >
            <CheckCheck className="w-3.5 h-3.5 text-blue-500" />
            Mark All Read
          </button>
        )}
      </div>

      <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border-subtle)] overflow-hidden divide-y divide-[var(--border-subtle)]">
        {notifications.length === 0 ? (
          <div className="p-10 text-center space-y-2">
            <Bell className="w-6 h-6 text-slate-400 mx-auto" />
            <p className="text-xs text-slate-500 dark:text-slate-400">
              No notifications yet. Changes detected during polling will appear here.
            </p>
          </div>
        ) : (
          notifications.map((n) => {
            const meta = CATEGORY_LABELS[n.category] ?? {
              label: n.category,
              cls: "bg-slate-100 text-slate-700",
            };
            return (
              <div
                key={n.id}
                className={`px-4 py-3 flex items-start justify-between gap-4 transition ${
                  n.isRead ? "opacity-65" : "bg-blue-50/40 dark:bg-blue-500/[0.04]"
                }`}
              >
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    {!n.isRead && (
                      <span className="w-2 h-2 rounded-full bg-blue-600 shrink-0" />
                    )}
                    <span className={`px-2 py-0.5 rounded text-[10px] font-semibold ${meta.cls}`}>
                      {meta.label}
                    </span>
                    <span className="text-xs font-mono font-semibold text-blue-600 dark:text-blue-400">
                      {n.issueKey}
                    </span>
                    <span className="text-[11px] text-slate-400">
                      {formatRelativeTime(n.createdAt)}
                    </span>
                  </div>
                  <p className="text-sm font-medium mt-1">{n.title}</p>
                  <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                    {n.body}
                  </p>
                </div>

                {!n.isRead && (
                  <button
                    onClick={() => onMarkRead(n.id)}
                    title="Mark as read"
                    className="p-1.5 rounded-lg text-slate-400 hover:text-blue-600 hover:bg-blue-50 dark:hover:bg-white/10"
                  >
                    <Check className="w-4 h-4" />
                  </button>
                )}
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}

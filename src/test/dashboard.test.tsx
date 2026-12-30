import React from "react";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Dashboard } from "@/components/Dashboard";
import type { BugIssue, DashboardStats } from "@/lib/types";

describe("Dashboard", () => {
  it("renders metrics and recent bug cards", () => {
    const stats: DashboardStats = {
      totalOpen: 4,
      inProgress: 2,
      critical: 1,
      resolved: 3,
      overdue: 1,
      unreadNotifications: 2,
      lastPollAt: "2026-12-22T10:00:00Z",
      lastError: null,
      isPaused: false,
      isConnected: true,
    };

    const issues: BugIssue[] = [
      {
        key: "CORE-42",
        id: "42",
        summary: "Memory leak in background sync",
        priority: "Critical",
        status: "In Progress",
        statusCategory: "indeterminate",
        assigneeName: "Vel",
        assigneeAccountId: "me",
        reporterName: "QA Team",
        createdAt: "2026-12-20T10:00:00Z",
        updatedAt: "2026-12-22T10:00:00Z",
        dueDate: null,
        commentCount: 2,
        projectKey: "CORE",
        url: "https://example.atlassian.net/browse/CORE-42",
        isOverdue: false,
        isAssignedToMe: true,
        isReportedByMe: false,
        isMentionedToMe: false,
        isCritical: true,
      },
      {
        key: "CORE-99",
        id: "99",
        summary: "Unrelated ticket by another user",
        priority: "Medium",
        status: "Open",
        statusCategory: "new",
        assigneeName: "Other",
        assigneeAccountId: "other-1",
        reporterName: "Other",
        createdAt: "2026-12-20T10:00:00Z",
        updatedAt: "2026-12-22T10:00:00Z",
        dueDate: null,
        commentCount: 0,
        projectKey: "CORE",
        url: "https://example.atlassian.net/browse/CORE-99",
        isOverdue: false,
        isAssignedToMe: false,
        isReportedByMe: false,
        isMentionedToMe: false,
        isCritical: false,
      },
    ];

    render(
      <Dashboard
        stats={stats}
        issues={issues}
        onSelectIssue={vi.fn()}
        onOpenExternal={vi.fn()}
        onGoToSettings={vi.fn()}
        onViewAllBugs={vi.fn()}
      />
    );

    expect(screen.getByText("Total Open Bugs")).toBeInTheDocument();
    expect(screen.getByText("CORE-42")).toBeInTheDocument();
    expect(screen.getByText("Memory leak in background sync")).toBeInTheDocument();
    expect(screen.queryByText("CORE-99")).not.toBeInTheDocument();
  });
});

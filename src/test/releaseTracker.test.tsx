import React from "react";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ReleaseTrackerView } from "@/components/ReleaseTrackerView";
import type { GitHubConnectionStatus, ReleaseTrackerReport } from "@/lib/types";

describe("ReleaseTrackerView", () => {
  it("renders branch promotion cards and filters by user", () => {
    const status: GitHubConnectionStatus = {
      owner: "vivegam",
      repo: "chola-ai",
      baseBranch: "stage-v2",
      headBranch: "develop-v2",
      hasToken: true,
      isConnected: true,
    };

    const report: ReleaseTrackerReport = {
      owner: "vivegam",
      repo: "chola-ai",
      baseBranch: "stage-v2",
      headBranch: "develop-v2",
      aheadBy: 2,
      behindBy: 0,
      pendingCount: 1,
      promotedCount: 1,
      driftCount: 0,
      syncedAt: "2026-12-29T11:00:00Z",
      items: [
        {
          issueKey: "CHOL-142",
          summary: "Fix inference timeout",
          jiraStatus: "In Progress",
          assigneeName: "Vel",
          inDevelop: true,
          inStage: false,
          promotionState: "pending",
          driftReason: null,
          commitSha: "a1b2c3d",
          commitMessage: "fix(CHOL-142): inference timeout",
          commitAuthor: "Vel",
          commitDate: "2026-12-29T10:00:00Z",
          commitUrl: "https://github.com/vivegam/chola-ai/commit/a1b2c3d",
        },
        {
          issueKey: "CHOL-140",
          summary: "Auth token refresh",
          jiraStatus: "Done",
          assigneeName: "Alice",
          inDevelop: true,
          inStage: true,
          promotionState: "promoted",
          driftReason: null,
          commitSha: "e4f5g6h",
          commitMessage: "fix(CHOL-140): token refresh",
          commitAuthor: "Alice",
          commitDate: "2026-12-28T10:00:00Z",
          commitUrl: "https://github.com/vivegam/chola-ai/commit/e4f5g6h",
        },
      ],
    };

    render(
      <ReleaseTrackerView
        status={status}
        report={report}
        currentUserName="Vel"
        isLoading={false}
        error={null}
        onSaveConfig={vi.fn()}
        onDisconnect={vi.fn()}
        onRefresh={vi.fn()}
        onOpenExternal={vi.fn()}
      />
    );

    expect(screen.getByText("CHOL-142")).toBeInTheDocument();
    expect(screen.getByText("Only in develop-v2")).toBeInTheDocument();
    expect(screen.getByText("CHOL-140")).toBeInTheDocument();
    expect(screen.getByText("In stage-v2")).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText("Filter by user"), {
      target: { value: "Alice" },
    });
    expect(screen.queryByText("CHOL-142")).not.toBeInTheDocument();
    expect(screen.getByText("CHOL-140")).toBeInTheDocument();
  });
});

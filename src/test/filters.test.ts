import { describe, expect, it } from "vitest";
import { filterIssues, filterMyTickets } from "@/lib/filters";
import type { BugIssue, IssueFilterState } from "@/lib/types";

const sampleIssues: BugIssue[] = [
  {
    key: "ENG-101",
    id: "1",
    summary: "Crash when uploading avatar",
    priority: "Critical",
    status: "In Progress",
    statusCategory: "indeterminate",
    assigneeName: "Alice",
    assigneeAccountId: "a1",
    reporterName: "QA",
    createdAt: "2026-12-20T10:00:00Z",
    updatedAt: "2026-12-22T10:00:00Z",
    dueDate: "2026-12-10",
    commentCount: 3,
    projectKey: "ENG",
    url: "https://example.atlassian.net/browse/ENG-101",
    isOverdue: true,
    isAssignedToMe: true,
    isReportedByMe: false,
    isMentionedToMe: false,
    isCritical: true,
  },
  {
    key: "ENG-102",
    id: "2",
    summary: "Alignment glitch on footer",
    priority: "Low",
    status: "Done",
    statusCategory: "done",
    assigneeName: "Bob",
    assigneeAccountId: "b1",
    reporterName: "PM",
    createdAt: "2026-12-19T10:00:00Z",
    updatedAt: "2026-12-21T10:00:00Z",
    dueDate: null,
    commentCount: 0,
    projectKey: "ENG",
    url: "https://example.atlassian.net/browse/ENG-102",
    isOverdue: false,
    isAssignedToMe: false,
    isReportedByMe: true,
    isMentionedToMe: false,
    isCritical: false,
  },
];

const baseFilter: IssueFilterState = {
  search: "",
  priority: "all",
  statusCategory: "all",
  onlyMine: false,
  onlyOverdue: false,
};

describe("filterIssues", () => {
  it("filters by search query across key and summary", () => {
    const res = filterIssues(sampleIssues, { ...baseFilter, search: "avatar" });
    expect(res).toHaveLength(1);
    expect(res[0].key).toBe("ENG-101");
  });

  it("filters by critical priority, mine, and overdue", () => {
    const res = filterIssues(sampleIssues, {
      ...baseFilter,
      priority: "critical",
      onlyMine: true,
      onlyOverdue: true,
    });
    expect(res).toHaveLength(1);
    expect(res[0].key).toBe("ENG-101");
  });

  it("filters by status category", () => {
    const res = filterIssues(sampleIssues, {
      ...baseFilter,
      statusCategory: "done",
    });
    expect(res).toHaveLength(1);
    expect(res[0].key).toBe("ENG-102");
  });

  it("filterMyTickets keeps only assigned or reported tickets", () => {
    const otherBug: BugIssue = {
      ...sampleIssues[1],
      key: "ENG-103",
      isAssignedToMe: false,
      isReportedByMe: false,
    };
    const res = filterMyTickets([...sampleIssues, otherBug]);
    expect(res.map((i) => i.key)).toEqual(["ENG-101", "ENG-102"]);
  });
});

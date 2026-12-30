import type { BugIssue, IssueFilterState } from "./types";

export function filterMyTickets(issues: BugIssue[]): BugIssue[] {
  return issues.filter(
    (issue) =>
      issue.isAssignedToMe || issue.isReportedByMe || issue.isMentionedToMe
  );
}

export function filterIssues(issues: BugIssue[], filter: IssueFilterState): BugIssue[] {
  const q = filter.search.trim().toLowerCase();

  return issues.filter((issue) => {
    if (filter.onlyMine && !issue.isAssignedToMe) {
      return false;
    }
    if (filter.onlyOverdue && !issue.isOverdue) {
      return false;
    }
    if (filter.statusCategory !== "all") {
      if (issue.statusCategory.toLowerCase() !== filter.statusCategory) {
        return false;
      }
    }
    if (filter.priority !== "all") {
      const p = issue.priority.toLowerCase();
      if (filter.priority === "critical") {
        if (!issue.isCritical && p !== "critical" && p !== "highest") return false;
      } else if (p !== filter.priority) {
        return false;
      }
    }
    if (q) {
      const hay = [
        issue.key,
        issue.summary,
        issue.assigneeName ?? "",
        issue.reporterName ?? "",
        issue.status,
        issue.projectKey,
      ]
        .join(" ")
        .toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });
}

export function formatRelativeTime(iso?: string | null): string {
  if (!iso) return "—";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  const diffSec = Math.floor((Date.now() - date.getTime()) / 1000);
  if (diffSec < 60) return "Just now";
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `${diffHr}h ago`;
  const diffDays = Math.floor(diffHr / 24);
  if (diffDays < 7) return `${diffDays}d ago`;
  return date.toLocaleDateString(undefined, { month: "short", day: "numeric" });
}

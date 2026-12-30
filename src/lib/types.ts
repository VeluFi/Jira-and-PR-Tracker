export type NotificationCategory =
  | "new_bug_assigned"
  | "mentioned_in_ticket"
  | "critical_bug_created"
  | "bug_priority_changed"
  | "bug_status_changed"
  | "new_comment_received"
  | "bug_resolved";

export interface NotificationPreferences {
  newBugAssigned: boolean;
  mentionedInTicket: boolean;
  criticalBugCreated: boolean;
  bugPriorityChanged: boolean;
  bugStatusChanged: boolean;
  newCommentReceived: boolean;
  bugResolved: boolean;
}

export interface AppSettings {
  selectedProjects: string[];
  customJql: string;
  pollIntervalSeconds: number;
  reminderEnabled: boolean;
  reminderIntervalMinutes: number;
  launchAtStartup: boolean;
  isPaused: boolean;
  theme: "system" | "light" | "dark";
  notifications: NotificationPreferences;
}

export interface JiraConnectionStatus {
  baseUrl: string;
  email: string;
  accountId: string;
  displayName: string;
  hasToken: boolean;
  isConnected: boolean;
}

export interface ConnectionTestResult {
  success: boolean;
  displayName?: string | null;
  accountId?: string | null;
  email?: string | null;
  error?: string | null;
}

export interface JiraProject {
  id: string;
  key: string;
  name: string;
}

export interface BugIssue {
  key: string;
  id: string;
  summary: string;
  priority: string;
  status: string;
  statusCategory: string;
  assigneeName?: string | null;
  assigneeAccountId?: string | null;
  reporterName?: string | null;
  reporterAccountId?: string | null;
  createdAt: string;
  updatedAt: string;
  dueDate?: string | null;
  commentCount: number;
  lastCommentAuthor?: string | null;
  lastCommentAt?: string | null;
  projectKey: string;
  url: string;
  isOverdue: boolean;
  isAssignedToMe: boolean;
  isReportedByMe: boolean;
  isMentionedToMe: boolean;
  isCritical: boolean;
}

export interface AlertPopupPayload {
  title: string;
  body: string;
  issueUrl?: string | null;
}

export interface GitHubConnectionStatus {
  owner: string;
  repo: string;
  baseBranch: string;
  headBranch: string;
  hasToken: boolean;
  isConnected: boolean;
}

export interface ReleaseTicketItem {
  issueKey: string;
  summary?: string | null;
  jiraStatus?: string | null;
  assigneeName?: string | null;
  inDevelop: boolean;
  inStage: boolean;
  promotionState: "pending" | "promoted" | "drift";
  driftReason?: string | null;
  commitSha: string;
  commitMessage: string;
  commitAuthor: string;
  commitDate: string;
  commitUrl: string;
}

export interface ReleaseTrackerReport {
  owner: string;
  repo: string;
  baseBranch: string;
  headBranch: string;
  aheadBy: number;
  behindBy: number;
  pendingCount: number;
  promotedCount: number;
  driftCount: number;
  items: ReleaseTicketItem[];
  syncedAt: string;
}

export interface NotificationEvent {
  id: number;
  issueKey: string;
  category: NotificationCategory;
  title: string;
  body: string;
  stateHash: string;
  createdAt: string;
  isRead: boolean;
}

export interface DashboardStats {
  totalOpen: number;
  inProgress: number;
  critical: number;
  resolved: number;
  overdue: number;
  unreadNotifications: number;
  lastPollAt?: string | null;
  lastError?: string | null;
  isPaused: boolean;
  isConnected: boolean;
}

export interface PollSummary {
  fetchedCount: number;
  newNotifications: number;
  polledAt: string;
}

export type NavTab = "dashboard" | "bugs" | "releases" | "settings";

export interface IssueFilterState {
  search: string;
  priority: "all" | "critical" | "high" | "medium" | "low";
  statusCategory: "all" | "new" | "indeterminate" | "done";
  onlyMine: boolean;
  onlyOverdue: boolean;
}

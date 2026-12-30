"use client";

import React from "react";
import {
  Bug,
  GitBranch,
  LayoutDashboard,
  Pause,
  Play,
  RefreshCw,
  Settings,
  Sun,
  Moon,
  Monitor,
  Wifi,
  WifiOff,
} from "lucide-react";
import type { DashboardStats, NavTab } from "@/lib/types";

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  stats: DashboardStats;
  isSyncing: boolean;
  onSyncNow: () => void;
  onTogglePause: () => void;
  theme: "system" | "light" | "dark";
  onChangeTheme: (theme: "system" | "light" | "dark") => void;
}

export function Sidebar({
  activeTab,
  onSelectTab,
  stats,
  isSyncing,
  onSyncNow,
  onTogglePause,
  theme,
  onChangeTheme,
}: SidebarProps) {
  const navItems: Array<{
    id: NavTab;
    label: string;
    icon: React.ReactNode;
    badge?: number;
  }> = [
    {
      id: "dashboard",
      label: "Dashboard",
      icon: <LayoutDashboard className="w-4 h-4" />,
    },
    {
      id: "bugs",
      label: "All Bugs",
      icon: <Bug className="w-4 h-4" />,
      badge: stats.totalOpen > 0 ? stats.totalOpen : undefined,
    },
    {
      id: "releases",
      label: "Release Tracker",
      icon: <GitBranch className="w-4 h-4" />,
    },
    {
      id: "settings",
      label: "Settings",
      icon: <Settings className="w-4 h-4" />,
    },
  ];

  return (
    <aside className="w-60 shrink-0 border-r border-slate-200/80 dark:border-white/10 bg-[var(--bg-sidebar)] backdrop-blur-xl flex flex-col select-none">
      {/* Top macOS traffic-light spacer + drag area */}
      <div className="h-11 titlebar-drag flex items-center px-4 pt-2">
        <div className="pl-16 flex items-center gap-2 titlebar-no-drag">
          <span className="text-xs font-semibold tracking-tight text-slate-700 dark:text-slate-200">
            Jira Bug Watcher
          </span>
        </div>
      </div>

      {/* Connection Status Pill */}
      <div className="px-3 py-2">
        <div className="flex items-center justify-between px-3 py-2 rounded-lg bg-white/70 dark:bg-white/5 border border-slate-200/70 dark:border-white/10">
          <div className="flex items-center gap-2 min-w-0">
            {stats.isConnected ? (
              <Wifi className="w-3.5 h-3.5 text-emerald-500 shrink-0" />
            ) : (
              <WifiOff className="w-3.5 h-3.5 text-amber-500 shrink-0" />
            )}
            <span className="text-xs font-medium truncate text-slate-700 dark:text-slate-200">
              {stats.isConnected
                ? stats.isPaused
                  ? "Paused"
                  : "Monitoring"
                : "Not Connected"}
            </span>
          </div>
          {stats.isConnected && (
            <span
              className={`w-2 h-2 rounded-full ${
                stats.isPaused
                  ? "bg-amber-400"
                  : "bg-emerald-500 animate-pulse"
              }`}
            />
          )}
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex-1 px-3 py-2 space-y-1">
        {navItems.map((item) => {
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              onClick={() => onSelectTab(item.id)}
              className={`w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm font-medium transition-colors ${
                active
                  ? "bg-blue-600 text-white shadow-sm"
                  : "text-slate-600 dark:text-slate-300 hover:bg-slate-200/60 dark:hover:bg-white/5"
              }`}
            >
              <span className="flex items-center gap-2.5">
                {item.icon}
                {item.label}
              </span>
              {item.badge !== undefined && (
                <span
                  className={`text-[11px] font-semibold px-1.5 py-0.5 rounded-full ${
                    active
                      ? "bg-white/20 text-white"
                      : "bg-slate-200 dark:bg-white/10 text-slate-700 dark:text-slate-300"
                  }`}
                >
                  {item.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      {/* Quick Actions */}
      <div className="p-3 border-t border-slate-200/80 dark:border-white/10 space-y-2">
        <div className="grid grid-cols-2 gap-2">
          <button
            onClick={onSyncNow}
            disabled={!stats.isConnected || isSyncing}
            className="flex items-center justify-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-white dark:bg-white/5 border border-slate-200 dark:border-white/10 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-white/10 disabled:opacity-40 transition"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${isSyncing ? "animate-spin" : ""}`} />
            Sync
          </button>
          <button
            onClick={onTogglePause}
            disabled={!stats.isConnected}
            className="flex items-center justify-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-white dark:bg-white/5 border border-slate-200 dark:border-white/10 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-white/10 disabled:opacity-40 transition"
          >
            {stats.isPaused ? (
              <>
                <Play className="w-3.5 h-3.5 text-emerald-500" />
                Resume
              </>
            ) : (
              <>
                <Pause className="w-3.5 h-3.5 text-amber-500" />
                Pause
              </>
            )}
          </button>
        </div>

        {/* Theme switcher */}
        <div className="flex items-center justify-between px-2 py-1 rounded-lg bg-slate-200/50 dark:bg-white/5">
          <span className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
            Theme
          </span>
          <div className="flex items-center gap-1">
            {(
              [
                { id: "light", icon: <Sun className="w-3.5 h-3.5" />, label: "Light" },
                { id: "dark", icon: <Moon className="w-3.5 h-3.5" />, label: "Dark" },
                { id: "system", icon: <Monitor className="w-3.5 h-3.5" />, label: "System" },
              ] as const
            ).map((t) => (
              <button
                key={t.id}
                onClick={() => onChangeTheme(t.id)}
                title={t.label}
                className={`p-1 rounded-md transition ${
                  theme === t.id
                    ? "bg-white dark:bg-slate-700 text-blue-600 dark:text-blue-400 shadow-xs"
                    : "text-slate-500 hover:text-slate-800 dark:hover:text-slate-200"
                }`}
              >
                {t.icon}
              </button>
            ))}
          </div>
        </div>
      </div>
    </aside>
  );
}

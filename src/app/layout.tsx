import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Jira Bug Watcher",
  description: "Lightweight macOS menu-bar Jira bug monitor",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body className="antialiased overflow-hidden">{children}</body>
    </html>
  );
}

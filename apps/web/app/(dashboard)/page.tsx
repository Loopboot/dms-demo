"use client"

import { useSessionStore } from "@/lib/stores/session"
import { AccountApprovalList } from "@/components/account-approval-list"

export default function DashboardPage() {
  const user = useSessionStore((s) => s.user)
  const token = useSessionStore((s) => s.token)

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold tracking-tight">Dashboard</h2>
        <p className="text-muted-foreground">
          Welcome back, {user?.name}. Manage your documents from the sidebar.
        </p>
      </div>

      {user?.role === "admin" && token ? (
        <AccountApprovalList token={token} />
      ) : null}
    </div>
  )
}

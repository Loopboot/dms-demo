"use client"

import { useEffect, useState, useCallback } from "react"
import { useRouter } from "next/navigation"
import { formatDistanceToNow } from "date-fns"
import { RefreshCwIcon } from "lucide-react"

import { Button } from "@workspace/ui/components/button"
import { Skeleton } from "@workspace/ui/components/skeleton"

import {
  ApiError,
  type User,
  clearAccessToken,
  listUsers,
  setUserActivation,
} from "@/lib/api"
import { useSessionStore } from "@/lib/stores/session"

function UserRow({
  user,
  onToggle,
}: {
  user: User
  onToggle: (id: number, active: boolean) => void
}) {
  return (
    <div className="flex items-center gap-4 rounded-md border px-4 py-3">
      <div className="flex-1 min-w-0">
        <p className="text-sm font-medium truncate">{user.name}</p>
        <p className="text-xs text-muted-foreground">{user.email}</p>
      </div>
      <div className="text-right shrink-0">
        <p className="text-xs text-muted-foreground">
          {formatDistanceToNow(new Date(user.created_at), { addSuffix: true })}
        </p>
        <span
          className={`inline-block mt-0.5 rounded-full px-2 py-0.5 text-[10px] font-medium ${
            user.status === "active"
              ? "bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400"
              : "bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400"
          }`}
        >
          {user.status}
        </span>
      </div>
      <Button
        variant={user.status === "active" ? "outline" : "default"}
        size="sm"
        onClick={() => onToggle(user.id, user.status !== "active")}
      >
        {user.status === "active" ? "Deactivate" : "Activate"}
      </Button>
    </div>
  )
}

export default function UsersPage() {
  const token = useSessionStore((s) => s.token)!
  const router = useRouter()
  const [users, setUsers] = useState<User[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchUsers = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const list = await listUsers(token)
      setUsers(list)
    } catch (caught) {
      if (caught instanceof ApiError && caught.status === 401) {
        clearAccessToken()
        router.replace("/login")
        return
      }
      setError(
        caught instanceof ApiError ? caught.message : "Failed to load users."
      )
    } finally {
      setLoading(false)
    }
  }, [token, router])

  useEffect(() => {
    fetchUsers()
  }, [fetchUsers])

  async function handleToggle(id: number, active: boolean) {
    try {
      const updated = await setUserActivation(token, id, active)
      setUsers((prev) => prev.map((u) => (u.id === id ? updated : u)))
    } catch {
      // silently fail, user can retry
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold tracking-tight">Users</h2>
          <p className="text-muted-foreground">
            Manage user accounts and activation status.
          </p>
        </div>
        <Button variant="outline" size="sm" onClick={fetchUsers}>
          <RefreshCwIcon className="size-3.5 mr-1.5" />
          Refresh
        </Button>
      </div>

      {loading ? (
        <div className="space-y-2">
          {Array.from({ length: 3 }).map((_, i) => (
            <div key={i} className="flex items-center gap-4 rounded-md border px-4 py-3">
              <div className="flex-1 space-y-1.5">
                <Skeleton className="h-4 w-32" />
                <Skeleton className="h-3 w-48" />
              </div>
              <Skeleton className="h-4 w-14 rounded-full" />
              <Skeleton className="h-8 w-20 rounded-md" />
            </div>
          ))}
        </div>
      ) : error ? (
        <div className="rounded-md border p-8 text-center">
          <p className="text-sm text-destructive">{error}</p>
          <Button variant="outline" size="sm" className="mt-3" onClick={fetchUsers}>
            Retry
          </Button>
        </div>
      ) : (
        <div className="space-y-2">
          {users.map((user) => (
            <UserRow key={user.id} user={user} onToggle={handleToggle} />
          ))}
        </div>
      )}
    </div>
  )
}

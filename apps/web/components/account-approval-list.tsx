"use client"

import { useCallback, useEffect, useState } from "react"
import { CheckIcon, RefreshCwIcon, UsersIcon } from "lucide-react"

import { Button } from "@workspace/ui/components/button"

import { ApiError, listUsers, setUserActivation, type User } from "@/lib/api"

type AccountApprovalListProps = {
  token: string
}

export function AccountApprovalList({ token }: AccountApprovalListProps) {
  const [users, setUsers] = useState<User[]>([])
  const [error, setError] = useState<string | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [activatingId, setActivatingId] = useState<number | null>(null)

  const loadPendingUsers = useCallback(async () => {
    setError(null)
    setIsLoading(true)
    try {
      setUsers(await listUsers(token, "pending"))
    } catch (caught) {
      setError(
        caught instanceof ApiError
          ? caught.message
          : "Unable to load pending accounts."
      )
    } finally {
      setIsLoading(false)
    }
  }, [token])

  useEffect(() => {
    let isCurrent = true

    listUsers(token, "pending")
      .then((pendingUsers) => {
        if (isCurrent) setUsers(pendingUsers)
      })
      .catch((caught: unknown) => {
        if (!isCurrent) return
        setError(
          caught instanceof ApiError
            ? caught.message
            : "Unable to load pending accounts."
        )
      })
      .finally(() => {
        if (isCurrent) setIsLoading(false)
      })

    return () => {
      isCurrent = false
    }
  }, [token])

  async function activateUser(user: User) {
    setError(null)
    setActivatingId(user.id)
    try {
      await setUserActivation(token, user.id, true)
      setUsers((current) => current.filter((item) => item.id !== user.id))
    } catch (caught) {
      setError(
        caught instanceof ApiError
          ? caught.message
          : `Unable to activate ${user.name}.`
      )
    } finally {
      setActivatingId(null)
    }
  }

  return (
    <section className="rounded-xl border bg-background shadow-sm">
      <div className="flex items-start justify-between gap-4 border-b p-6">
        <div>
          <div className="flex items-center gap-2">
            <UsersIcon className="size-4 text-primary" aria-hidden="true" />
            <h2 className="font-semibold">Account approvals</h2>
          </div>
          <p className="mt-1 text-sm text-muted-foreground">
            Review registration requests before users can access the DMS.
          </p>
        </div>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={isLoading}
          onClick={() => void loadPendingUsers()}
        >
          <RefreshCwIcon
            className={isLoading ? "size-4 animate-spin" : "size-4"}
            aria-hidden="true"
          />
          Refresh
        </Button>
      </div>

      {error ? (
        <p
          role="alert"
          className="m-6 rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
        >
          {error}
        </p>
      ) : null}

      {isLoading ? (
        <p className="p-6 text-sm text-muted-foreground">
          Loading pending accounts…
        </p>
      ) : users.length === 0 ? (
        <p className="p-6 text-sm text-muted-foreground">
          There are no accounts waiting for approval.
        </p>
      ) : (
        <ul className="divide-y">
          {users.map((user) => (
            <li
              key={user.id}
              className="flex flex-col gap-4 p-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <div className="min-w-0">
                <p className="truncate font-medium">{user.name}</p>
                <p className="truncate text-sm text-muted-foreground">
                  {user.email}
                </p>
                <p className="mt-1 text-xs text-muted-foreground">
                  Requested {new Date(user.created_at).toLocaleDateString()}
                </p>
              </div>
              <Button
                type="button"
                size="sm"
                disabled={activatingId !== null}
                onClick={() => void activateUser(user)}
              >
                <CheckIcon className="size-4" aria-hidden="true" />
                {activatingId === user.id ? "Activating…" : "Activate"}
              </Button>
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}

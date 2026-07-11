"use client"

import { useEffect, useState, useSyncExternalStore } from "react"
import { useRouter } from "next/navigation"

import {
  ApiError,
  clearAccessToken,
  getCurrentUser,
  getAccessToken,
} from "@/lib/api"
import { useSessionStore } from "@/lib/stores/session"
import { Sidebar } from "@/components/sidebar"

const subscribeToSession = () => () => undefined

export default function DashboardLayout({
  children,
}: {
  children: React.ReactNode
}) {
  const router = useRouter()
  const token = useSyncExternalStore(
    subscribeToSession,
    getAccessToken,
    () => null
  )
  const setSession = useSessionStore((s) => s.setSession)
  const user = useSessionStore((s) => s.user)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    if (!token) {
      router.replace("/login")
      return
    }

    getCurrentUser(token)
      .then((u) => {
        setSession(u, token)
        setLoading(false)
      })
      .catch((caught) => {
        if (caught instanceof ApiError && caught.status === 401) {
          clearAccessToken()
          router.replace("/login")
          return
        }
        setLoading(false)
      })
  }, [router, token, setSession])

  if (loading || !user) {
    return (
      <main className="flex min-h-svh items-center justify-center text-sm text-muted-foreground">
        Loading workspace…
      </main>
    )
  }

  return (
    <div className="flex min-h-svh">
      <Sidebar />
      <div className="flex-1 flex flex-col min-w-0">
        <header className="flex h-14 items-center gap-4 border-b bg-background px-6 lg:px-8">
          <div className="lg:hidden w-8" />
          <h1 className="text-sm font-semibold">DMS</h1>
        </header>
        <main className="flex-1 overflow-auto p-6 lg:p-8">
          {children}
        </main>
      </div>
    </div>
  )
}

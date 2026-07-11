"use client"

import { useEffect, useState, useCallback } from "react"
import { FileIcon, RefreshCwIcon } from "lucide-react"
import { formatDistanceToNow } from "date-fns"

import { Button } from "@workspace/ui/components/button"
import { Skeleton } from "@workspace/ui/components/skeleton"

import {
  ApiError,
  type Document,
  clearAccessToken,
  listDocuments,
} from "@/lib/api"
import { useSessionStore } from "@/lib/stores/session"
import { useRouter } from "next/navigation"

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

function DocumentRow({ doc }: { doc: Document }) {
  return (
    <div className="flex items-center gap-3 rounded-md border px-4 py-3 transition-colors hover:bg-muted/50">
      <FileIcon className="size-5 shrink-0 text-muted-foreground" />
      <div className="flex-1 min-w-0">
        <p className="text-sm font-medium truncate">{doc.name}</p>
        <p className="text-xs text-muted-foreground">
          {formatFileSize(doc.size_bytes)} · {doc.content_type}
        </p>
      </div>
      <div className="text-right shrink-0">
        <p className="text-xs text-muted-foreground">
          {formatDistanceToNow(new Date(doc.created_at), { addSuffix: true })}
        </p>
        <span
          className={`inline-block mt-0.5 rounded-full px-2 py-0.5 text-[10px] font-medium ${
            doc.status === "ready"
              ? "bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400"
              : doc.status === "failed"
                ? "bg-destructive/10 text-destructive"
                : "bg-muted text-muted-foreground"
          }`}
        >
          {doc.status}
        </span>
      </div>
    </div>
  )
}

function DocumentListSkeleton() {
  return (
    <div className="space-y-2">
      {Array.from({ length: 5 }).map((_, i) => (
        <div key={i} className="flex items-center gap-3 rounded-md border px-4 py-3">
          <Skeleton className="size-5 rounded" />
          <div className="flex-1 space-y-1.5">
            <Skeleton className="h-4 w-48" />
            <Skeleton className="h-3 w-32" />
          </div>
          <div className="space-y-1.5">
            <Skeleton className="h-3 w-20" />
            <Skeleton className="h-4 w-14 rounded-full" />
          </div>
        </div>
      ))}
    </div>
  )
}

export function DocumentList({ refreshTrigger }: { refreshTrigger?: number }) {
  const token = useSessionStore((s) => s.token)!
  const router = useRouter()
  const [documents, setDocuments] = useState<Document[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchDocuments = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const docs = await listDocuments(token)
      setDocuments(docs)
    } catch (caught) {
      if (caught instanceof ApiError && caught.status === 401) {
        clearAccessToken()
        router.replace("/login")
        return
      }
      setError(
        caught instanceof ApiError
          ? caught.message
          : "Failed to load documents."
      )
    } finally {
      setLoading(false)
    }
  }, [token, router])

  useEffect(() => {
    fetchDocuments()
  }, [fetchDocuments, refreshTrigger])

  if (loading) {
    return <DocumentListSkeleton />
  }

  if (error) {
    return (
      <div className="rounded-md border p-8 text-center">
        <p className="text-sm text-destructive">{error}</p>
        <Button
          variant="outline"
          size="sm"
          className="mt-3"
          onClick={fetchDocuments}
        >
          <RefreshCwIcon className="size-3.5 mr-1.5" />
          Retry
        </Button>
      </div>
    )
  }

  if (documents.length === 0) {
    return (
      <div className="rounded-lg border border-dashed p-12 text-center">
        <FileIcon className="mx-auto size-8 text-muted-foreground" />
        <p className="mt-3 text-sm font-medium">No documents yet</p>
        <p className="mt-1 text-xs text-muted-foreground">
          Upload your first document to get started.
        </p>
      </div>
    )
  }

  return (
    <div className="space-y-2">
      {documents.map((doc) => (
        <DocumentRow key={doc.id} doc={doc} />
      ))}
    </div>
  )
}

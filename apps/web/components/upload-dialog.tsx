"use client"

import { useCallback, useRef, useState } from "react"
import { UploadIcon, XIcon, FileIcon, CheckCircle2Icon, AlertCircleIcon } from "lucide-react"

import { Button } from "@workspace/ui/components/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@workspace/ui/components/dialog"
import { Progress } from "@workspace/ui/components/progress"
import { cn } from "@workspace/ui/lib/utils"

import {
  ApiError,
  type UploadTarget,
  completeUpload,
  initiateUpload,
  uploadFile,
} from "@/lib/api"
import { useSessionStore } from "@/lib/stores/session"

type UploadItem = {
  id: string
  file: File
  status: "pending" | "uploading" | "processing" | "complete" | "error"
  progress: number
  error?: string
}

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

export function UploadDialog({ onUploadComplete }: { onUploadComplete?: () => void }) {
  const token = useSessionStore((s) => s.token)!
  const [open, setOpen] = useState(false)
  const [uploads, setUploads] = useState<UploadItem[]>([])
  const [isUploading, setIsUploading] = useState(false)
  const inputRef = useRef<HTMLInputElement>(null)

  const addFiles = useCallback((files: FileList | null) => {
    if (!files) return
    const newUploads: UploadItem[] = Array.from(files).map((file) => ({
      id: `${file.name}-${Date.now()}-${Math.random()}`,
      file,
      status: "pending" as const,
      progress: 0,
    }))
    setUploads((prev) => [...prev, ...newUploads])
  }, [])

  const removeUpload = useCallback((id: string) => {
    setUploads((prev) => prev.filter((u) => u.id !== id))
  }, [])

  const startUpload = async () => {
    setIsUploading(true)
    const pending = uploads.filter((u) => u.status === "pending")

    for (const item of pending) {
      try {
        setUploads((prev) =>
          prev.map((u) =>
            u.id === item.id ? { ...u, status: "uploading", progress: 10 } : u
          )
        )

        const target = await initiateUpload(
          token,
          item.file.name,
          item.file.type || "application/octet-stream",
          item.file.size
        )

        setUploads((prev) =>
          prev.map((u) =>
            u.id === item.id ? { ...u, progress: 40 } : u
          )
        )

        await uploadFile(target, item.file)

        setUploads((prev) =>
          prev.map((u) =>
            u.id === item.id ? { ...u, status: "processing", progress: 70 } : u
          )
        )

        await completeUpload(token, target.document.id)

        setUploads((prev) =>
          prev.map((u) =>
            u.id === item.id
              ? { ...u, status: "complete", progress: 100 }
              : u
          )
        )
      } catch (caught) {
        const message =
          caught instanceof ApiError
            ? caught.message
            : "Upload failed"
        setUploads((prev) =>
          prev.map((u) =>
            u.id === item.id
              ? { ...u, status: "error", error: message }
              : u
          )
        )
      }
    }

    setIsUploading(false)
    onUploadComplete?.()
  }

  const pendingCount = uploads.filter((u) => u.status === "pending").length
  const allDone = uploads.length > 0 && uploads.every((u) => u.status === "complete" || u.status === "error")

  function handleOpenChange(nextOpen: boolean) {
    setOpen(nextOpen)
    if (!nextOpen) {
      setUploads([])
      setIsUploading(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger render={<Button size="sm" />}>
        <UploadIcon className="size-4 mr-1.5" aria-hidden="true" />
        Upload
      </DialogTrigger>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Upload files</DialogTitle>
          <DialogDescription>
            Files are uploaded directly to storage and processed automatically.
          </DialogDescription>
        </DialogHeader>

        {uploads.length === 0 ? (
          <div
            className="flex flex-col items-center justify-center gap-3 rounded-lg border border-dashed p-8 text-center cursor-pointer hover:bg-muted/50 transition-colors"
            onClick={() => inputRef.current?.click()}
            onDragOver={(e) => {
              e.preventDefault()
              e.stopPropagation()
            }}
            onDrop={(e) => {
              e.preventDefault()
              e.stopPropagation()
              addFiles(e.dataTransfer.files)
            }}
          >
            <UploadIcon className="size-8 text-muted-foreground" />
            <div>
              <p className="text-sm font-medium">
                Click to browse or drag and drop
              </p>
              <p className="text-xs text-muted-foreground mt-1">
                Maximum file size: 100 MB
              </p>
            </div>
          </div>
        ) : (
          <div className="max-h-64 space-y-2 overflow-y-auto">
            {uploads.map((item) => (
              <div
                key={item.id}
                className="flex items-center gap-3 rounded-md border p-3"
              >
                <FileIcon className="size-4 shrink-0 text-muted-foreground" />
                <div className="flex-1 min-w-0">
                  <p className="text-sm font-medium truncate">{item.file.name}</p>
                  <p className="text-xs text-muted-foreground">
                    {formatFileSize(item.file.size)}
                  </p>
                  {item.status === "uploading" || item.status === "processing" ? (
                    <Progress value={item.progress} className="mt-1.5 h-1.5" />
                  ) : null}
                  {item.status === "error" ? (
                    <p className="mt-1 text-xs text-destructive">{item.error}</p>
                  ) : null}
                </div>
                {item.status === "complete" ? (
                  <CheckCircle2Icon className="size-4 shrink-0 text-green-500" />
                ) : item.status === "error" ? (
                  <AlertCircleIcon className="size-4 shrink-0 text-destructive" />
                ) : !isUploading && item.status === "pending" ? (
                  <button
                    onClick={() => removeUpload(item.id)}
                    className="shrink-0 rounded-md p-1 hover:bg-muted"
                  >
                    <XIcon className="size-3.5 text-muted-foreground" />
                  </button>
                ) : null}
              </div>
            ))}
          </div>
        )}

        {uploads.length > 0 ? (
          <div
            className="flex items-center justify-center rounded-lg border border-dashed p-3 text-center cursor-pointer hover:bg-muted/50 transition-colors"
            onClick={() => inputRef.current?.click()}
          >
            <p className="text-xs text-muted-foreground">
              + Add more files
            </p>
          </div>
        ) : null}

        <input
          ref={inputRef}
          type="file"
          multiple
          className="hidden"
          onChange={(e) => {
            addFiles(e.target.files)
            e.target.value = ""
          }}
        />

        <DialogFooter>
          {allDone ? (
            <Button variant="outline" onClick={() => handleOpenChange(false)}>
              Close
            </Button>
          ) : (
            <Button
              onClick={startUpload}
              disabled={pendingCount === 0 || isUploading}
            >
              {isUploading
                ? "Uploading…"
                : `Upload ${pendingCount} file${pendingCount !== 1 ? "s" : ""}`}
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}

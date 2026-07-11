"use client"

import { useState } from "react"
import { UploadIcon } from "lucide-react"

import { UploadDialog } from "@/components/upload-dialog"
import { DocumentList } from "@/components/document-list"

export default function DocumentsPage() {
  const [refreshTrigger, setRefreshTrigger] = useState(0)

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold tracking-tight">Documents</h2>
          <p className="text-muted-foreground">
            Manage and organize your files.
          </p>
        </div>
        <UploadDialog
          onUploadComplete={() => setRefreshTrigger((t) => t + 1)}
        />
      </div>

      <DocumentList refreshTrigger={refreshTrigger} />
    </div>
  )
}

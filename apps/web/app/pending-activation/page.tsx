import Link from "next/link"
import { Clock3Icon, FilesIcon } from "lucide-react"

import { buttonVariants } from "@workspace/ui/components/button"

export default function PendingActivationPage() {
  return (
    <main className="flex min-h-svh items-center justify-center bg-muted/30 p-6">
      <div className="w-full max-w-lg rounded-xl border bg-background p-8 text-center shadow-sm">
        <span className="mx-auto flex size-12 items-center justify-center rounded-full bg-primary/10 text-primary">
          <Clock3Icon className="size-6" aria-hidden="true" />
        </span>
        <h1 className="mt-5 text-2xl font-bold">Account awaiting approval</h1>
        <p className="mt-3 text-muted-foreground">
          Your request was submitted successfully. An administrator must activate
          the account before you can access documents.
        </p>
        <div className="mt-6 rounded-md bg-muted p-4 text-sm text-muted-foreground">
          Once your administrator confirms activation, return to the sign-in page
          and use the credentials you registered.
        </div>
        <Link
          href="/login"
          className={buttonVariants({ className: "mt-6" })}
        >
          Return to sign in
        </Link>
        <div className="mt-8 flex items-center justify-center gap-2 text-sm font-semibold">
          <FilesIcon className="size-4" aria-hidden="true" />
          DMS
        </div>
      </div>
    </main>
  )
}

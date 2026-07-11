import Link from "next/link"
import { FilesIcon } from "lucide-react"

import { SignupForm } from "@/components/signup-form"

export default function SignupPage() {
  return (
    <main className="grid min-h-svh bg-muted/30 lg:grid-cols-2">
      <section className="flex flex-col gap-4 p-6 md:p-10">
        <Link href="/" className="flex w-fit items-center gap-2 font-semibold">
          <span className="flex size-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
            <FilesIcon className="size-4" aria-hidden="true" />
          </span>
          DMS
        </Link>
        <div className="flex flex-1 items-center justify-center py-8">
          <div className="w-full max-w-md rounded-xl border bg-background p-6 shadow-sm">
            <SignupForm />
          </div>
        </div>
      </section>
      <aside className="hidden items-end bg-primary p-12 text-primary-foreground lg:flex">
        <div className="max-w-lg space-y-4">
          <p className="text-sm font-medium tracking-widest uppercase opacity-70">
            Controlled access
          </p>
          <h2 className="text-4xl font-semibold tracking-tight">
            Every new account is reviewed before access is granted.
          </h2>
        </div>
      </aside>
    </main>
  )
}

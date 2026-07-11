"use client"

import Link from "next/link"
import { usePathname } from "next/navigation"
import {
  FilesIcon,
  FolderIcon,
  LogOutIcon,
  SettingsIcon,
  ShieldIcon,
  UsersIcon,
} from "lucide-react"

import { Button } from "@workspace/ui/components/button"
import { Separator } from "@workspace/ui/components/separator"
import {
  Sheet,
  SheetContent,
  SheetTitle,
  SheetTrigger,
} from "@workspace/ui/components/sheet"
import { cn } from "@workspace/ui/lib/utils"

import { useSessionStore } from "@/lib/stores/session"
import { clearAccessToken } from "@/lib/api"
import { useState } from "react"

const NAV_ITEMS = [
  { href: "/documents", label: "Documents", icon: FilesIcon },
] as const

const ADMIN_ITEMS = [
  { href: "/users", label: "Users", icon: UsersIcon },
  { href: "/roles", label: "Roles", icon: ShieldIcon },
] as const

function NavItem({
  href,
  label,
  icon: Icon,
  isActive,
  onClick,
}: {
  href: string
  label: string
  icon: React.ComponentType<{ className?: string }>
  isActive: boolean
  onClick?: () => void
}) {
  return (
    <Link
      href={href}
      onClick={onClick}
      className={cn(
        "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors",
        isActive
          ? "bg-muted text-foreground"
          : "text-muted-foreground hover:bg-muted/50 hover:text-foreground"
      )}
    >
      <Icon className="size-4" aria-hidden="true" />
      {label}
    </Link>
  )
}

function SidebarContent({
  onNavigate,
}: {
  onNavigate?: () => void
}) {
  const pathname = usePathname()
  const user = useSessionStore((s) => s.user)
  const clearSession = useSessionStore((s) => s.clearSession)

  function signOut() {
    clearAccessToken()
    clearSession()
    onNavigate?.()
    window.location.href = "/login"
  }

  return (
    <div className="flex h-full flex-col">
      <div className="flex h-14 items-center gap-2 border-b px-4 font-semibold">
        <span className="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground text-xs">
          <FilesIcon className="size-3.5" aria-hidden="true" />
        </span>
        DMS
      </div>

      <nav className="flex-1 space-y-1 p-3">
        {NAV_ITEMS.map((item) => (
          <NavItem
            key={item.href}
            {...item}
            isActive={pathname.startsWith(item.href)}
            onClick={onNavigate}
          />
        ))}

        {user?.role === "admin" ? (
          <>
            <Separator className="my-2" />
            <p className="px-3 py-1 text-xs font-medium text-muted-foreground uppercase tracking-wider">
              Management
            </p>
            {ADMIN_ITEMS.map((item) => (
              <NavItem
                key={item.href}
                {...item}
                isActive={pathname.startsWith(item.href)}
                onClick={onNavigate}
              />
            ))}
          </>
        ) : null}
      </nav>

      <div className="border-t p-3">
        <div className="mb-2 px-3">
          <p className="text-sm font-medium truncate">{user?.name}</p>
          <p className="text-xs text-muted-foreground truncate">{user?.email}</p>
        </div>
        <Button
          variant="ghost"
          size="sm"
          className="w-full justify-start gap-2 text-muted-foreground"
          onClick={signOut}
        >
          <LogOutIcon className="size-4" aria-hidden="true" />
          Sign out
        </Button>
      </div>
    </div>
  )
}

export function Sidebar() {
  const [open, setOpen] = useState(false)

  return (
    <>
      <div className="hidden w-64 border-r bg-background lg:block">
        <SidebarContent />
      </div>

      <Sheet open={open} onOpenChange={setOpen}>
        <SheetTrigger render={<Button variant="ghost" size="icon" className="lg:hidden fixed top-3 left-3 z-40" />}>
          <FolderIcon className="size-5" />
          <span className="sr-only">Toggle sidebar</span>
        </SheetTrigger>
        <SheetContent side="left" className="w-64 p-0">
          <SheetTitle className="sr-only">Navigation</SheetTitle>
          <SidebarContent onNavigate={() => setOpen(false)} />
        </SheetContent>
      </Sheet>
    </>
  )
}

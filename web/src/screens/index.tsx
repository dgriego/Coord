// Every address in the app. Screens load when they're first opened.
import type { ComponentType } from "preact"
import { lazy } from "preact/compat"

type Screen = ComponentType<{ params: Record<string, string> }>
const at = (pattern: string, load: () => Promise<{ default: Screen }>): { pattern: string; Screen: Screen } => ({ pattern, Screen: lazy(load) })

export const screens = [
  at("/", () => import("./daybook/index.tsx")),
  at("/tasks", () => import("./tasks/index.tsx")),
  at("/new", () => import("./project/New.tsx")),
  at("/p/:id/:tab?", () => import("./project/index.tsx")),
  at("/item/:id", () => import("./project/ItemPage.tsx")),
  at("/orders", () => import("./orders/index.tsx")),
  at("/po/:id", () => import("./orders/Po.tsx")),
  at("/proposal/:id", () => import("./proposals/Proposal.tsx")),
  at("/schedule/:id", () => import("./schedules/Schedule.tsx")),
  at("/invoice/:id", () => import("./billing/Invoice.tsx")),
  at("/settings/:tab?", () => import("./settings/index.tsx")),
]

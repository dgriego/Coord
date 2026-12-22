// The limits every typed number is held to (docs/money-policy.md §1). The server checks them again.
import type { Cents, Milli, Ppm, Secs } from "../api/types.ts"

export type { Cents, Ppm as Rate, Milli as Quantity, Secs as Seconds }

export const MAX_CENTS = 100_000_000_000
export const MAX_RATE = 10_000_000
export const MAX_QUANTITY = 1_000_000_000
export const MAX_SECONDS = 1_000_000_000
export const THOUSANDTHS = 1_000

function whole(value: number, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max) throw new RangeError(`Expected a whole number from ${min} to ${max}`)
  return value
}
export const cents = (v: number): Cents => whole(v, -MAX_CENTS, MAX_CENTS)
export const rate = (v: number): Ppm => whole(v, 0, MAX_RATE)
export const quantity = (v: number): Milli => whole(v, 0, MAX_QUANTITY)
export const seconds = (v: number): Secs => whole(v, 0, MAX_SECONDS)

import { computed, signal } from "@preact/signals"

/** Whole studio or just mine. Remembered on this device. */
const mine = signal(localStorage.getItem("daybook-mine") === "1")
export const onlyMine = computed(() => mine.value)
export function setOnlyMine(on: boolean): void {
  mine.value = on
  localStorage.setItem("daybook-mine", on ? "1" : "0")
}
export const daybookPath = computed(() => (mine.value ? "/daybook?mine=1" : "/daybook"))

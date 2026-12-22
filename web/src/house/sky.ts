export function hourNow(): "night" | "dawn" | "day" | "dusk" {
  const h = new Date().getHours()
  return h < 6 || h >= 20 ? "night" : h < 9 ? "dawn" : h < 17 ? "day" : "dusk"
}

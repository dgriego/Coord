/** "Material: Wool, Size: 9 × 12" as label and value. A comma inside a value stays in it. Null when it isn't written that way. */
export function specsOf(detail: string): [label: string, value: string][] | null {
  const parts = detail.split(/, (?=[^,:]+: )/).map((p) => p.split(/: (.*)/s))
  return detail && parts.every((p) => p[1] !== undefined) ? parts.map((p): [string, string] => [p[0]!, p[1]!]) : null
}

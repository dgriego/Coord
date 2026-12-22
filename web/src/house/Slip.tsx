import { useState } from "preact/hooks"
import { Button } from "../ui/index.tsx"
import { hand } from "./acts.ts"

/** A message that's ready to send, in your own words if you like. Coord never sends it for you. */
export function Slip({ text, to, onDone }: { text: string; to: string; onDone?: () => void }) {
  const [words, setWords] = useState(text)
  return <div class="slip"><textarea class="textarea" aria-label={`Message for ${to}`} rows={Math.min(12, words.split("\n").length + 2)} value={words} onInput={(e) => setWords(e.currentTarget.value)} />
    <div class="acts"><Button look="primary" onClick={() => void hand(words, to)}>Copy it</Button>{onDone && <Button look="ghost" onClick={onDone}>Done</Button>}</div></div>
}

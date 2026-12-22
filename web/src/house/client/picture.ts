// The client's house: the same drawing the studio sees, made only from what the client may know.
import type { PortalHome, PortalItem, PortalProposalLine } from "../../api/types.ts"
import { type Piece, type PlanRoom, type Stage, stageOfStep } from "../stage.ts"

export interface Seen extends Piece { item: PortalItem | null; line: PortalProposalLine | null }
export interface SeenRoom extends PlanRoom { pieces: Seen[] }

const answered = (l: PortalProposalLine): Stage => (l.decision === "approved" ? "yes" : "asked")

/** Pieces have no ids out here, so a question finds its piece by room and name, each piece once. */
export function pictureOf(home: PortalHome, file: (id: string) => string): SeenRoom[] {
  const open = home.proposals.filter((p) => p.status === "sent").flatMap((p) => p.lines), left = [...open], pieces: Seen[] = []
  const add = (item: PortalItem | null, line: PortalProposalLine | null): void => {
    const s = (line ?? item)!, stage = line ? answered(line) : stageOfStep(item!)
    pieces.push({ id: line?.id ?? `${s.room}/${s.name}/${pieces.filter((p) => p.name === s.name && p.room === s.room).length}`, room: s.room, name: s.name, qty: s.qty, color: s.color, image: s.image && file(s.image), stage, lit: line?.decision === "pending", item, line })
  }
  for (const i of home.items) {
    const at = i.step === "choosing" ? left.findIndex((l) => l.name === i.name && l.room === i.room) : -1
    add(i, at < 0 ? null : left.splice(at, 1)[0]!)
  }
  for (const l of left) add(null, l)
  // Something they turned down is gone from the house, unless they're still deciding.
  return [...new Set(pieces.map((p) => p.room))].map((name) => {
    const mine = pieces.filter((p) => p.room === name)
    return { id: name, name, lit: mine.some((p) => p.lit), pieces: mine }
  })
}

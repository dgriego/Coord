// Everything on your desk, by project. Pick any of it to bring it to the top.
import { CalendarX, CircleX, FileCheck, FileSignature, Hourglass, ListTodo, MailQuestion, MessageCircle, PackageX, Scale, Scissors, Send, Timer, Truck } from "lucide-preact"
import type { ComponentChildren } from "preact"
import type { Card, CardKind, Daybook, DaybookRow } from "../../api/types.ts"
import { personById, signedIn } from "../../me.ts"
import { goTo, Link } from "../../router.tsx"
import { Avatar, cx, Dot } from "../../ui/index.tsx"

const ICONS: Record<CardKind, ComponentChildren> = {
  cutting: <Scissors />, misses_install: <CalendarX />, damaged: <PackageX />, late: <Hourglass />, no_ack: <MailQuestion />, signed: <FileCheck />, ready_to_order: <Send />, declined: <CircleX />,
  quiet_client: <MessageCircle />, onboarding: <FileSignature />, freight: <Truck />, hours_low: <Hourglass />, over_budget: <Scale />, long_timer: <Timer />, task: <ListTodo />,
}
export const CardIcon = ({ kind }: { kind: CardKind }) => <span class={cx("card-icon", kind === "task" && "plain")}>{ICONS[kind]}</span>

/** Grouped by project, starting with whichever holds the most urgent card. */
export function byProject(cards: Card[]): Card[][] {
  const groups = Map.groupBy(cards.toSorted((a, b) => a.rank - b.rank), (c) => c.project_id)
  return [...groups.values()]
}

export function Desk({ groups, current, onPick }: { groups: Card[][]; current: string | undefined; onPick: (key: string) => void }) {
  const { id: me } = signedIn.value.person
  return <>{groups.map((cards) => {
    const { project_id, project_name, project_color } = cards[0]!
    return <section key={project_id} class="desk-group">
      <h3>{project_id ? <Link to={`/p/${project_id}`}><Dot color={project_color!} />{project_name}</Link> : <Link to="/tasks">Studio</Link>}</h3>
      {cards.map((c) => <button key={c.key} type="button" class="desk-row" aria-current={c.key === current} onClick={() => onPick(c.key)}>
        <CardIcon kind={c.kind} /><span class="grow">{c.title}</span>{c.assignee !== me && <Avatar person={personById(c.assignee)} />}
      </button>)}
    </section>
  })}</>
}

export function Arriving({ rows }: { rows: Daybook["arriving"] }) {
  if (rows.length === 0) return null
  return <section class="desk-group arriving"><h3>Arriving this week</h3>{rows.map((r) => <Row key={r.text} row={r} />)}</section>
}
const Row = ({ row: r }: { row: DaybookRow }) => {
  const inside = <>{r.project_color && <Dot color={r.project_color} />}<span class="grow">{r.text}</span></>
  return r.target ? <button type="button" class="desk-row slim" onClick={() => goTo(r.target!)}>{inside}</button> : <div class="desk-row slim">{inside}</div>
}

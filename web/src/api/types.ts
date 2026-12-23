// Generated from crates/core by `cargo test -p coord-core`. Do not edit.
export type Id = string
/** YYYY-MM-DD */
export type Day = string

export type Cents = number;
export type Ppm = number;
export type Milli = number;
export type Secs = number;
export type At = number;
export type ApiError = { code: string, message: string, 
/**
 * The request field to point at, when there is one.
 */
field: string | null, };
export type Created = { id: string, };
export type BillingMode = "prepaid" | "held" | "flat" | "plain";
export type Person = { id: string, name: string, 
/**
 * "Senior designer". Free text, for people, not permissions.
 */
title: string, color: string, 
/**
 * Owners manage the team and studio settings, and always see costs.
 */
owner: boolean, 
/**
 * Off hides cost, markup and margin everywhere, including on POs.
 */
sees_costs: boolean, 
/**
 * False once removed. Their past work keeps their name.
 */
active: boolean, };
export type Studio = { name: string, address: string, 
/**
 * Default ship-to for purchase orders.
 */
ship_to: string, tz: string, billing: BillingMode, 
/**
 * The studio's own word for the first payment: retainer, deposit, design fee.
 */
upfront_name: string, upfront_default: Cents, rate: Cents, 
/**
 * Default markup on new items. Null without `sees_costs`.
 */
markup: Ppm | null, tax: Ppm, 
/**
 * Billable time rounds up to this many minutes.
 */
increment_min: number, 
/**
 * "Checks to…, or wire to…". Shown to clients beside what they owe.
 */
pay_instructions: string, 
/**
 * Days before a sent PO with no acknowledgment, or a quiet proposal, reaches the Daybook.
 */
ack_days: number, proposal_days: number, };
export type Me = { person: Person, studio: Studio, people: Array<Person>, timer: Timer | null, 
/**
 * Today in the studio's time zone.
 */
today: string, };
export type SignupIn = { studio_name: string, name: string, email: string, password: string, tz: string, };
export type LoginIn = { email: string, password: string, };
export type InviteIn = { name: string, title: string, owner: boolean, sees_costs: boolean, };
export type Invite = { id: string, name: string, url: string, expires: At, };
export type InviteInfo = { studio_name: string, name: string, };
export type JoinIn = { token: string, name: string, email: string, password: string, };
export type PersonPatch = { name?: string, title?: string, color?: string, owner?: boolean, sees_costs?: boolean, active?: boolean, };
export type StudioPatch = { name?: string, address?: string, ship_to?: string, tz?: string, billing?: BillingMode, upfront_name?: string, upfront_default?: Cents, rate?: Cents, markup?: Ppm, tax?: Ppm, increment_min?: number, pay_instructions?: string, ack_days?: number, proposal_days?: number, };
export type ProjectStatus = "pending" | "active" | "archived";
export type HouseStyle = "cottage" | "traditional" | "modern" | "midcentury" | "ranch" | "victorian" | "colonial" | "a_frame" | "craftsman" | "farmhouse" | "tudor" | "spanish" | "townhouse" | "building" | "cabin" | "beach";
export type ProjectCard = { id: string, name: string, code: string, color: string, house: HouseStyle, client_name: string, status: ProjectStatus, 
/**
 * Pinned to this person's sidebar.
 */
pinned: boolean, 
/**
 * Things waiting on someone in the studio right now.
 */
needs: number, };
export type Project = { id: string, name: string, 
/**
 * Short code used in PO numbers: HILL gives HILL-01. Locked once a PO is sent.
 */
code: string, color: string, house: HouseStyle, status: ProjectStatus, pinned: boolean, client_name: string, client_email: string, client_phone: string, 
/**
 * Job site.
 */
address: string, lead: string | null, team: Array<string>, 
/**
 * Hourly rate and budgeted hours. Null until the project is active.
 */
rate: Cents | null, budget: Secs | null, tax: Ppm, install_date: string | null, created: At, };
export type ProjectIn = { name: string, code?: string, client_name: string, client_email: string, address: string, color?: string, house?: HouseStyle, lead?: string, team: Array<string>, rooms: Array<string>, };
export type ProjectPatch = { name?: string, code?: string, color?: string, house?: HouseStyle, pinned?: boolean, client_name?: string, client_email?: string, client_phone?: string, address?: string, lead?: string, team?: Array<string>, rate?: Cents, budget?: Secs, tax?: Ppm, install_date?: string, archived?: boolean, };
export type Room = { id: string, name: string, budget: Cents, money: RoomMoney, };
export type RoomIn = { name: string, budget?: Cents, };
export type RoomPatch = { name?: string, budget?: Cents, position?: number, };
export type RoomMoney = { planned: Cents, approved: Cents, paid: Cents, };
export type Priority = "high" | "normal" | "low";
export type LinkKind = "item" | "po";
export type Task = { id: string, 
/**
 * Null means a studio task: the website, trade accounts, taxes.
 */
project_id: string | null, name: string, due: string | null, priority: Priority, assignee: string | null, link_kind: LinkKind | null, link_id: string | null, 
/**
 * The linked item's name or the PO's code.
 */
link_label: string | null, done: At | null, };
export type TaskIn = { project_id?: string, name: string, due?: string, priority?: Priority, assignee?: string, link_kind?: LinkKind, link_id?: string, };
export type TaskPatch = { name?: string, due?: string, priority?: Priority, assignee?: string, done?: boolean, };
export type Note = { id: string, text: string, by: string, at: At, };
export type NoteIn = { text: string, };
export type Activity = { at: At, 
/**
 * A person's id, or null when a client, vendor or contractor did it.
 */
person: string | null, 
/**
 * "Jo", "Linen & Loom", "The Hollis family".
 */
who: string, 
/**
 * Finishes the sentence: "approved the cutting for Wren linen".
 */
text: string, 
/**
 * Where a click goes: `item:<id>`, `po:<id>`, `proposal:<id>`, `schedule:<id>`, `invoice:<id>`.
 */
target: string | null, };
export type Hub = { project: Project, rooms: Array<Room>, items: Array<Item>, cards: Array<Card>, tasks: Array<Task>, notes: Array<Note>, activity: Array<Activity>, time: TimeSummary, onboarding: Onboarding | null, proposals: number, orders: number, schedules: number, invoices: number, };
export type InstallState = "ready" | "on_the_way" | "at_risk" | "not_ordered" | "installed";
export type InstallLine = { component_id: string, item_id: string, room: string, name: string, state: InstallState, eta: string | null, why: string, };
export type InstallPlan = { date: string | null, lines: Array<InstallLine>, };
export type FileInfo = { id: string, name: string, mime: string, size: number, };
export type JumpHit = { target: string, label: string, detail: string, color: string | null, };
export type Vendor = { id: string, name: string, email: string, phone: string, website: string, 
/**
 * The studio's trade account number.
 */
account: string, notes: string, open_orders: number, 
/**
 * Average days from PO sent to acknowledged, once there are two or more.
 */
ack_days: number | null, };
export type VendorIn = { name: string, email?: string, phone?: string, website?: string, account?: string, notes?: string, };
export type VendorPatch = { name?: string, email?: string, phone?: string, website?: string, account?: string, notes?: string, };
export type ShareLink = { id: string, audience: LinkAudience, url: string, opened: At | null, active: boolean, };
export type Pricing = { "mode": "markup", markup: Ppm, } | { "mode": "fixed", price: Cents, };
export type ItemType = { id: string, parent_id: string | null, name: string, 
/**
 * This type's own fields. A subtype also shows its parent's, first.
 */
fields: Array<string>, used: number, };
export type ItemTypeIn = { parent_id?: string, name: string, fields: Array<string>, };
export type ClientState = "none" | "proposed" | "approved" | "declined" | "paid";
export type Journey = "specified" | "proposed" | "approved" | "paid" | "ordered" | "acknowledged" | "making" | "shipped" | "received" | "installed";
export type Component = { id: string, name: string, vendor_id: string | null, vendor_name: string | null, qty: Milli, unit: string, unit_cost: Cents | null, 
/**
 * Customer's own material: ships to the workroom that uses it, and gets a cutting for approval.
 */
com: boolean, 
/**
 * Free text. Empty means the studio's receiving address.
 */
ship_to: string, po_id: string | null, po_code: string | null, 
/**
 * Null until the item is cleared to order.
 */
column_id: string | null, stage: OrderStage | null, eta: string | null, cfa: CfaStatus, cfa_lot: string, 
/**
 * The studio's memo sample, and the cutting the vendor sent.
 */
memo_file: string | null, cutting_file: string | null, 
/**
 * Taken when it arrived, usually of damage.
 */
receive_photo: string | null, 
/**
 * True when it's on a PO that has been sent: name, vendor, quantity and cost are fixed.
 */
locked: boolean, };
export type ComponentIn = { 
/**
 * Keep to edit an existing component, omit to add one. 
 */
id?: string, name: string, vendor_id?: string, qty: Milli, unit: string, unit_cost?: Cents, com: boolean, ship_to: string, };
export type Item = { id: string, project_id: string, room_id: string, name: string, type_id: string | null, qty: number, 
/**
 * The schedule it belongs on: the one the studio picked, or what its type and name say.
 */
schedule: ScheduleKind | null, 
/**
 * Usually the main material. Fills the card when there is no photo.
 */
color: string, image: string | null, source_url: string, notes: string, 
/**
 * Field name to value, for the fields its type asks for.
 */
specs: Record<string, string>, components: Array<Component>, costs: CostView | null, 
/**
 * What the client pays before freight and tax.
 */
price: Cents, 
/**
 * The client signed for this price and freight, so neither moves, whatever it ends up costing.
 */
agreed: boolean, freight: Cents, freight_actual: Cents | null, freight_decision: FreightDecision | null, client: ClientState, 
/**
 * The client's own words when they approved or declined.
 */
client_note: string, journey: Journey, 
/**
 * One short phrase when it needs attention: "Cutting to approve".
 */
flag: string | null, position: number, };
export type ItemIn = { room_id: string, name: string, type_id?: string, qty?: number, color?: string, image?: string, source_url?: string, notes?: string, specs?: Record<string, string>, pricing?: Pricing, freight?: Cents, components: Array<ComponentIn>, };
export type ItemPatch = { room_id?: string, name?: string, type_id?: string, schedule?: ScheduleKind, qty?: number, color?: string, image?: string, source_url?: string, notes?: string, specs?: Record<string, string>, pricing?: Pricing, freight?: Cents, freight_actual?: Cents, freight_decision?: FreightDecision, position?: number, components?: Array<ComponentIn>, };
export type CostView = { cost: Cents, margin: Cents, pricing: Pricing, };
export type Clip = { url: string, name: string, vendor_name: string, brand: string, model: string, price: Cents | null, description: string, image: string | null, color: string | null, };
export type ClipIn = { url: string, };
export type CfaStatus = "off" | "waiting" | "review" | "approved" | "rejected";
export type FreightDecision = "bill" | "absorb";
export type OrderStage = "to_order" | "sent" | "acknowledged" | "making" | "shipped" | "received" | "installed";
export type BoardColumn = { id: string, name: string, color: string, stage: OrderStage, builtin: boolean, count: number, };
export type ColumnIn = { name: string, color: string, stage: OrderStage, after?: string, };
export type ColumnPatch = { name?: string, color?: string, position?: number, };
export type OrderLine = { id: string, item_id: string, name: string, item_name: string, color: string, project_id: string, project_code: string, project_color: string, vendor_id: string | null, vendor_name: string | null, po_id: string | null, po_code: string | null, column_id: string, stage: OrderStage, com: boolean, eta: string | null, 
/**
 * "No acknowledgment in 6 days", "Late", "Damaged", "Cutting to approve".
 */
flag: string | null, };
export type Board = { columns: Array<BoardColumn>, lines: Array<OrderLine>, total: number, flagged: number, };
export type MoveIn = { column_id: string, };
export type CfaIn = { approve: boolean, note?: string, };
export type ReceiveIn = { component_ids: Array<string>, damaged: boolean, note: string, photo?: string, };
export type PoStatus = "draft" | "sent" | "acknowledged" | "shipped" | "received" | "cancelled";
export type Po = { id: string, code: string, project_id: string, vendor_id: string, vendor_name: string, status: PoStatus, sent: At | null, acknowledged: At | null, vendor_ref: string, eta: string | null, ship_to: string, total: Cents | null, lines: number, flag: string | null, };
export type PoDetail = { po: Po, notes: string, components: Array<Component>, item_ids: Array<string>, ack_file: FileInfo | null, shipments: Array<Shipment>, link: ShareLink | null, activity: Array<Activity>, };
export type PoPatch = { notes?: string, ship_to?: string, eta?: string, vendor_ref?: string, };
export type GeneratePosIn = { 
/**
 * Empty means everything ready. 
 */
component_ids: Array<string>, };
export type Shipment = { id: string, carrier: string, number: string, 
/**
 * The carrier's own tracking page, when Coord knows the carrier.
 */
track_url: string | null, shipped: string | null, eta: string | null, note: string, };
export type ShipmentIn = { carrier: string, number: string, shipped?: string, eta?: string, note?: string, };
export type AckIn = { vendor_ref?: string, eta?: string, file?: string, };
export type ProposalStatus = "draft" | "sent" | "signed" | "paid" | "replaced";
export type Decision = "pending" | "approved" | "declined";
export type ProposalLine = { id: string, item_id: string | null, room: string, name: string, detail: string, qty: number, color: string, image: string | null, price: Cents, freight: Cents, decision: Decision, comment: string, };
export type Proposal = { id: string, project_id: string, version: number, status: ProposalStatus, note: string, lines: Array<ProposalLine>, 
/**
 * Over all lines until signed, then over approved lines only.
 */
subtotal: Cents, freight: Cents, tax: Cents, total: Cents, sent: At | null, opened: At | null, signed: At | null, signed_by: string, paid: At | null, 
/**
 * Everything recorded against it. More than `total` is a credit, and is always shown.
 */
received: Cents, payments: Array<Payment>, };
export type ProposalIn = { item_ids: Array<string>, note?: string, };
export type ProposalPatch = { item_ids?: Array<string>, note?: string, };
export type Payment = { id: string, amount: Cents, note: string, day: string, };
export type PaymentIn = { amount?: Cents, note: string, on?: string, };
export type TimeEntry = { id: string, project_id: string, person: string, task: string, day: string, time: Secs, 
/**
 * Rounded up to the studio's increment when it was saved.
 */
billed: Secs, billable: boolean, invoice_id: string | null, };
export type TimeIn = { task: string, day: string, time: Secs, billable: boolean, person?: string, };
export type TimePatch = { task?: string, day?: string, time?: Secs, billable?: boolean, };
export type Timer = { project_id: string, task: string, started: At, };
export type TimerIn = { project_id: string, task: string, };
export type TimerStopIn = { task?: string, discard: boolean, };
export type TimeSummary = { total: Secs, billable: Secs, unbilled: Secs, budget: Secs | null, 
/**
 * Prepaid only: hours the first payment covers, and how many are used.
 * Billing starts when `used` passes `covered`.
 */
covered: Secs | null, used: Secs | null, };
export type Milestone = { id: string, name: string, amount: Cents, done: At | null, invoice_id: string | null, };
export type MilestoneIn = { name: string, amount: Cents, };
export type MilestonePatch = { name?: string, amount?: Cents, done?: boolean, };
export type InvoiceStatus = "draft" | "sent" | "paid";
export type InvoiceLineKind = "time" | "milestone" | "freight" | "upfront";
export type InvoiceLine = { kind: InvoiceLineKind, text: string, detail: string, amount: Cents, };
export type Invoice = { id: string, project_id: string, number: number, status: InvoiceStatus, lines: Array<InvoiceLine>, total: Cents, 
/**
 * Held payment left over on a final invoice, to send back to the client.
 */
refund: Cents, is_final: boolean, created: At, sent: At | null, paid: At | null, received: Cents, payments: Array<Payment>, };
export type InvoiceIn = { is_final: boolean, };
export type ContractField = { id: string, page: number, x: number, y: number, w: number, h: number, kind: FieldKind, 
/**
 * `client.name`, `client.address`, `project.name`, `upfront.name`, `upfront.amount`, `today`, or empty for a field typed in per client.
 */
fills: string, label: string, };
export type FieldKind = "text" | "signature" | "initials" | "signed_date";
export type ContractTemplate = { id: string, name: string, file: string, fields: Array<ContractField>, };
export type TemplateIn = { name: string, file: string, };
export type TemplatePatch = { name?: string, fields?: Array<ContractField>, };
export type ContractStatus = "none" | "draft" | "sent" | "signed";
export type Onboarding = { contract: ContractStatus, template_id: string | null, 
/**
 * Known values filled in, ready to check and send.
 */
values: Record<string, string>, sent: At | null, opened: At | null, signed: At | null, signed_by: string, signed_file: string | null, upfront: Cents, upfront_waived: boolean, upfront_paid: At | null, upfront_received: Cents, payments: Array<Payment>, };
export type ContractValues = { template_id: string, values: Record<string, string>, };
export type FirstPaymentIn = { amount?: Cents, waived?: boolean, 
/**
 * Recording it needs no Stripe: "Check 1042". 
 */
paid?: PaymentIn, };
export type ScheduleKind = "lighting" | "plumbing" | "finishes" | "hardware" | "windows" | "appliances" | "furniture" | "other";
export type ScheduleColumn = { key: string, label: string, };
export type Schedule = { id: string, project_id: string, name: string, kind: ScheduleKind, columns: Array<ScheduleColumn>, 
/**
 * "L" suggests L-1, L-2. Every tag stays editable, to match the floor plan.
 */
prefix: string, rows: Array<ScheduleRow>, revisions: Array<Revision>, 
/**
 * What is different from the last issued revision.
 */
changes: Array<RowChange>, };
export type ScheduleIn = { name: string, prefix: string, 
/**
 * Left out, the name says.
 */
kind?: ScheduleKind, };
export type SchedulePatch = { name?: string, prefix?: string, };
export type ScheduleRow = { id: string, item_id: string | null, tag: string, name: string, location: string, qty: number, finish: string, spec: string, notes: string, 
/**
 * What the kind's own columns say, by key. Revisions from before there were any have none.
 */
details: Record<string, string>, 
/**
 * The line's own photo, or its piece's.
 */
image: string | null, };
export type ScheduleRowIn = { item_id?: string, tag?: string, name?: string, location?: string, qty?: number, finish?: string, spec?: string, notes?: string, image?: string, details?: Record<string, string>, };
export type ScheduleRowPatch = { tag?: string, name?: string, location?: string, qty?: number, finish?: string, spec?: string, notes?: string, image?: string, details?: Record<string, string>, };
export type RowChange = { row_id: string, tag: string, name: string, 
/**
 * "Quantity 10 → 12", "Added", "Removed".
 */
what: string, reason: string, day: string | null, };
export type Revision = { number: number, issued: At, by: string, note: string, changes: Array<RowChange>, };
export type ChangeReason = { row_id: string, reason: string, day: string, };
export type IssueIn = { note: string, reasons: Array<ChangeReason>, };
export type CardKind = "cutting" | "misses_install" | "damaged" | "late" | "no_ack" | "signed" | "ready_to_order" | "declined" | "quiet_client" | "onboarding" | "freight" | "hours_low" | "over_budget" | "long_timer" | "task";
export type Card = { 
/**
 * Stable while the reason lasts, so snoozing works: `cutting:<component id>`.
 */
key: string, kind: CardKind, project_id: string | null, project_name: string | null, project_color: string | null, 
/**
 * A whole sentence a person would say. "Approve the cutting for the sofa's fabric".
 */
title: string, 
/**
 * One or two sentences: what happened, and why it matters now.
 */
detail: string, assignee: string | null, item_id: string | null, component_id: string | null, po_id: string | null, proposal_id: string | null, task: Task | null, 
/**
 * Two pictures or colors to compare: memo then cutting. Null when there is nothing to show.
 */
memo_file: string | null, cutting_file: string | null, color: string | null, 
/**
 * Two amounts to compare: estimate then actual. Client-safe amounts only.
 */
was: Cents | null, now: Cents | null, 
/**
 * Smaller is more urgent.
 */
rank: number, };
export type DaybookRow = { text: string, target: string | null, project_color: string | null, };
export type Daybook = { cards: Array<Card>, snoozed: number, 
/**
 * Cards and tasks finished today by this person.
 */
cleared_today: number, 
/**
 * Good things that happened in the last day: "The Hollis family signed proposal 2".
 */
good_news: Array<DaybookRow>, 
/**
 * Arriving in the next seven days, soonest first.
 */
arriving: Array<DaybookRow>, };
export type SnoozeIn = { key: string, 
/**
 * Defaults to tomorrow. 
 */
until?: string, };
export type LinkAudience = "client" | "vendor" | "trade";
export type OpenIn = { token: string, };
export type Opened = { link_id: string, audience: LinkAudience, };
export type PortalStudio = { name: string, pay_instructions: string, };
export type PortalHome = { studio: PortalStudio, project_name: string, client_name: string, color: string, house: HouseStyle, contract: PortalContract | null, proposals: Array<PortalProposal>, items: Array<PortalItem>, invoices: Array<PortalInvoice>, install_date: string | null, };
export type PortalItem = { name: string, room: string, qty: number, color: string, image: string | null, step: PortalStep, eta: string | null, };
export type PortalStep = "choosing" | "approved" | "ordered" | "making" | "on_its_way" | "arrived" | "installed";
export type PortalContract = { file: string, fields: Array<ContractField>, values: Record<string, string>, signed: At | null, signed_by: string, upfront_name: string, upfront: Cents, upfront_paid: boolean, 
/**
 * Changes whenever anything they'd be signing does.
 */
stamp: string, };
export type PortalProposal = { id: string, version: number, status: ProposalStatus, note: string, lines: Array<PortalProposalLine>, subtotal: Cents, freight: Cents, tax: Cents, total: Cents, received: Cents, signed: At | null, signed_by: string, 
/**
 * Changes whenever anything they'd be signing does.
 */
stamp: string, };
export type PortalProposalLine = { id: string, room: string, name: string, detail: string, qty: number, color: string, image: string | null, price: Cents, freight: Cents, decision: Decision, comment: string, };
export type PortalInvoice = { id: string, number: number, status: InvoiceStatus, lines: Array<InvoiceLine>, total: Cents, received: Cents, sent: At | null, };
export type LineDecisionIn = { decision: Decision, comment?: string, };
export type SignIn = { name: string, 
/**
 * The `stamp` of the page they were looking at. If it changed since, they look again first.
 */
seen?: string, };
export type VendorPo = { studio: string, code: string, status: PoStatus, ship_to: string, notes: string, lines: Array<VendorPoLine>, total: Cents, vendor_ref: string, eta: string | null, shipments: Array<Shipment>, };
export type VendorPoLine = { id: string, name: string, qty: Milli, unit: string, unit_cost: Cents, amount: Cents, cfa: CfaStatus, cfa_note: string, cutting_file: string | null, damaged: boolean, };
export type TradeHome = { studio: string, project_name: string, schedules: Array<TradeSchedule>, };
export type TradeSchedule = { id: string, name: string, kind: ScheduleKind, columns: Array<ScheduleColumn>, revision: Revision, rows: Array<ScheduleRow>, };

# API

Shapes are in `crates/core/src/types` (and `web/src/api/types.ts`). Everything is JSON under `/api`.
Requests that change something need the header `x-coord: 1`. Errors are `ApiError` with 401 (signed
out), 403 (not your role), 404, 409 (not in this state) or 422 (`field` says which). `→` is the
reply; no arrow means 204. M = any member, C = sees costs, O = owner.

## People and studio (`auth.rs`, `files.rs`, `share.rs`: built)
| | | |
|-|-|-|
| POST | /signup, /login, /logout, /join | anyone; sets the cookie |
| POST | /invite/look `{token}` | → InviteInfo |
| POST | /password PasswordIn | M. Needs the current one. Signs out everywhere else |
| GET | /me | M → Me |
| PATCH / DELETE | /studio | O → Studio |
| GET POST DELETE | /invites, /invites/{id} | O → Invite |
| PATCH | /people/{id} | M self, O anyone → Person[] |
| POST | /files?name=&private= | M, body is the file → FileInfo. `private=true` for vendor paperwork |
| GET | /files/{id} | M |
| GET POST DELETE | /links/{client\|vendor\|trade}/{project or po id} | M (vendor: C) → ShareLink \| null |

## Projects (`projects.rs`)
| | | |
|-|-|-|
| GET | /projects | M → ProjectCard[] (not archived; `?archived=1` for those) |
| POST | /projects ProjectIn | M → Created. Starts pending, pinned for its creator. Code defaults to the first letters of the name, made unique. Tax defaults from the studio |
| GET | /projects/{id} | M → Hub (last 30 activities, open tasks) |
| PATCH | /projects/{id} | M → Project. `rate` and `budget` are refused while pending |
| DELETE | /projects/{id} | O. Refused once a PO was sent; archive instead |
| POST | /projects/{id}/rooms | M → Created |
| PATCH DELETE | /rooms/{id} | M. A room with items can't be deleted |
| POST | /rooms/{id}/installed | M. Everything received in the room becomes installed → Item[] |
| GET | /projects/{id}/install | M → InstallPlan |
| POST DELETE | /projects/{id}/notes, /notes/{id} | M |

## Items (`items.rs`, `types.rs`, `clip.rs`, `vendors.rs`)
| | | |
|-|-|-|
| POST | /projects/{id}/items ItemIn | M → Item. Markup defaults from the studio |
| GET PATCH DELETE | /items/{id} | M → Item. Can't be deleted with a component on a sent PO |
| POST | /trash/{id}/restore | M → Item. Brings back a deleted item or component, costs included, for an hour |
| POST | /items/{id}/copy `{room_id}` | M → Item |
| POST | /items/{id}/clear | C → Item. "OK to order" when the client paid some other way. Active project only |
| PUT | /items/{id}/memo/{component} `{file_id}` | M → Item. The memo sample photo |
| GET POST PATCH DELETE | /types, /types/{id} ItemTypeIn | M → ItemType[] |
| POST | /clip ClipIn | M → Clip |
| GET POST PATCH DELETE | /vendors, /vendors/{id} | M → Vendor[] / Vendor. One in use can't be deleted |

## Tasks and time (`tasks.rs`, `time.rs`)
| | | |
|-|-|-|
| GET | /tasks | M → Task[]: studio tasks, open first, then the last 20 done |
| POST PATCH DELETE | /tasks, /tasks/{id} | M → Task |
| GET | /projects/{id}/time | M → `{summary: TimeSummary, entries: TimeEntry[]}` newest first |
| POST | /projects/{id}/time TimeIn | M → TimeEntry |
| PATCH DELETE | /time/{id} | M: own, O: any. Refused once invoiced |
| POST | /timer TimerIn | M → Timer. Starting one stops and saves any other. Under a minute is not saved |
| POST | /timer/stop TimerStopIn | M → TimeEntry \| null when thrown away, not running, or under a minute |

## Proposals (`proposals.rs`)
| | | |
|-|-|-|
| GET POST | /projects/{id}/proposals | M → Proposal[] / Proposal |
| GET PATCH DELETE | /proposals/{id} | M → Proposal. Change or delete drafts only |
| POST | /proposals/{id}/send | M → `{proposal, link}`. Freezes the lines, items become proposed. Any other sent, unsigned proposal with the same items is replaced |
| POST | /proposals/{id}/revise | M → Proposal (a new draft with the same items). Ends a signed agreement unless money came in or an item was cleared |
| POST | /proposals/{id}/payments PaymentIn | C → Proposal. Fully paid clears its approved items to order |
| DELETE | /payments/{id} | C. Refused for a proposal whose items are on a PO, and for the first payment once hours were invoiced |

## Orders (`pos.rs`, `board.rs`)
| | | |
|-|-|-|
| GET | /board?q=&project=&vendor=&flagged=&view=board\|list&column=&page= | M → Board. 30 per column, 50 per list page. `column`+`page` gets more of one column |
| POST PATCH DELETE | /columns, /columns/{id} | M → BoardColumn[]. Deleting a studio's own column moves its lines to the built-in one at that stage |
| POST | /components/{id}/move MoveIn | M → OrderLine. Can't leave "To order" without a sent PO, or go back to it with one |
| POST | /components/{id}/cutting `{file_id, lot}` | M → Item. A cutting arrived by mail |
| POST | /components/{id}/cfa CfaIn | M → Item |
| POST | /receive ReceiveIn | M → Item[]. Damaged ones stay flagged until received again in good condition |
| POST | /projects/{id}/pos GeneratePosIn | C → Po[]. Drafts. COM components get `cfa: waiting` when sent |
| GET | /projects/{id}/pos | M → Po[] |
| GET PATCH DELETE | /pos/{id} | M (total and costs null without C) / C / C → PoDetail. Delete drafts only |
| POST | /pos/{id}/send | C → PoDetail with its link. Gives it the next number |
| POST | /pos/{id}/ack AckIn | M → PoDetail |
| POST DELETE | /pos/{id}/shipments, /shipments/{id} | M → PoDetail |
| POST | /pos/{id}/cancel | C. Lines go back to "To order" |

## Schedules (`schedules.rs`)

Each schedule has a `kind`, which sets its columns (`crates/core/src/kinds.rs`) and what may go on it. A piece goes on the
kind its `schedule` says: the one the studio picked, or what its type and name say. Only `other` takes anything. A line fills
from its piece once, brand and model included, and the contractor sees both. Clients never see either.

| | | |
|-|-|-|
| GET POST | /projects/{id}/schedules | M → Schedule[] / Schedule |
| GET PATCH DELETE | /schedules/{id} | M → Schedule |
| POST | /schedules/{id}/rows ScheduleRowIn | M → Schedule. Suggests the next free tag |
| PATCH DELETE | /schedule-rows/{id} | M → Schedule |
| POST | /schedules/{id}/issue IssueIn | M → Schedule |

## Money (`invoices.rs`, `onboarding.rs`)
| | | |
|-|-|-|
| GET POST | /projects/{id}/invoices | C → Invoice[] / Invoice (draft) |
| GET DELETE | /invoices/{id} | C → Invoice. Deletes drafts only; releases what it gathered |
| POST | /invoices/{id}/send | C → `{invoice, link}` |
| POST | /invoices/{id}/payments PaymentIn | C → Invoice |
| GET POST | /projects/{id}/milestones | C → Milestone[] |
| PATCH DELETE | /milestones/{id} | C → Milestone[] |
| GET POST | /contracts | M / O → ContractTemplate[] / ContractTemplate |
| PATCH DELETE | /contracts/{id} | O |
| GET | /projects/{id}/onboarding | M → Onboarding |
| PUT | /projects/{id}/contract ContractValues | M → Onboarding |
| POST | /projects/{id}/contract/send | M → `{onboarding, link}`. Every field that isn't the client's to fill needs a value |
| POST | /projects/{id}/contract/signed-elsewhere | O → Onboarding |
| POST | /projects/{id}/first-payment FirstPaymentIn | C → Onboarding. The project turns active once signed and paid or waived |

## Every day (`daybook.rs`, `jump.rs`)
| | | |
|-|-|-|
| GET | /daybook?mine=1 | M → Daybook |
| POST | /daybook/snooze SnoozeIn | M |
| DELETE | /daybook/snooze/{key} | M. Brings the card back now |
| GET | /jump?q= | M → JumpHit[], at most 20, schedules included. Empty `q`: recent projects |

## PDFs (`paper.rs`)
`GET /pos/{id}/pdf` (C), `/proposals/{id}/pdf` (M), `/invoices/{id}/pdf` (C), `/schedules/{id}/pdf?rev=` (M).

## Outside (`outside.rs`), all under `/public/{link}` after POST /public/open
| | | |
|-|-|-|
| GET | /home | client → PortalHome |
| POST | /contract/sign SignIn | client → PortalHome. `seen` is the `stamp` of what was on screen; 409 if it changed since |
| POST | /lines/{id} LineDecisionIn | client → PortalHome |
| POST | /proposals/{id}/sign SignIn | client → PortalHome. Every line needs an answer. `seen` as above |
| GET | /po | vendor → VendorPo |
| POST | /po/ack AckIn (no file) · /po/shipments ShipmentIn | vendor → VendorPo |
| POST | /po/file?name= | vendor, body is the file → VendorPo. The acknowledgment |
| POST | /po/cutting/{component}?name=&lot= | vendor, body is a photo → VendorPo. Goes to the Daybook |
| GET | /schedules | trade → TradeHome |
| GET | /pdf/{po, contract, or a proposal, invoice or schedule id} | the link's own documents |

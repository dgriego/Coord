-- One studio, one file. Nothing here needs a studio id, because no other studio is in it.
CREATE TABLE studio (
  one INTEGER PRIMARY KEY CHECK (one = 1),
  name TEXT NOT NULL,
  address TEXT NOT NULL DEFAULT '',
  ship_to TEXT NOT NULL DEFAULT '',
  tz TEXT NOT NULL,
  billing TEXT NOT NULL DEFAULT 'prepaid',
  upfront_name TEXT NOT NULL DEFAULT 'Retainer',
  upfront_default INTEGER NOT NULL DEFAULT 0,
  rate INTEGER NOT NULL DEFAULT 15000,
  markup INTEGER NOT NULL DEFAULT 250000,
  tax INTEGER NOT NULL DEFAULT 0,
  increment_min INTEGER NOT NULL DEFAULT 15,
  pay_instructions TEXT NOT NULL DEFAULT '',
  ack_days INTEGER NOT NULL DEFAULT 3,
  proposal_days INTEGER NOT NULL DEFAULT 5,
  invoice_seq INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE people (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  color TEXT NOT NULL,
  owner INTEGER NOT NULL,
  sees_costs INTEGER NOT NULL,
  active INTEGER NOT NULL DEFAULT 1
) STRICT;

CREATE TABLE files (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  mime TEXT NOT NULL,
  size INTEGER NOT NULL,
  -- Can show what the studio pays: vendor acknowledgments. Refused without sees_costs.
  private INTEGER NOT NULL DEFAULT 0,
  created INTEGER NOT NULL
) STRICT;

CREATE TABLE vendors (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL COLLATE NOCASE UNIQUE,
  email TEXT NOT NULL DEFAULT '',
  phone TEXT NOT NULL DEFAULT '',
  website TEXT NOT NULL DEFAULT '',
  account TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE item_types (
  id TEXT PRIMARY KEY,
  parent_id TEXT REFERENCES item_types(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  fields TEXT NOT NULL DEFAULT '[]'
) STRICT;

CREATE TABLE projects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  code TEXT NOT NULL UNIQUE,
  color TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  client_name TEXT NOT NULL,
  client_email TEXT NOT NULL DEFAULT '',
  client_phone TEXT NOT NULL DEFAULT '',
  address TEXT NOT NULL DEFAULT '',
  lead TEXT REFERENCES people(id),
  rate INTEGER,
  budget INTEGER,
  tax INTEGER NOT NULL DEFAULT 0,
  install_date TEXT,
  created INTEGER NOT NULL,
  po_seq INTEGER NOT NULL DEFAULT 0,
  -- First payment.
  upfront INTEGER NOT NULL DEFAULT 0,
  upfront_waived INTEGER NOT NULL DEFAULT 0,
  upfront_paid INTEGER,
  -- Contract.
  contract_status TEXT NOT NULL DEFAULT 'none',
  contract_template TEXT REFERENCES contract_templates(id),
  -- Frozen on send: {file, fields, values}.
  contract_values TEXT NOT NULL DEFAULT '{}',
  contract_snapshot TEXT,
  contract_sent INTEGER,
  contract_signed INTEGER,
  contract_signed_by TEXT NOT NULL DEFAULT '',
  contract_signed_file TEXT REFERENCES files(id)
) STRICT;

CREATE TABLE project_team (
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  person_id TEXT NOT NULL REFERENCES people(id),
  PRIMARY KEY (project_id, person_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE pins (
  person_id TEXT NOT NULL REFERENCES people(id),
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  PRIMARY KEY (person_id, project_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE rooms (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  budget INTEGER NOT NULL DEFAULT 0,
  position INTEGER NOT NULL
) STRICT;
CREATE INDEX rooms_project ON rooms(project_id, position);

CREATE TABLE items (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  room_id TEXT NOT NULL REFERENCES rooms(id),
  type_id TEXT REFERENCES item_types(id) ON DELETE SET NULL,
  name TEXT NOT NULL,
  qty INTEGER NOT NULL DEFAULT 1,
  color TEXT NOT NULL,
  image TEXT REFERENCES files(id),
  source_url TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT '',
  specs TEXT NOT NULL DEFAULT '{}',
  -- Exactly one of these prices the item.
  markup INTEGER,
  fixed_price INTEGER,
  -- What the client signed for. It wins over both of the above.
  agreed_price INTEGER,
  freight INTEGER NOT NULL DEFAULT 0,
  freight_actual INTEGER,
  freight_decision TEXT,
  freight_invoice TEXT REFERENCES invoices(id) ON DELETE SET NULL,
  client TEXT NOT NULL DEFAULT 'none',
  client_note TEXT NOT NULL DEFAULT '',
  -- When the client paid, or the studio cleared it by hand.
  cleared INTEGER,
  position INTEGER NOT NULL,
  created INTEGER NOT NULL,
  CHECK ((markup IS NULL) <> (fixed_price IS NULL))
) STRICT;
CREATE INDEX items_project ON items(project_id, room_id, position);
CREATE INDEX items_room ON items(room_id);
CREATE INDEX items_type ON items(type_id);
-- What the Daybook looks for.
CREATE INDEX items_declined ON items(project_id) WHERE client = 'declined';
CREATE INDEX items_freight ON items(project_id) WHERE freight_actual IS NOT NULL AND freight_decision IS NULL;

CREATE TABLE board_columns (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  color TEXT NOT NULL,
  stage TEXT NOT NULL,
  builtin INTEGER NOT NULL DEFAULT 0,
  position INTEGER NOT NULL
) STRICT;

CREATE TABLE pos (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  vendor_id TEXT NOT NULL REFERENCES vendors(id),
  code TEXT NOT NULL UNIQUE,
  status TEXT NOT NULL DEFAULT 'draft',
  ship_to TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT '',
  vendor_ref TEXT NOT NULL DEFAULT '',
  eta TEXT,
  ack_file TEXT REFERENCES files(id),
  created INTEGER NOT NULL,
  sent INTEGER,
  acknowledged INTEGER
) STRICT;
CREATE INDEX pos_project ON pos(project_id);
CREATE INDEX pos_vendor ON pos(vendor_id);
CREATE INDEX pos_status ON pos(status, sent);

CREATE TABLE shipments (
  id TEXT PRIMARY KEY,
  po_id TEXT NOT NULL REFERENCES pos(id) ON DELETE CASCADE,
  carrier TEXT NOT NULL,
  number TEXT NOT NULL,
  shipped TEXT,
  eta TEXT,
  note TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE INDEX shipments_po ON shipments(po_id);

CREATE TABLE components (
  id TEXT PRIMARY KEY,
  item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
  vendor_id TEXT REFERENCES vendors(id),
  po_id TEXT REFERENCES pos(id) ON DELETE SET NULL,
  -- Null until its item is cleared to order. Its stage is the column's stage.
  column_id TEXT REFERENCES board_columns(id),
  name TEXT NOT NULL,
  qty INTEGER NOT NULL,
  unit TEXT NOT NULL DEFAULT 'ea',
  unit_cost INTEGER NOT NULL DEFAULT 0,
  com INTEGER NOT NULL DEFAULT 0,
  ship_to TEXT NOT NULL DEFAULT '',
  position INTEGER NOT NULL,
  cfa TEXT NOT NULL DEFAULT 'off',
  cfa_lot TEXT NOT NULL DEFAULT '',
  cfa_note TEXT NOT NULL DEFAULT '',
  memo_file TEXT REFERENCES files(id),
  cutting_file TEXT REFERENCES files(id),
  received INTEGER,
  damaged INTEGER NOT NULL DEFAULT 0,
  receive_note TEXT NOT NULL DEFAULT '',
  receive_photo TEXT REFERENCES files(id)
) STRICT;
CREATE INDEX components_item ON components(item_id, position);
CREATE INDEX components_po ON components(po_id);
CREATE INDEX components_column ON components(column_id);
CREATE INDEX components_vendor ON components(vendor_id);
CREATE INDEX components_cfa ON components(cfa) WHERE cfa <> 'off';
CREATE INDEX components_damaged ON components(damaged) WHERE damaged = 1;

CREATE TABLE proposals (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  version INTEGER NOT NULL,
  status TEXT NOT NULL DEFAULT 'draft',
  note TEXT NOT NULL DEFAULT '',
  tax INTEGER NOT NULL DEFAULT 0,
  sent INTEGER,
  opened INTEGER,
  signed INTEGER,
  signed_by TEXT NOT NULL DEFAULT '',
  paid INTEGER,
  UNIQUE (project_id, version)
) STRICT;
CREATE INDEX proposals_status ON proposals(status);

-- While the proposal is a draft these follow the item. Sending freezes them.
CREATE TABLE proposal_lines (
  id TEXT PRIMARY KEY,
  proposal_id TEXT NOT NULL REFERENCES proposals(id) ON DELETE CASCADE,
  item_id TEXT REFERENCES items(id) ON DELETE SET NULL,
  position INTEGER NOT NULL,
  room TEXT NOT NULL DEFAULT '',
  name TEXT NOT NULL DEFAULT '',
  detail TEXT NOT NULL DEFAULT '',
  qty INTEGER NOT NULL DEFAULT 1,
  color TEXT NOT NULL DEFAULT '',
  image TEXT REFERENCES files(id),
  price INTEGER NOT NULL DEFAULT 0,
  freight INTEGER NOT NULL DEFAULT 0,
  decision TEXT NOT NULL DEFAULT 'pending',
  comment TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE INDEX proposal_lines_proposal ON proposal_lines(proposal_id, position);
CREATE INDEX proposal_lines_item ON proposal_lines(item_id);

-- What Undo brings back, exactly as it was, costs included. Emptied an hour later.
CREATE TABLE trash (id TEXT PRIMARY KEY, removed INTEGER NOT NULL) STRICT;
CREATE TABLE trash_items AS SELECT * FROM items WHERE 0;
CREATE TABLE trash_components AS SELECT * FROM components WHERE 0;

CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  project_id TEXT REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  due TEXT,
  priority TEXT NOT NULL DEFAULT 'normal',
  assignee TEXT REFERENCES people(id),
  item_id TEXT REFERENCES items(id) ON DELETE SET NULL,
  po_id TEXT REFERENCES pos(id) ON DELETE SET NULL,
  created INTEGER NOT NULL,
  done INTEGER,
  done_by TEXT REFERENCES people(id)
) STRICT;
CREATE INDEX tasks_open ON tasks(project_id, due) WHERE done IS NULL;
CREATE INDEX tasks_done ON tasks(done) WHERE done IS NOT NULL;
CREATE INDEX tasks_project ON tasks(project_id);

CREATE TABLE notes (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  text TEXT NOT NULL,
  by TEXT NOT NULL REFERENCES people(id),
  at INTEGER NOT NULL
) STRICT;
CREATE INDEX notes_project ON notes(project_id, at);

CREATE TABLE activity (
  n INTEGER PRIMARY KEY,
  project_id TEXT REFERENCES projects(id) ON DELETE CASCADE,
  at INTEGER NOT NULL,
  person TEXT REFERENCES people(id),
  who TEXT NOT NULL,
  text TEXT NOT NULL,
  target TEXT,
  -- Worth celebrating in the Daybook.
  good INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX activity_project ON activity(project_id, n);
CREATE INDEX activity_target ON activity(target, n);
CREATE INDEX activity_good ON activity(at) WHERE good = 1;

CREATE TABLE snoozes (
  person_id TEXT NOT NULL REFERENCES people(id),
  key TEXT NOT NULL,
  until TEXT NOT NULL,
  PRIMARY KEY (person_id, key)
) STRICT, WITHOUT ROWID;

CREATE TABLE timers (
  person_id TEXT PRIMARY KEY REFERENCES people(id),
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  task TEXT NOT NULL DEFAULT '',
  started INTEGER NOT NULL
) STRICT;

CREATE TABLE time_entries (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  person_id TEXT NOT NULL REFERENCES people(id),
  task TEXT NOT NULL,
  day TEXT NOT NULL,
  time INTEGER NOT NULL,
  billed INTEGER NOT NULL,
  -- The studio's increment when this was logged. A correction rounds the same way.
  increment_min INTEGER NOT NULL DEFAULT 15,
  billable INTEGER NOT NULL DEFAULT 1,
  invoice_id TEXT REFERENCES invoices(id) ON DELETE SET NULL
) STRICT;
CREATE INDEX time_project ON time_entries(project_id, day);
CREATE INDEX time_invoice ON time_entries(invoice_id);

CREATE TABLE milestones (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  amount INTEGER NOT NULL,
  position INTEGER NOT NULL,
  done INTEGER,
  invoice_id TEXT REFERENCES invoices(id) ON DELETE SET NULL
) STRICT;
CREATE INDEX milestones_project ON milestones(project_id, position);

CREATE TABLE invoices (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  number INTEGER NOT NULL UNIQUE,
  status TEXT NOT NULL DEFAULT 'draft',
  is_final INTEGER NOT NULL DEFAULT 0,
  -- How much of the first payment this invoice uses.
  upfront_used INTEGER NOT NULL DEFAULT 0,
  refund INTEGER NOT NULL DEFAULT 0,
  created INTEGER NOT NULL,
  sent INTEGER,
  paid INTEGER
) STRICT;
CREATE INDEX invoices_project ON invoices(project_id);

CREATE TABLE invoice_lines (
  invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
  position INTEGER NOT NULL,
  kind TEXT NOT NULL,
  text TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  amount INTEGER NOT NULL,
  PRIMARY KEY (invoice_id, position)
) STRICT, WITHOUT ROWID;

CREATE TABLE contract_templates (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  file TEXT NOT NULL REFERENCES files(id),
  fields TEXT NOT NULL DEFAULT '[]',
  archived INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE schedules (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  prefix TEXT NOT NULL
) STRICT;
CREATE INDEX schedules_project ON schedules(project_id);

CREATE TABLE schedule_rows (
  id TEXT PRIMARY KEY,
  schedule_id TEXT NOT NULL REFERENCES schedules(id) ON DELETE CASCADE,
  item_id TEXT REFERENCES items(id) ON DELETE SET NULL,
  position INTEGER NOT NULL,
  tag TEXT NOT NULL,
  name TEXT NOT NULL,
  location TEXT NOT NULL DEFAULT '',
  qty INTEGER NOT NULL DEFAULT 1,
  finish TEXT NOT NULL DEFAULT '',
  spec TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE INDEX schedule_rows_schedule ON schedule_rows(schedule_id, position);
CREATE INDEX schedule_rows_item ON schedule_rows(item_id);

CREATE TABLE revisions (
  schedule_id TEXT NOT NULL REFERENCES schedules(id) ON DELETE CASCADE,
  number INTEGER NOT NULL,
  issued INTEGER NOT NULL,
  by TEXT NOT NULL REFERENCES people(id),
  note TEXT NOT NULL,
  rows TEXT NOT NULL,
  changes TEXT NOT NULL,
  PRIMARY KEY (schedule_id, number)
) STRICT, WITHOUT ROWID;

-- Money in. Amounts are never edited: a mistake is removed and recorded again.
CREATE TABLE payments (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  -- upfront, proposal or invoice. target_id is the project, proposal or invoice.
  kind TEXT NOT NULL,
  target_id TEXT NOT NULL,
  amount INTEGER NOT NULL CHECK (amount > 0),
  note TEXT NOT NULL,
  day TEXT NOT NULL
) STRICT;
CREATE INDEX payments_target ON payments(target_id);
CREATE INDEX payments_project ON payments(project_id);

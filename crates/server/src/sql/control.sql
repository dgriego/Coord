-- Who can sign in, and which studio they reach. No client data lives here.
CREATE TABLE studios (
  id TEXT PRIMARY KEY,
  created INTEGER NOT NULL
) STRICT;

CREATE TABLE users (
  id TEXT PRIMARY KEY,
  studio_id TEXT NOT NULL REFERENCES studios(id) ON DELETE CASCADE,
  email TEXT NOT NULL UNIQUE COLLATE NOCASE,
  password_hash TEXT NOT NULL
) STRICT;
CREATE INDEX users_studio ON users(studio_id);

CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  studio_id TEXT NOT NULL,
  expires INTEGER NOT NULL
) STRICT;
CREATE INDEX sessions_user ON sessions(user_id);
CREATE INDEX sessions_expires ON sessions(expires);

CREATE TABLE invites (
  token_hash TEXT PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  studio_id TEXT NOT NULL REFERENCES studios(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  title TEXT NOT NULL,
  owner INTEGER NOT NULL,
  sees_costs INTEGER NOT NULL,
  expires INTEGER NOT NULL
) STRICT;
CREATE INDEX invites_studio ON invites(studio_id);

-- Share links for clients, vendors and contractors. Only the hash is stored.
CREATE TABLE links (
  id TEXT PRIMARY KEY,
  token_hash TEXT NOT NULL UNIQUE,
  studio_id TEXT NOT NULL REFERENCES studios(id) ON DELETE CASCADE,
  audience TEXT NOT NULL,
  -- The project for a client or contractor, the PO for a vendor.
  target_id TEXT NOT NULL,
  opened INTEGER,
  revoked INTEGER
) STRICT;
CREATE UNIQUE INDEX links_live ON links(studio_id, audience, target_id) WHERE revoked IS NULL;

CREATE TABLE attempts (
  key TEXT NOT NULL,
  at INTEGER NOT NULL
) STRICT;
CREATE INDEX attempts_key ON attempts(key, at);

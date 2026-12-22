CREATE TABLE registrations (
  id TEXT PRIMARY KEY,
  created INTEGER NOT NULL,
  expires INTEGER NOT NULL
) STRICT;

CREATE TABLE tokens (
  hash TEXT PRIMARY KEY,
  owner TEXT NOT NULL,
  scope TEXT NOT NULL,
  expires INTEGER NOT NULL
) STRICT;
CREATE INDEX tokens_owner ON tokens (owner);

CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  owner TEXT NOT NULL,
  context TEXT NOT NULL,
  state TEXT NOT NULL,
  skill TEXT NOT NULL,
  args TEXT NOT NULL,
  result TEXT NOT NULL,
  created INTEGER NOT NULL,
  updated INTEGER NOT NULL
) STRICT;
CREATE INDEX tasks_owner ON tasks (owner, updated DESC, id DESC);

CREATE TABLE counters (
  key TEXT PRIMARY KEY,
  total INTEGER NOT NULL,
  expires INTEGER NOT NULL
) STRICT;

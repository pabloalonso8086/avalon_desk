-- GitHub accounts used by the synchronization. Avalon stores only the login: the token is
-- asked to the GitHub CLI (`gh auth token -u <login>`) every time it is needed.
CREATE TABLE github_accounts (
    id         INTEGER PRIMARY KEY,
    label      TEXT NOT NULL,
    login      TEXT NOT NULL UNIQUE COLLATE NOCASE,
    is_default INTEGER NOT NULL DEFAULT 0
);

-- At most one default account.
CREATE UNIQUE INDEX idx_github_accounts_default ON github_accounts (is_default) WHERE is_default = 1;

-- Account used for every repo of a GitHub owner (user or organization), unless the repo
-- has its own.
CREATE TABLE github_owner_rules (
    owner      TEXT PRIMARY KEY COLLATE NOCASE,
    account_id INTEGER NOT NULL REFERENCES github_accounts (id) ON DELETE CASCADE
);

-- Account chosen for the repo. Null: the owner rule, or else the default account.
ALTER TABLE repos ADD COLUMN github_account_id INTEGER REFERENCES github_accounts (id) ON DELETE SET NULL;

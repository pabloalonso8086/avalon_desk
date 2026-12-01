-- Statuses of the SDD flow with Faro, epics without repo and the derived status of macros
-- (spec/data-model.md: "statuses", "epics", "Integración con Faro").
-- Runs with foreign keys off (db/mod.rs), so rebuilding epics does not cascade to macros.

-- Epics group changes (macros) of several repos: they no longer have a repo.
-- SQLite cannot drop a column used by a foreign key, so the table is rebuilt.
CREATE TABLE epics_new (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT    NOT NULL,
    slug       TEXT    NOT NULL UNIQUE,
    status_id  INTEGER NOT NULL REFERENCES statuses (id),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    closed_at  INTEGER,
    deadline   INTEGER,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE
);
INSERT INTO epics_new (id, name, slug, status_id, created_at, updated_at, closed_at, deadline, project_id)
    SELECT id, name, slug, status_id, created_at, updated_at, closed_at, deadline, project_id FROM epics;
DROP TABLE epics;
ALTER TABLE epics_new RENAME TO epics;
CREATE INDEX idx_epics_project_id ON epics (project_id);

-- Display order: the life cycle of a change.
ALTER TABLE statuses ADD COLUMN position INTEGER NOT NULL DEFAULT 0;

UPDATE statuses SET position = 1, priority = 70,
    description = 'A request or an idea being shaped in the notes. It has not been decided to start it.'
    WHERE name = 'Triage';
UPDATE statuses SET position = 2, priority = 79,
    description = 'It will be done. The issue exists and the spec is being written or is pending approval.'
    WHERE name = 'Backlog';
UPDATE statuses SET position = 3, priority = 99,
    description = 'A human reviewer has approved the spec and the change is being implemented.'
    WHERE name = 'In Progress';
UPDATE statuses SET position = 4, priority = 95,
    description = 'The implementation is finished (every task checked) and is being tested. There is no pull request yet.'
    WHERE name = 'Testing';
UPDATE statuses SET position = 5, priority = 90,
    description = 'The pull request to develop is open, pending review and merge.'
    WHERE name = 'Deploy Requested';
UPDATE statuses SET position = 6, priority = 10,
    description = 'The change is integrated into develop and its issue is closed.'
    WHERE name = 'Done';
INSERT INTO statuses (name, description, priority, position) VALUES
    ('Published', 'The change has reached main and has been archived.', 5, 7);
UPDATE statuses SET position = 8, priority = 80,
    description = 'Paused by decision.'
    WHERE name = 'Paused';
UPDATE statuses SET position = 9, priority = 89,
    description = 'Another development or a third-party response prevents progress.'
    WHERE name = 'Blocked';
UPDATE statuses SET position = 10, priority = 0,
    description = 'Canceled: it will not be developed, at least not with the current requirements.'
    WHERE name = 'Canceled';

-- Last status derived from Faro and GitHub. It is applied only when it changes, so the
-- manual statuses (Paused, Blocked) are not overwritten on every sync.
ALTER TABLE macros ADD COLUMN derived_status_id INTEGER REFERENCES statuses (id);

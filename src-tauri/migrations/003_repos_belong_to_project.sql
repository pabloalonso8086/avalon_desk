-- A repository belongs to exactly one project: it is created from that project and
-- can no longer be shared. Replaces the project_repos link table.
ALTER TABLE repos ADD COLUMN project_id INTEGER REFERENCES projects (id) ON DELETE CASCADE;

-- Existing links: each repo goes to the first project it was linked to.
UPDATE repos SET project_id = (
    SELECT pr.project_id FROM project_repos pr WHERE pr.repo_id = repos.id ORDER BY pr.id LIMIT 1
);

-- A repo without project cannot exist. Epics and macros that used one lose it (ON DELETE SET NULL).
DELETE FROM repos WHERE project_id IS NULL;

DROP TABLE project_repos;

CREATE INDEX idx_repos_project_id ON repos (project_id);

-- ADD COLUMN cannot add NOT NULL without a default, so the rule is enforced with triggers.
CREATE TRIGGER repos_project_required_insert BEFORE INSERT ON repos
WHEN NEW.project_id IS NULL
BEGIN
    SELECT RAISE(ABORT, 'repos.project_id is required');
END;

CREATE TRIGGER repos_project_required_update BEFORE UPDATE OF project_id ON repos
WHEN NEW.project_id IS NULL
BEGIN
    SELECT RAISE(ABORT, 'repos.project_id is required');
END;

-- Workspace of a project: its repos, with what each one is, so Claude Code can consult
-- them all (spec/data-model.md: "repos", "project_repos").

-- What the repo is in any workspace (frontend, api, docs…; see db/repos.rs ROLES) and a
-- short description of what to look for in it. Null: not given.
ALTER TABLE repos ADD COLUMN role TEXT;
ALTER TABLE repos ADD COLUMN description TEXT;

-- Other projects that use a repo. `repos.project_id` stays as its primary project: the
-- one it was created from, where the macros imported from GitHub go.
CREATE TABLE project_repos (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    repo_id    INTEGER NOT NULL REFERENCES repos (id) ON DELETE CASCADE,
    UNIQUE (project_id, repo_id)
);
CREATE INDEX idx_project_repos_repo_id ON project_repos (repo_id);

-- The primary project already has the repo: it is never linked again.
CREATE TRIGGER project_repos_not_primary BEFORE INSERT ON project_repos
WHEN EXISTS (SELECT 1 FROM repos WHERE id = NEW.repo_id AND project_id = NEW.project_id)
BEGIN
    SELECT RAISE(ABORT, 'project_repos: the repo already belongs to the project');
END;

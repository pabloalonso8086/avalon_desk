-- GitHub is the main source of truth for branches and issues; the database complements it.

-- 1 once the branch of the macro has been seen on GitHub. Only those macros are closed
-- when their branch disappears from GitHub (a local-only branch never closes its macro).
ALTER TABLE macros ADD COLUMN branch_on_github INTEGER NOT NULL DEFAULT 0;

-- 1 for the "Issues" macro of a repo: it holds the issues that have no branch.
ALTER TABLE macros ADD COLUMN github_issues INTEGER NOT NULL DEFAULT 0;

-- Number of the GitHub issue the task comes from, in the repo of its macro. Null for
-- tasks that do not come from an issue.
ALTER TABLE tasks ADD COLUMN github_issue INTEGER;

CREATE INDEX idx_macros_repo_branch ON macros (repo_id, branch);
CREATE INDEX idx_tasks_github_issue ON tasks (github_issue);

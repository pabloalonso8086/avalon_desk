-- What the ToDo list shows of a macro on GitHub, refreshed by every synchronization.

-- Logins assigned to the issue of the macro, comma separated. Null: none (or unknown).
ALTER TABLE macros ADD COLUMN issue_assignees TEXT;

-- Logins assigned to the open pull request of the branch, comma separated. Null: no open
-- pull request, or nobody assigned.
ALTER TABLE macros ADD COLUMN pr_assignees TEXT;

-- 1 while the Faro change of the branch is a draft (`borrador`): its spec waits for approval.
ALTER TABLE macros ADD COLUMN spec_pending INTEGER NOT NULL DEFAULT 0;

import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo } from "~/lib/api/repos";
import { ProjectRepoItem } from "./ProjectRepoItem";

/** Repositories of the project in the form. */
export function ProjectRepoList({
  repos,
  pathOf,
  onPathChange,
  accounts,
  accountOf,
  onAccountChange,
}: {
  repos: Repo[];
  pathOf: (repo: Repo) => string;
  onPathChange: (repoId: number, path: string) => void;
  accounts: GithubAccount[];
  accountOf: (repo: Repo) => number | null;
  onAccountChange: (repoId: number, accountId: number | null) => void;
}) {
  const t = useTranslation("projectRepoList");

  if (repos.length === 0) {
    return <p className="project-repo-list__empty">{t("empty")}</p>;
  }

  return (
    <ul className="project-repo-list">
      {repos.map((repo) => (
        <ProjectRepoItem
          key={repo.id}
          repo={repo}
          path={pathOf(repo)}
          onPathChange={(path) => onPathChange(repo.id, path)}
          accounts={accounts}
          accountId={accountOf(repo)}
          onAccountChange={(accountId) => onAccountChange(repo.id, accountId)}
        />
      ))}
    </ul>
  );
}

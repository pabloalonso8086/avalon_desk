import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo, RepoRole } from "~/lib/api/repos";
import { ProjectRepoItem } from "./ProjectRepoItem";

/** Repositories of the project in the form: its own and the ones added from other projects. */
export function ProjectRepoList({
  projectId,
  repos,
  pathOf,
  onPathChange,
  roleOf,
  onRoleChange,
  descriptionOf,
  onDescriptionChange,
  accounts,
  accountOf,
  onAccountChange,
  onUnlinked,
}: {
  projectId: number;
  repos: Repo[];
  pathOf: (repo: Repo) => string;
  onPathChange: (repoId: number, path: string) => void;
  roleOf: (repo: Repo) => RepoRole | null;
  onRoleChange: (repoId: number, role: RepoRole | null) => void;
  descriptionOf: (repo: Repo) => string;
  onDescriptionChange: (repoId: number, description: string) => void;
  accounts: GithubAccount[];
  accountOf: (repo: Repo) => number | null;
  onAccountChange: (repoId: number, accountId: number | null) => void;
  onUnlinked: (repoId: number) => void;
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
          projectId={projectId}
          repo={repo}
          path={pathOf(repo)}
          onPathChange={(path) => onPathChange(repo.id, path)}
          role={roleOf(repo)}
          onRoleChange={(role) => onRoleChange(repo.id, role)}
          description={descriptionOf(repo)}
          onDescriptionChange={(description) => onDescriptionChange(repo.id, description)}
          accounts={accounts}
          accountId={accountOf(repo)}
          onAccountChange={(accountId) => onAccountChange(repo.id, accountId)}
          onUnlinked={() => onUnlinked(repo.id)}
        />
      ))}
    </ul>
  );
}

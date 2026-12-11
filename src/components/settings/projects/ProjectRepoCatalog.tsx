import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo } from "~/lib/api/repos";
import { ProjectRepoCatalogRow } from "./ProjectRepoCatalogRow";

/**
 * Table of the project's repositories (its own and the ones added from other projects),
 * below the repository forms. Clicking a row loads the repo in the form to edit it.
 */
export function ProjectRepoCatalog({
  projectId,
  repos,
  accounts,
  selectedId,
  onSelect,
}: {
  projectId: number;
  repos: Repo[];
  accounts: GithubAccount[];
  selectedId: number | null;
  onSelect: (repo: Repo) => void;
}) {
  const t = useTranslation("projectRepoCatalog");

  if (repos.length === 0) {
    return <p className="catalog__empty project-repo-catalog">{t("empty")}</p>;
  }

  return (
    <table className="catalog__table project-repo-catalog">
      <thead>
        <tr>
          <th>{t("url")}</th>
          <th>{t("path")}</th>
          <th>{t("role")}</th>
          <th>{t("account")}</th>
          <th>{t("origin")}</th>
        </tr>
      </thead>
      <tbody>
        {repos.map((repo) => (
          <ProjectRepoCatalogRow
            key={repo.id}
            repo={repo}
            linked={repo.project_id !== projectId}
            account={accounts.find((account) => account.id === repo.github_account_id) ?? null}
            selected={repo.id === selectedId}
            onSelect={() => onSelect(repo)}
          />
        ))}
      </tbody>
    </table>
  );
}

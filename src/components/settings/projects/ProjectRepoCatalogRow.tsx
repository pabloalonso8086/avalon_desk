import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo } from "~/lib/api/repos";
import { isGithubUrl } from "~/lib/repoName";

/**
 * One repository of the project's table: URL, local path, role, GitHub account (only
 * `github.com` repos) and whether it is the project's own or added from another project.
 * Clicking it loads the repo in the form.
 */
export function ProjectRepoCatalogRow({
  repo,
  linked,
  account,
  selected,
  onSelect,
}: {
  repo: Repo;
  /** Added from another project. */
  linked: boolean;
  /** Account chosen for the repo; `null`: automatic. */
  account: GithubAccount | null;
  selected: boolean;
  onSelect: () => void;
}) {
  const t = useTranslation("projectRepoCatalogRow");
  const accountText = !isGithubUrl(repo.url) ? "" : account ? account.login : t("accountAuto");
  return (
    <tr
      className={selected ? "catalog__row catalog__row--selected" : "catalog__row"}
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(event) => {
        if (event.key === "Enter") onSelect();
      }}
    >
      <td className="project-repo-catalog__text" title={repo.url}>
        {repo.url}
      </td>
      <td className="project-repo-catalog__text" title={repo.path ?? undefined}>
        {repo.path ?? ""}
      </td>
      <td>{repo.role ? t(repo.role) : ""}</td>
      <td>{accountText}</td>
      <td>{linked ? t("linked") : t("own")}</td>
    </tr>
  );
}

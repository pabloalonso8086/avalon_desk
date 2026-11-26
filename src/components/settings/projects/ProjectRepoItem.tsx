import { GithubAccountSelect } from "~/components/form/GithubAccountSelect";
import { PathField } from "~/components/form/PathField";
import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo } from "~/lib/api/repos";
import { isGithubUrl } from "~/lib/repoName";
import { DetectAccountButton } from "./DetectAccountButton";

/**
 * A repository of the project: URL, editable local path and, for GitHub repos, the account
 * that synchronizes it (with "Detect"). Path and account are saved with the project.
 */
export function ProjectRepoItem({
  repo,
  path,
  onPathChange,
  accounts,
  accountId,
  onAccountChange,
}: {
  repo: Repo;
  path: string;
  onPathChange: (path: string) => void;
  accounts: GithubAccount[];
  /** Account chosen in the form. `null`: owner rule or default account. */
  accountId: number | null;
  onAccountChange: (accountId: number | null) => void;
}) {
  const t = useTranslation("projectRepoItem");
  return (
    <li className="project-repo-item">
      <span className="project-repo-item__url" title={repo.url}>
        {repo.url}
      </span>
      <PathField label={t("path")} value={path} onChange={onPathChange} />
      {isGithubUrl(repo.url) && (
        <div className="project-repo-item__account">
          <GithubAccountSelect
            label={t("account")}
            accounts={accounts}
            value={accountId}
            onChange={onAccountChange}
            emptyLabel={t("accountAuto")}
            hint={accounts.length === 0 ? t("noAccounts") : undefined}
          />
          <DetectAccountButton url={repo.url} disabled={accounts.length === 0} onDetected={onAccountChange} />
        </div>
      )}
    </li>
  );
}

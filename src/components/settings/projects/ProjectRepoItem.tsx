import { GithubAccountSelect } from "~/components/form/GithubAccountSelect";
import { PathField } from "~/components/form/PathField";
import { TextAreaField } from "~/components/form/TextAreaField";
import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import type { Repo, RepoRole } from "~/lib/api/repos";
import { isGithubUrl } from "~/lib/repoName";
import { DetectAccountButton } from "./DetectAccountButton";
import { RepoRoleSelect } from "./RepoRoleSelect";
import { UnlinkRepoButton } from "./UnlinkRepoButton";

/**
 * A repository of the project: URL, editable local path, role and description in the
 * workspace and, for GitHub repos, the account that synchronizes it (with "Detect"). These
 * belong to the repo and are saved with the project. A repo added from another project
 * says so and can be removed from this one ("Remove from project", saved right away).
 */
export function ProjectRepoItem({
  projectId,
  repo,
  path,
  onPathChange,
  role,
  onRoleChange,
  description,
  onDescriptionChange,
  accounts,
  accountId,
  onAccountChange,
  onUnlinked,
}: {
  projectId: number;
  repo: Repo;
  path: string;
  onPathChange: (path: string) => void;
  role: RepoRole | null;
  onRoleChange: (role: RepoRole | null) => void;
  description: string;
  onDescriptionChange: (description: string) => void;
  accounts: GithubAccount[];
  /** Account chosen in the form. `null`: owner rule or default account. */
  accountId: number | null;
  onAccountChange: (accountId: number | null) => void;
  onUnlinked: () => void;
}) {
  const t = useTranslation("projectRepoItem");
  const linked = repo.project_id !== projectId;
  return (
    <li className="project-repo-item">
      <span className="project-repo-item__url" title={repo.url}>
        {repo.url}
      </span>
      {linked && <p className="project-repo-item__linked">{t("linked")}</p>}
      <PathField label={t("path")} value={path} onChange={onPathChange} />
      <RepoRoleSelect value={role} onChange={onRoleChange} />
      <TextAreaField
        label={t("description")}
        value={description}
        onChange={onDescriptionChange}
        hint={t("descriptionHint")}
      />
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
      {linked && <UnlinkRepoButton projectId={projectId} repoId={repo.id} onUnlinked={onUnlinked} />}
    </li>
  );
}

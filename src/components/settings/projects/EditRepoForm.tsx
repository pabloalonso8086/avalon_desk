import { useState } from "react";
import { Button } from "~/components/form/Button";
import { FormMessage } from "~/components/form/FormMessage";
import { GithubAccountSelect } from "~/components/form/GithubAccountSelect";
import { PathField } from "~/components/form/PathField";
import { TextAreaField } from "~/components/form/TextAreaField";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { setRepoGithubAccount } from "~/lib/api/githubAccounts";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import { updateRepoDetails, updateRepoPath } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { isGithubUrl } from "~/lib/repoName";
import { DetectAccountButton } from "./DetectAccountButton";
import { RepoRoleSelect } from "./RepoRoleSelect";
import { UnlinkRepoButton } from "./UnlinkRepoButton";

type Message = { kind: "success" | "error"; text: string };

/**
 * Edits a repository of the project, chosen in its table: local path, role and description
 * in the workspace and, for GitHub repos, the account that synchronizes it (with "Detect").
 * The URL is shown but cannot be changed. "Update repository" saves it right away; "New
 * repository" goes back to the form to add one. A repo added from another project says so
 * and can be removed from this one ("Remove from project", saved right away).
 * The parent remounts it (via `key`) to load another repo.
 */
export function EditRepoForm({
  projectId,
  repo,
  accounts,
  onSaved,
  onClose,
  onUnlinked,
}: {
  projectId: number;
  repo: Repo;
  accounts: GithubAccount[];
  onSaved: (repo: Repo) => void;
  /** Back to the form to add a repository. */
  onClose: () => void;
  onUnlinked: () => void;
}) {
  const t = useTranslation("editRepoForm");
  const [path, setPath] = useState(repo.path ?? "");
  const [role, setRole] = useState(repo.role);
  const [description, setDescription] = useState(repo.description ?? "");
  const [accountId, setAccountId] = useState(repo.github_account_id);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);
  const linked = repo.project_id !== projectId;

  async function update() {
    setBusy(true);
    setMessage(null);
    try {
      const trimmedPath = path.trim();
      const trimmedDescription = description.trim();
      if (trimmedPath !== (repo.path ?? "")) await updateRepoPath(repo.id, trimmedPath);
      if (role !== repo.role || trimmedDescription !== (repo.description ?? "")) {
        await updateRepoDetails(repo.id, role, trimmedDescription);
      }
      if (accountId !== repo.github_account_id) await setRepoGithubAccount(repo.id, accountId);
      setMessage({ kind: "success", text: t("saved") });
      onSaved({
        ...repo,
        path: trimmedPath || null,
        role,
        description: trimmedDescription || null,
        github_account_id: accountId,
      });
    } catch (reason) {
      setMessage({ kind: "error", text: `${t("errorGeneric")} ${String(reason)}` });
    } finally {
      setBusy(false);
    }
  }

  return (
    <fieldset
      className="new-repo-form"
      onKeyDown={(event) => {
        // Enter only updates the repository; it must not submit the project form.
        if (event.key !== "Enter" || !(event.target instanceof HTMLInputElement)) return;
        event.preventDefault();
        if (!busy) void update();
      }}
    >
      <legend className="new-repo-form__title">{t("title")}</legend>
      <TextField label={t("url")} value={repo.url} onChange={() => {}} disabled />
      {linked && <p className="edit-repo-form__linked">{t("linked")}</p>}
      <PathField label={t("path")} value={path} onChange={setPath} />
      <RepoRoleSelect value={role} onChange={setRole} />
      <TextAreaField label={t("description")} value={description} onChange={setDescription} hint={t("descriptionHint")} />
      {isGithubUrl(repo.url) && (
        <div className="edit-repo-form__account">
          <GithubAccountSelect
            label={t("account")}
            accounts={accounts}
            value={accountId}
            onChange={setAccountId}
            emptyLabel={t("accountAuto")}
            hint={accounts.length === 0 ? t("noAccounts") : undefined}
          />
          <DetectAccountButton url={repo.url} disabled={accounts.length === 0} onDetected={setAccountId} />
        </div>
      )}
      <div className="form-actions">
        <Button label={t("update")} variant="secondary" disabled={busy} onClick={() => void update()} />
        <Button label={t("new")} variant="secondary" disabled={busy} onClick={onClose} />
      </div>
      {message && <FormMessage kind={message.kind} text={message.text} />}
      {linked && <UnlinkRepoButton projectId={projectId} repoId={repo.id} onUnlinked={onUnlinked} />}
    </fieldset>
  );
}

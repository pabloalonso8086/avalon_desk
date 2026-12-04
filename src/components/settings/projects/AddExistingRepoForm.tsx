import { useEffect, useState } from "react";
import { Button } from "~/components/form/Button";
import { FormField } from "~/components/form/FormField";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { linkRepo, listLinkableRepos } from "~/lib/api/repos";
import type { LinkableRepo } from "~/lib/api/repos";

/**
 * Adds to the project a repository of another project (its workspace). Saved right away.
 * Lists the repositories the project does not use yet, with the name of their project.
 * `reload` changes when the project's repositories change, to list them again.
 */
export function AddExistingRepoForm({
  projectId,
  reload,
  onLinked,
}: {
  projectId: number;
  reload: number;
  onLinked: () => void;
}) {
  const t = useTranslation("addExistingRepoForm");
  const [repos, setRepos] = useState<LinkableRepo[]>([]);
  const [repoId, setRepoId] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    listLinkableRepos(projectId)
      .then((list) => {
        if (cancelled) return;
        setRepos(list);
        setRepoId((current) => (list.some((repo) => repo.id === current) ? current : null));
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(`${t("errorLoad")} ${String(reason)}`);
      });
    return () => {
      cancelled = true;
    };
  }, [projectId, reload, t]);

  function message(code: string): string {
    if (code === "repo_already_in_project") return t("errorAlreadyIn");
    return `${t("errorGeneric")} ${code}`;
  }

  async function add() {
    if (repoId === null) return;
    setBusy(true);
    setError(null);
    try {
      await linkRepo(projectId, repoId);
      setRepoId(null);
      onLinked();
    } catch (reason) {
      setError(message(String(reason)));
    } finally {
      setBusy(false);
    }
  }

  return (
    <fieldset className="new-repo-form">
      <legend className="new-repo-form__title">{t("title")}</legend>
      <FormField label={t("repo")} hint={repos.length === 0 ? t("noneLeft") : t("hint")}>
        <select
          className="form-input"
          value={repoId ?? ""}
          disabled={repos.length === 0}
          onChange={(event) => setRepoId(event.target.value === "" ? null : Number(event.target.value))}
        >
          <option value="">{t("choose")}</option>
          {repos.map((repo) => (
            <option key={repo.id} value={repo.id}>
              {`${repo.url} (${repo.project_name})`}
            </option>
          ))}
        </select>
      </FormField>
      <div className="form-actions">
        <Button label={t("add")} variant="secondary" disabled={busy || repoId === null} onClick={() => void add()} />
      </div>
      {error && <FormMessage kind="error" text={error} />}
    </fieldset>
  );
}

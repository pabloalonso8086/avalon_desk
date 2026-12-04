import { useState } from "react";
import { Button } from "~/components/form/Button";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { unlinkRepo } from "~/lib/api/repos";

/**
 * Removes from the project a repo added from another project. Saved right away. It cannot
 * while macros of the project use the repo (`repo_in_use`).
 */
export function UnlinkRepoButton({
  projectId,
  repoId,
  onUnlinked,
}: {
  projectId: number;
  repoId: number;
  onUnlinked: () => void;
}) {
  const t = useTranslation("unlinkRepoButton");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function message(code: string): string {
    if (code === "repo_in_use") return t("errorInUse");
    if (code === "repo_primary_project") return t("errorPrimary");
    return `${t("errorGeneric")} ${code}`;
  }

  async function unlink() {
    setBusy(true);
    setError(null);
    try {
      await unlinkRepo(projectId, repoId);
      onUnlinked();
    } catch (reason) {
      setError(message(String(reason)));
      setBusy(false);
    }
  }

  return (
    <div className="unlink-repo-button">
      <Button label={t("remove")} variant="secondary" disabled={busy} onClick={() => void unlink()} />
      {error && <FormMessage kind="error" text={error} />}
    </div>
  );
}

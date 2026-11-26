import { useEffect, useState } from "react";
import { FormField } from "~/components/form/FormField";
import { useTranslation } from "~/i18n";
import { isMainBranch, listBranches } from "~/lib/api/git";
import { getSettings } from "~/lib/api/settings";
import type { Branch } from "~/lib/api/git";

type Result = { path: string; branches: Branch[] } | { path: string; error: string };

/**
 * Branch of a macro, chosen among the local and remote branches of its repo (listed
 * with git in the repo's local folder). Disabled without repo or without local folder.
 * A stored branch that git no longer lists is kept as an option.
 * With "Hide main branches" on (Settings > General), `main`, `develop` and `master` are
 * not listed, so they cannot be chosen.
 */
export function BranchSelect({
  label,
  hasRepo,
  repoPath,
  value,
  onChange,
}: {
  label: string;
  hasRepo: boolean;
  repoPath: string | null;
  value: string;
  onChange: (branch: string) => void;
}) {
  const t = useTranslation("branchSelect");
  const [result, setResult] = useState<Result | null>(null);

  useEffect(() => {
    if (!repoPath) return;
    let cancelled = false;
    Promise.all([listBranches(repoPath), getSettings()])
      .then(([branches, settings]) => {
        if (cancelled) return;
        const hide = settings.general.hide_main_branches;
        setResult({ path: repoPath, branches: hide ? branches.filter((b) => !isMainBranch(b.name)) : branches });
      })
      .catch((error: unknown) => {
        if (!cancelled) setResult({ path: repoPath, error: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [repoPath]);

  // Results of another repo are ignored while the new list loads.
  const current = result && result.path === repoPath ? result : null;
  const loading = repoPath !== null && current === null;
  const branches = current && "branches" in current ? current.branches : [];
  const listed = branches.some((branch) => branch.name === value);

  let hint: string | undefined;
  if (!hasRepo) hint = t("noRepo");
  else if (!repoPath) hint = t("noPath");
  else if (loading) hint = t("loading");
  else if (current && "error" in current) hint = `${t("loadError")} ${current.error}`;

  return (
    <FormField label={label} hint={hint}>
      <select
        className="form-input"
        disabled={!hasRepo || !repoPath || loading}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        <option value="">{t("none")}</option>
        {value && !listed && <option value={value}>{value}</option>}
        {branches.map((branch) => (
          <option key={branch.name} value={branch.name}>
            {branch.local ? branch.name : `${branch.name} (${t("remoteOnly")})`}
          </option>
        ))}
      </select>
    </FormField>
  );
}

import { FormField } from "~/components/form/FormField";
import { useTranslation } from "~/i18n";
import type { Repo } from "~/lib/api/repos";

/** Repo of an epic or macro, chosen among those of its project. Optional. */
export function RepoSelect({
  label,
  repos,
  value,
  onChange,
}: {
  label: string;
  repos: Repo[];
  value: number | null;
  onChange: (repoId: number | null) => void;
}) {
  const t = useTranslation("repoSelect");
  return (
    <FormField label={label} hint={repos.length === 0 ? t("noRepos") : undefined}>
      <select
        className="form-input"
        value={value ?? ""}
        onChange={(event) => onChange(event.target.value ? Number(event.target.value) : null)}
      >
        <option value="">{t("none")}</option>
        {repos.map((repo) => (
          <option key={repo.id} value={repo.id}>
            {repo.url}
          </option>
        ))}
      </select>
    </FormField>
  );
}

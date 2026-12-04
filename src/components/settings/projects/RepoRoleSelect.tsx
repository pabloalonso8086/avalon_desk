import { FormField } from "~/components/form/FormField";
import { useTranslation } from "~/i18n";
import { REPO_ROLES } from "~/lib/api/repos";
import type { RepoRole } from "~/lib/api/repos";

/** Dropdown with what a repo is in the workspace (`REPO_ROLES`), or "not set" (`null`). */
export function RepoRoleSelect({
  value,
  onChange,
}: {
  value: RepoRole | null;
  onChange: (role: RepoRole | null) => void;
}) {
  const t = useTranslation("repoRoleSelect");
  return (
    <FormField label={t("label")} hint={t("hint")}>
      <select
        className="form-input"
        value={value ?? ""}
        onChange={(event) => onChange(event.target.value === "" ? null : (event.target.value as RepoRole))}
      >
        <option value="">{t("none")}</option>
        {REPO_ROLES.map((role) => (
          <option key={role} value={role}>
            {t(role)}
          </option>
        ))}
      </select>
    </FormField>
  );
}

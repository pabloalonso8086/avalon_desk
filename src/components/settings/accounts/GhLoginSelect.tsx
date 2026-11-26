import { FormField } from "~/components/form/FormField";
import { useTranslation } from "~/i18n";
import type { GhLogin } from "~/lib/api/githubAccounts";

/** Dropdown of the accounts logged in to `gh` that are not in Avalon yet. */
export function GhLoginSelect({
  label,
  logins,
  value,
  onChange,
  disabled,
}: {
  label: string;
  logins: GhLogin[];
  value: string;
  onChange: (login: string) => void;
  disabled?: boolean;
}) {
  const t = useTranslation("ghLoginSelect");

  function text(login: GhLogin): string {
    const notes = [login.active ? t("active") : "", login.valid ? "" : t("invalid")].filter(Boolean);
    return notes.length > 0 ? `${login.login} (${notes.join(", ")})` : login.login;
  }

  return (
    <FormField label={label}>
      <select
        className="form-input"
        value={value}
        disabled={disabled}
        onChange={(event) => onChange(event.target.value)}
      >
        {logins.length === 0 && <option value="">{t("none")}</option>}
        {logins.map((login) => (
          <option key={login.login} value={login.login}>
            {text(login)}
          </option>
        ))}
      </select>
    </FormField>
  );
}

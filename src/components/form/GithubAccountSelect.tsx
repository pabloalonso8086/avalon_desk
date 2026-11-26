import { FormField } from "./FormField";
import type { GithubAccount } from "~/lib/api/githubAccounts";

/**
 * GitHub account dropdown. Shows the label and the login of each account (user data).
 * With `emptyLabel`, it adds a first option for "no account" (`null`).
 * Receives already-translated texts; it has no texts of its own.
 */
export function GithubAccountSelect({
  label,
  accounts,
  value,
  onChange,
  emptyLabel,
  hint,
  disabled,
}: {
  label: string;
  accounts: GithubAccount[];
  value: number | null;
  onChange: (accountId: number | null) => void;
  emptyLabel?: string;
  hint?: string;
  disabled?: boolean;
}) {
  return (
    <FormField label={label} hint={hint}>
      <select
        className="form-input"
        disabled={disabled}
        value={value ?? ""}
        onChange={(event) => onChange(event.target.value === "" ? null : Number(event.target.value))}
      >
        {emptyLabel !== undefined && <option value="">{emptyLabel}</option>}
        {accounts.map((account) => (
          <option key={account.id} value={account.id}>
            {account.label === account.login ? account.login : `${account.label} (${account.login})`}
          </option>
        ))}
      </select>
    </FormField>
  );
}

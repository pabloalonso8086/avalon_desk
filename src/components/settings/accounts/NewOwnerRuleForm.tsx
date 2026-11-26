import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { GithubAccountSelect } from "~/components/form/GithubAccountSelect";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import type { GithubAccount } from "~/lib/api/githubAccounts";

/** Adds (or replaces) the rule of an owner. Needs at least one account. */
export function NewOwnerRuleForm({
  accounts,
  busy,
  onAdd,
}: {
  accounts: GithubAccount[];
  busy: boolean;
  /** Resolves `true` if the rule was saved (the form is then emptied). */
  onAdd: (owner: string, accountId: number) => Promise<boolean>;
}) {
  const t = useTranslation("newOwnerRuleForm");
  const [owner, setOwner] = useState("");
  const [accountId, setAccountId] = useState<number | null>(accounts[0]?.id ?? null);

  useEffect(() => {
    if (!accounts.some((account) => account.id === accountId)) setAccountId(accounts[0]?.id ?? null);
  }, [accounts, accountId]);

  async function add(event: FormEvent) {
    event.preventDefault();
    if (!owner.trim() || accountId === null) return;
    if (await onAdd(owner.trim(), accountId)) setOwner("");
  }

  if (accounts.length === 0) {
    return <p className="accounts-settings__note">{t("noAccounts")}</p>;
  }

  return (
    <form className="new-owner-rule-form" onSubmit={(event) => void add(event)}>
      <span className="new-owner-rule-form__title">{t("title")}</span>
      <div className="form-grid">
        <TextField label={t("owner")} value={owner} onChange={setOwner} hint={t("ownerHint")} />
        <GithubAccountSelect label={t("account")} accounts={accounts} value={accountId} onChange={setAccountId} />
      </div>
      <div className="form-actions">
        <Button type="submit" label={t("add")} disabled={busy || !owner.trim() || accountId === null} />
      </div>
    </form>
  );
}

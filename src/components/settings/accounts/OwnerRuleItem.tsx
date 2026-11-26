import { Button } from "~/components/form/Button";
import { GithubAccountSelect } from "~/components/form/GithubAccountSelect";
import { useTranslation } from "~/i18n";
import type { GithubAccount, OwnerRule } from "~/lib/api/githubAccounts";

/** A rule: the owner (user data) and its account, which can be changed or removed. */
export function OwnerRuleItem({
  rule,
  accounts,
  busy,
  onChange,
  onRemove,
}: {
  rule: OwnerRule;
  accounts: GithubAccount[];
  busy: boolean;
  onChange: (accountId: number) => void;
  onRemove: () => void;
}) {
  const t = useTranslation("ownerRuleItem");
  return (
    <li className="owner-rule-item">
      <span className="owner-rule-item__owner" title={rule.owner}>
        {rule.owner}
      </span>
      <GithubAccountSelect
        label={t("account")}
        accounts={accounts}
        value={rule.account_id}
        disabled={busy}
        onChange={(accountId) => {
          if (accountId !== null) onChange(accountId);
        }}
      />
      <Button variant="secondary" label={t("remove")} onClick={onRemove} disabled={busy} />
    </li>
  );
}

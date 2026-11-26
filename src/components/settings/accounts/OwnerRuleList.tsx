import { useTranslation } from "~/i18n";
import type { GithubAccount, OwnerRule } from "~/lib/api/githubAccounts";
import { OwnerRuleItem } from "./OwnerRuleItem";

/** Rules owner → account. */
export function OwnerRuleList({
  rules,
  accounts,
  busy,
  onChange,
  onRemove,
}: {
  rules: OwnerRule[];
  accounts: GithubAccount[];
  busy: boolean;
  onChange: (owner: string, accountId: number) => void;
  onRemove: (owner: string) => void;
}) {
  const t = useTranslation("ownerRuleList");
  if (rules.length === 0) {
    return <p className="accounts-settings__note">{t("empty")}</p>;
  }
  return (
    <ul className="owner-rule-list">
      {rules.map((rule) => (
        <OwnerRuleItem
          key={rule.owner}
          rule={rule}
          accounts={accounts}
          busy={busy}
          onChange={(accountId) => onChange(rule.owner, accountId)}
          onRemove={() => onRemove(rule.owner)}
        />
      ))}
    </ul>
  );
}

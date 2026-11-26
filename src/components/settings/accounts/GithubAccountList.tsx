import { useTranslation } from "~/i18n";
import type { AccountCheck, GithubAccount } from "~/lib/api/githubAccounts";
import { GithubAccountItem } from "./GithubAccountItem";

/** Accounts of Avalon, with their status. */
export function GithubAccountList({
  accounts,
  checks,
  syncErrors,
  busy,
  onVerify,
  onMakeDefault,
  onRemove,
}: {
  accounts: GithubAccount[];
  /** Last check of each account, by login. Missing: being checked. */
  checks: Record<string, AccountCheck | undefined>;
  /** Last synchronization error of each account, by login in lowercase. */
  syncErrors: Record<string, string | undefined>;
  busy: boolean;
  onVerify: (account: GithubAccount) => void;
  onMakeDefault: (account: GithubAccount) => void;
  onRemove: (account: GithubAccount) => void;
}) {
  const t = useTranslation("githubAccountList");
  if (accounts.length === 0) {
    return <p className="accounts-settings__note">{t("empty")}</p>;
  }
  return (
    <ul className="github-account-list">
      {accounts.map((account) => (
        <GithubAccountItem
          key={account.id}
          account={account}
          check={checks[account.login]}
          syncError={syncErrors[account.login.toLowerCase()]}
          busy={busy}
          onVerify={() => onVerify(account)}
          onMakeDefault={() => onMakeDefault(account)}
          onRemove={() => onRemove(account)}
        />
      ))}
    </ul>
  );
}

import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";
import type { AccountCheck, GithubAccount } from "~/lib/api/githubAccounts";
import { GithubAccountAvatar } from "./GithubAccountAvatar";
import { GithubAccountStatus } from "./GithubAccountStatus";

/**
 * An account of the list: avatar, label, login (and GitHub name), status and actions
 * (check again, make it the default one, remove it from Avalon). `syncError`: the last
 * synchronization failed with this account (marked in the danger color).
 */
export function GithubAccountItem({
  account,
  check,
  syncError,
  busy,
  onVerify,
  onMakeDefault,
  onRemove,
}: {
  account: GithubAccount;
  check: AccountCheck | undefined;
  syncError?: string;
  busy: boolean;
  onVerify: () => void;
  onMakeDefault: () => void;
  onRemove: () => void;
}) {
  const t = useTranslation("githubAccountItem");
  const name = check?.name ? ` · ${check.name}` : "";
  return (
    <li className={syncError ? "github-account-item github-account-item--error" : "github-account-item"}>
      <GithubAccountAvatar url={check?.avatar_url ?? null} />
      <div className="github-account-item__text">
        <div className="github-account-item__label">
          {account.label}
          {account.is_default && <span className="github-account-item__badge">{t("default")}</span>}
        </div>
        <div className="github-account-item__login">{`@${account.login}${name}`}</div>
        <GithubAccountStatus check={check} />
        {syncError && (
          <span className="github-account-item__sync-error" title={syncError}>
            {t("syncFailed")}
          </span>
        )}
      </div>
      <div className="github-account-item__actions">
        <Button variant="secondary" label={t("verify")} onClick={onVerify} disabled={busy || !check} />
        {!account.is_default && (
          <Button variant="secondary" label={t("makeDefault")} onClick={onMakeDefault} disabled={busy} />
        )}
        <Button variant="secondary" label={t("remove")} onClick={onRemove} disabled={busy} />
      </div>
    </li>
  );
}

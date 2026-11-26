import { useTranslation } from "~/i18n";
import type { AccountCheck } from "~/lib/api/githubAccounts";

/**
 * Result of checking an account, in words: valid, or why it does not work (in the
 * danger color). `undefined` while it is being checked. The tooltip lists the scopes.
 */
export function GithubAccountStatus({ check }: { check: AccountCheck | undefined }) {
  const t = useTranslation("githubAccountStatus");
  if (!check) {
    return <span className="github-account-status">{t("checking")}</span>;
  }
  const ok = check.status === "valid";
  let text = t(check.status);
  if (check.status === "error" && check.message) text = `${text} ${check.message}`;
  return (
    <span
      className={`github-account-status github-account-status--${ok ? "ok" : "error"}`}
      title={check.scopes ?? undefined}
    >
      {text}
    </span>
  );
}

import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { FormMessage } from "~/components/form/FormMessage";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { ERROR_ACCOUNT_EXISTS, ERROR_LOGIN_UNSUPPORTED, addGithubAccount, openGhLogin } from "~/lib/api/githubAccounts";
import type { GhLogin, GithubAccount } from "~/lib/api/githubAccounts";
import { GhLoginSelect } from "./GhLoginSelect";

/**
 * Adds an account logged in to `gh`. To use another GitHub account, "Log in with gh…"
 * opens a console with `gh auth login`; after finishing there, "Refresh" lists it.
 */
export function NewGithubAccountForm({
  logins,
  loadingLogins,
  onRefresh,
  onAdded,
}: {
  /** Accounts logged in to `gh` that are not in Avalon yet. */
  logins: GhLogin[];
  loadingLogins: boolean;
  onRefresh: () => void;
  onAdded: (account: GithubAccount) => void;
}) {
  const t = useTranslation("newGithubAccountForm");
  const [login, setLogin] = useState("");
  const [label, setLabel] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Keeps selected a login that is in the list.
  useEffect(() => {
    if (!logins.some((known) => known.login === login)) setLogin(logins[0]?.login ?? "");
  }, [logins, login]);

  function errorText(code: string): string {
    if (code === ERROR_ACCOUNT_EXISTS) return t("errorExists");
    if (code === ERROR_LOGIN_UNSUPPORTED) return t("loginUnsupported");
    return `${t("errorGeneric")} ${code}`;
  }

  async function add(event: FormEvent) {
    event.preventDefault();
    if (!login) return;
    setBusy(true);
    setError(null);
    try {
      const account = await addGithubAccount(label, login);
      setLabel("");
      onAdded(account);
    } catch (reason) {
      setError(errorText(String(reason)));
    } finally {
      setBusy(false);
    }
  }

  function ghLogin() {
    setError(null);
    openGhLogin().catch((reason: unknown) => setError(errorText(String(reason))));
  }

  return (
    <form className="new-github-account-form" onSubmit={(event) => void add(event)}>
      <span className="new-github-account-form__title">{t("title")}</span>
      <div className="form-grid">
        <GhLoginSelect label={t("login")} logins={logins} value={login} onChange={setLogin} disabled={loadingLogins} />
        <TextField label={t("label")} value={label} onChange={setLabel} hint={t("labelHint")} />
      </div>
      <p className="accounts-settings__note">{t("loginHint")}</p>
      <div className="form-actions">
        <Button type="submit" label={t("add")} disabled={busy || !login} />
        <Button variant="secondary" label={t("ghLogin")} onClick={ghLogin} />
        <Button variant="secondary" label={t("refresh")} onClick={onRefresh} disabled={loadingLogins} />
      </div>
      {error && <FormMessage kind="error" text={error} />}
    </form>
  );
}

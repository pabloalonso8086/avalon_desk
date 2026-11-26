import { useCallback, useEffect, useMemo, useState } from "react";
import { FormMessage } from "~/components/form/FormMessage";
import { useGithubSync } from "~/components/github/GithubSyncProvider";
import { useTranslation } from "~/i18n";
import {
  deleteGithubOwnerRule,
  listGhLogins,
  listGithubAccounts,
  listGithubOwnerRules,
  removeGithubAccount,
  setDefaultGithubAccount,
  setGithubOwnerRule,
  verifyGithubAccount,
} from "~/lib/api/githubAccounts";
import type { AccountCheck, GhLogin, GithubAccount, OwnerRule } from "~/lib/api/githubAccounts";
import { GithubAccountList } from "./GithubAccountList";
import { NewGithubAccountForm } from "./NewGithubAccountForm";
import { NewOwnerRuleForm } from "./NewOwnerRuleForm";
import { OwnerRuleList } from "./OwnerRuleList";

/**
 * "Accounts" setting: GitHub accounts used by the synchronization (github.com only), and
 * the rules that give an account to every repo of an owner. Stored in the database;
 * every change is saved at once. The tokens stay in the GitHub CLI (`gh`).
 */
export function AccountsSettings() {
  const t = useTranslation("accountsSettings");
  const { errors } = useGithubSync();
  const [accounts, setAccounts] = useState<GithubAccount[]>([]);
  const [rules, setRules] = useState<OwnerRule[]>([]);
  const [logins, setLogins] = useState<GhLogin[]>([]);
  const [loadingLogins, setLoadingLogins] = useState(true);
  const [checks, setChecks] = useState<Record<string, AccountCheck | undefined>>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const verify = useCallback((login: string) => {
    setChecks((current) => ({ ...current, [login]: undefined }));
    verifyGithubAccount(login)
      .then((check) => setChecks((current) => ({ ...current, [login]: check })))
      .catch((reason: unknown) =>
        setChecks((current) => ({
          ...current,
          [login]: { status: "error", name: null, avatar_url: null, scopes: null, message: String(reason) },
        })),
      );
  }, []);

  const refreshLogins = useCallback(() => {
    setLoadingLogins(true);
    listGhLogins()
      .then(setLogins)
      .catch((reason: unknown) => setError(`${t("loginsError")} ${String(reason)}`))
      .finally(() => setLoadingLogins(false));
  }, [t]);

  useEffect(() => {
    let cancelled = false;
    Promise.all([listGithubAccounts(), listGithubOwnerRules()])
      .then(([accountList, ruleList]) => {
        if (cancelled) return;
        setAccounts(accountList);
        setRules(ruleList);
        for (const account of accountList) verify(account.login);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(`${t("loadError")} ${String(reason)}`);
      });
    refreshLogins();
    return () => {
      cancelled = true;
    };
  }, [t, verify, refreshLogins]);

  /** Runs a change and reloads accounts and rules (a change can affect both). */
  async function change(action: () => Promise<unknown>): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      await action();
      const [accountList, ruleList] = await Promise.all([listGithubAccounts(), listGithubOwnerRules()]);
      setAccounts(accountList);
      setRules(ruleList);
      return true;
    } catch (reason) {
      setError(`${t("saveError")} ${String(reason)}`);
      return false;
    } finally {
      setBusy(false);
    }
  }

  // Logins of `gh` not added yet.
  const available = useMemo(
    () => logins.filter((login) => !accounts.some((account) => account.login.toLowerCase() === login.login.toLowerCase())),
    [logins, accounts],
  );

  // Errors of the last synchronization, by account: lines "owner/repo (login): message".
  const syncErrors = useMemo(() => {
    const byLogin: Record<string, string | undefined> = {};
    for (const text of errors.values()) {
      for (const line of text.split("\n")) {
        const login = /^\S+ \(([^)]+)\): /.exec(line)?.[1]?.toLowerCase();
        if (login) byLogin[login] = byLogin[login] ? `${byLogin[login]}\n${line}` : line;
      }
    }
    return byLogin;
  }, [errors]);

  return (
    <div className="settings-panel">
      <section className="accounts-settings">
        <h2 className="settings-panel__title">{t("title")}</h2>
        <p className="accounts-settings__note">{t("intro")}</p>
        <GithubAccountList
          accounts={accounts}
          checks={checks}
          syncErrors={syncErrors}
          busy={busy}
          onVerify={(account) => verify(account.login)}
          onMakeDefault={(account) => void change(() => setDefaultGithubAccount(account.id))}
          onRemove={(account) => void change(() => removeGithubAccount(account.id))}
        />
        <NewGithubAccountForm
          logins={available}
          loadingLogins={loadingLogins}
          onRefresh={refreshLogins}
          onAdded={(account) => {
            void change(async () => {});
            verify(account.login);
          }}
        />

        <h3 className="accounts-settings__section">{t("rulesTitle")}</h3>
        <p className="accounts-settings__note">{t("rulesIntro")}</p>
        <OwnerRuleList
          rules={rules}
          accounts={accounts}
          busy={busy}
          onChange={(owner, accountId) => void change(() => setGithubOwnerRule(owner, accountId))}
          onRemove={(owner) => void change(() => deleteGithubOwnerRule(owner))}
        />
        <NewOwnerRuleForm
          accounts={accounts}
          busy={busy}
          onAdd={(owner, accountId) => change(() => setGithubOwnerRule(owner, accountId))}
        />
        {error && <FormMessage kind="error" text={error} />}
      </section>
    </div>
  );
}

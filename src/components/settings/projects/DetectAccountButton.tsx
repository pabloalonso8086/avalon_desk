import { useState } from "react";
import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";
import { detectRepoGithubAccount } from "~/lib/api/githubAccounts";

/**
 * "Detect" button of a GitHub repo: tries every account (the default one first) and
 * chooses the first that can read the repo. Says it when no account can.
 */
export function DetectAccountButton({
  url,
  disabled,
  onDetected,
}: {
  url: string;
  disabled?: boolean;
  onDetected: (accountId: number) => void;
}) {
  const t = useTranslation("detectAccountButton");
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<{ ok: boolean; text: string } | null>(null);

  async function detect() {
    setBusy(true);
    setResult(null);
    try {
      const accountId = await detectRepoGithubAccount(url);
      if (accountId === null) {
        setResult({ ok: false, text: t("none") });
      } else {
        onDetected(accountId);
        setResult({ ok: true, text: t("found") });
      }
    } catch (reason) {
      setResult({ ok: false, text: `${t("error")} ${String(reason)}` });
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="detect-account-button">
      <Button
        variant="secondary"
        label={busy ? t("detecting") : t("detect")}
        onClick={() => void detect()}
        disabled={disabled || busy}
      />
      {result && (
        <span
          className={`detect-account-button__result detect-account-button__result--${result.ok ? "ok" : "error"}`}
        >
          {result.text}
        </span>
      )}
    </div>
  );
}

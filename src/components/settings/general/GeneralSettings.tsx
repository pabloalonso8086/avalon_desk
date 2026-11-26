import { useEffect, useState } from "react";
import { CheckboxField } from "~/components/form/CheckboxField";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { getSettings, setHideMainBranches } from "~/lib/api/settings";

/**
 * "General" setting. Stored in `settings.json` (`general`).
 * Each option is saved as soon as it changes.
 */
export function GeneralSettings() {
  const t = useTranslation("generalSettings");
  const [hideMainBranches, setHide] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    getSettings()
      .then((settings) => {
        if (!cancelled) setHide(settings.general.hide_main_branches);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(`${t("loadError")} ${String(reason)}`);
      });
    return () => {
      cancelled = true;
    };
  }, [t]);

  function changeHide(next: boolean) {
    const previous = hideMainBranches;
    setHide(next);
    setError(null);
    setHideMainBranches(next)
      .then((stored) => {
        if (stored !== null) setHide(stored);
      })
      .catch((reason: unknown) => {
        setHide(previous);
        setError(`${t("saveError")} ${String(reason)}`);
      });
  }

  return (
    <div className="settings-panel">
      <section className="general-settings">
        <h2 className="settings-panel__title">{t("title")}</h2>
        <CheckboxField
          label={t("hideMainBranches")}
          checked={hideMainBranches ?? false}
          disabled={hideMainBranches === null}
          onChange={changeHide}
        />
        {error && <FormMessage kind="error" text={error} />}
      </section>
    </div>
  );
}

import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";

/**
 * Epic of a macro in its popup (read-only). A macro without epic gets a button to create
 * one: the macro goes inside it as soon as it is created.
 */
export function MacroEpicField({
  epicName,
  onCreate,
  disabled,
}: {
  /** Null: the macro hangs directly from the project. */
  epicName: string | null;
  onCreate?: () => void;
  disabled?: boolean;
}) {
  const t = useTranslation("macroEpicField");
  return (
    <div className="macro-epic-field">
      <span className="form-field__label">{t("label")}</span>
      <div className="macro-epic-field__value">
        {epicName ? (
          <span className="macro-epic-field__name" title={epicName}>
            {epicName}
          </span>
        ) : (
          <>
            <span className="macro-epic-field__none">{t("none")}</span>
            {onCreate && <Button variant="secondary" label={t("create")} onClick={onCreate} disabled={disabled} />}
          </>
        )}
      </div>
    </div>
  );
}

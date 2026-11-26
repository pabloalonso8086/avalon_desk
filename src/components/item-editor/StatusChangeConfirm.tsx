import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";

/**
 * Asks before changing the status of an item with lower items: all of them will take the
 * new status too. Cancelling changes nothing. The status name is not translated.
 */
export function StatusChangeConfirm({
  statusName,
  onConfirm,
  onCancel,
}: {
  statusName: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const t = useTranslation("statusChangeConfirm");
  return (
    <div className="status-change-confirm" role="alert">
      <p className="status-change-confirm__text">
        {t("message")} <strong>{statusName}</strong>.
      </p>
      <p className="status-change-confirm__text">{t("question")}</p>
      <div className="form-actions">
        <Button label={t("confirm")} onClick={onConfirm} />
        <Button variant="secondary" label={t("cancel")} onClick={onCancel} />
      </div>
    </div>
  );
}

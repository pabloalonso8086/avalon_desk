import { Modal } from "~/components/dialog/Modal";
import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";

/**
 * Asks before ending the session of a terminal: its shell and whatever runs in it (e.g.
 * Claude Code) are ended. The repo name is not translated. Escape or *Cancel* keep it.
 */
export function TerminalCloseConfirm({
  name,
  onConfirm,
  onCancel,
}: {
  name: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const t = useTranslation("terminalCloseConfirm");
  return (
    <Modal title={t("title")} onClose={onCancel}>
      <p className="modal__message">{t("message").replace("{repo}", name)}</p>
      <div className="form-actions">
        <Button label={t("confirm")} onClick={onConfirm} />
        <Button variant="secondary" label={t("cancel")} onClick={onCancel} />
      </div>
    </Modal>
  );
}

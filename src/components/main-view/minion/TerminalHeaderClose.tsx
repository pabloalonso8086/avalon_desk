import { useState } from "react";
import IconClose from "~icons/codicon/close";
import { useTranslation } from "~/i18n";
import { TerminalCloseConfirm } from "./TerminalCloseConfirm";

/**
 * Button of the terminal panel bar (codicon `close`) that ends the session of the shown
 * terminal, after confirming it (`TerminalCloseConfirm`).
 */
export function TerminalHeaderClose({ name, onClose }: { name: string; onClose: () => void }) {
  const t = useTranslation("terminalHeaderClose");
  const [confirming, setConfirming] = useState(false);
  return (
    <>
      <button
        type="button"
        className="terminal-header__button"
        title={t("label")}
        aria-label={t("label")}
        onClick={() => setConfirming(true)}
      >
        <IconClose className="terminal-header__icon" aria-hidden="true" />
      </button>
      {confirming && (
        <TerminalCloseConfirm
          name={name}
          onConfirm={() => {
            setConfirming(false);
            onClose();
          }}
          onCancel={() => setConfirming(false)}
        />
      )}
    </>
  );
}

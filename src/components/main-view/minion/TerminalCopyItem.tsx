import CopyIcon from "~icons/lucide/copy";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { useTranslation } from "~/i18n";

/** Copies the text selected in the terminal. Disabled without a selection. */
export function TerminalCopyItem({ selection, onClose }: { selection: string; onClose: () => void }) {
  const t = useTranslation("terminalContextMenu");
  return (
    <ContextMenuItem
      label={t("copy")}
      icon={<CopyIcon className="context-menu-item__icon" aria-hidden="true" />}
      disabled={selection === ""}
      onSelect={() => {
        navigator.clipboard.writeText(selection).catch((error: unknown) => console.error("Could not copy", error));
      }}
      onClose={onClose}
    />
  );
}

import ClipboardPasteIcon from "~icons/lucide/clipboard-paste";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { useTranslation } from "~/i18n";

/** Pastes the clipboard text in the terminal, as if typed (`paste` receives it). */
export function TerminalPasteItem({ paste, onClose }: { paste: (text: string) => void; onClose: () => void }) {
  const t = useTranslation("terminalContextMenu");
  return (
    <ContextMenuItem
      label={t("paste")}
      icon={<ClipboardPasteIcon className="context-menu-item__icon" aria-hidden="true" />}
      onSelect={() => {
        navigator.clipboard
          .readText()
          .then((text) => {
            if (text !== "") paste(text);
          })
          .catch((error: unknown) => console.error("Could not paste", error));
      }}
      onClose={onClose}
    />
  );
}

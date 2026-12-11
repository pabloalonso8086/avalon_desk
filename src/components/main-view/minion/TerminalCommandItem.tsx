import SquareSlashIcon from "~icons/lucide/square-slash";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";

/**
 * A saved command of the terminal context menu (Settings > Commands). Its text is user
 * data, shown as it is, not translated.
 */
export function TerminalCommandItem({
  command,
  disabled,
  onSelect,
  onClose,
}: {
  command: string;
  disabled: boolean;
  onSelect: () => void;
  onClose: () => void;
}) {
  return (
    <ContextMenuItem
      label={command}
      icon={<SquareSlashIcon className="context-menu-item__icon" aria-hidden="true" />}
      disabled={disabled}
      onSelect={onSelect}
      onClose={onClose}
    />
  );
}

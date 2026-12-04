import SquareSlashIcon from "~icons/lucide/square-slash";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";

/** A Claude Code slash command of the terminal context menu (e.g. `/usage`), not translated. */
export function TerminalCommandItem({
  command,
  disabled,
  onSelect,
  onClose,
}: {
  command: string;
  disabled: boolean;
  onSelect: (command: string) => void;
  onClose: () => void;
}) {
  return (
    <ContextMenuItem
      label={command}
      icon={<SquareSlashIcon className="context-menu-item__icon" aria-hidden="true" />}
      disabled={disabled}
      onSelect={() => onSelect(command)}
      onClose={onClose}
    />
  );
}

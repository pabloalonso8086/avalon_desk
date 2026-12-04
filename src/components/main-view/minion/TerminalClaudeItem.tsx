import SparklesIcon from "~icons/lucide/sparkles";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";

/**
 * First option of the terminal context menu, in Claude's orange: starts Claude Code with
 * Avalon's parameters (the project workspace). The label is the command itself, so it is
 * not translated.
 */
export function TerminalClaudeItem({
  disabled,
  onSelect,
  onClose,
}: {
  disabled: boolean;
  onSelect: () => void;
  onClose: () => void;
}) {
  return (
    <ContextMenuItem
      label="claude"
      icon={<SparklesIcon className="context-menu-item__icon" aria-hidden="true" />}
      disabled={disabled}
      className="context-menu-item--claude"
      onSelect={onSelect}
      onClose={onClose}
    />
  );
}

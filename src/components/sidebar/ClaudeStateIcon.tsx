import IconWorking from "~icons/codicon/loading";
import IconWaiting from "~icons/codicon/bell-dot";
import IconDone from "~icons/codicon/check";
import IconIdle from "~icons/codicon/sparkle";
import { useTranslation } from "~/i18n";
import type { AgentState } from "~/lib/api/terminal";

const ICONS = { idle: IconIdle, working: IconWorking, waiting: IconWaiting, done: IconDone };

/**
 * State of Claude Code in a terminal, as an icon in the color of the text: ready
 * (`sparkle`), working (`loading`, spinning), waiting for the user (`bell-dot`) or
 * finished (`check`). The tooltip says it in words.
 */
export function ClaudeStateIcon({ state }: { state: Exclude<AgentState, "ended"> }) {
  const t = useTranslation("claudeStateIcon");
  const Icon = ICONS[state];
  const label = t(state);
  return (
    <span className={`claude-state-icon claude-state-icon--${state}`} role="img" title={label} aria-label={label}>
      <Icon className="claude-state-icon__svg" aria-hidden="true" />
    </span>
  );
}

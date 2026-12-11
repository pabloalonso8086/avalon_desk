import type { Repo } from "~/lib/api/repos";
import type { RepoTerminalStatus } from "./RepoTerminalIcon";
import { useTerminals } from "./TerminalsProvider";

/**
 * Whether a terminal can be opened in a repo: no if it has no local folder or already has
 * a terminal (one per repository, spec/data-model.md, "Bloqueo de repositorio").
 */
export function useRepoTerminalStatus(repo: Repo): RepoTerminalStatus {
  const { terminals } = useTerminals();
  if (!repo.path) return "noPath";
  if (terminals.some((session) => session.repoId === repo.id)) return "open";
  return "ready";
}

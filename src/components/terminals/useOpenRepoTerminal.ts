import { useNavigate } from "@tanstack/react-router";
import type { Repo } from "~/lib/api/repos";
import { repoDisplayName } from "~/lib/repoName";
import { useTerminals } from "./TerminalsProvider";
import { useRepoTerminalStatus } from "./useRepoTerminalStatus";

/**
 * Opens a terminal in the local folder of a repo of a project, belonging to no macro, and
 * shows the project view. Does nothing unless the repo can take one (`useRepoTerminalStatus`).
 */
export function useOpenRepoTerminal(projectId: number, repo: Repo): () => void {
  const navigate = useNavigate();
  const { open } = useTerminals();
  const status = useRepoTerminalStatus(repo);

  return () => {
    if (status !== "ready" || !repo.path) return;
    open({ repoId: repo.id, macroId: null, macroName: null, cwd: repo.path, name: repoDisplayName(repo), projectId });
    void navigate({ to: "/projects/$projectId", params: { projectId: String(projectId) } });
  };
}

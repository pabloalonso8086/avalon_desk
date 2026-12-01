import type { KeyboardEvent, MouseEvent } from "react";
import { useGithubSync } from "~/components/github/GithubSyncProvider";
import { useTranslation } from "~/i18n";
import { ERROR_GH_NOT_FOUND } from "~/lib/api/github";
import { ERROR_ACCOUNT_NOT_LOGGED_IN, ERROR_NO_ACCOUNT, ERROR_SAML } from "~/lib/api/githubAccounts";
import { GithubIcon } from "./GithubIcon";

/**
 * GitHub icon of a sidebar project: synchronizes the project with GitHub when pressed.
 * Its color tells the result of the last synchronization: warning (not synchronized yet),
 * success or danger. The tooltip tells whether it is synchronizing or why it failed.
 */
export function GithubSyncButton({ projectId }: { projectId: number }) {
  const t = useTranslation("githubSyncButton");
  const { syncing, errors, synced, sync } = useGithubSync();
  const running = syncing.has(projectId);
  const error = errors.get(projectId);
  const done = synced.has(projectId);

  let title = done ? t("synced") : t("pending");
  if (running) title = t("syncing");
  else if (error?.includes(ERROR_GH_NOT_FOUND)) title = t("ghNotFound");
  else if (error) title = `${t("error")}\n${explain(error)}`;

  /** Replaces the error codes of the backend with their explanation. */
  function explain(text: string): string {
    return text
      .replaceAll(ERROR_NO_ACCOUNT, t("noAccount"))
      .replaceAll(ERROR_ACCOUNT_NOT_LOGGED_IN, t("accountNotLoggedIn"))
      .replaceAll(ERROR_SAML, t("saml"));
  }

  // The button is inside the project entry: it must not open the project.
  function press(event: MouseEvent) {
    event.stopPropagation();
    if (!running) sync(projectId);
  }

  return (
    <button
      type="button"
      className={[
        "github-sync-button",
        running ? "github-sync-button--running" : "",
        error ? "github-sync-button--error" : done ? "github-sync-button--synced" : "github-sync-button--pending",
      ]
        .filter(Boolean)
        .join(" ")}
      title={title}
      aria-label={title}
      aria-busy={running}
      onClick={press}
      onKeyDown={(event: KeyboardEvent) => event.stopPropagation()}
    >
      <GithubIcon />
    </button>
  );
}

import { useEffect } from "react";
import { useTranslation } from "~/i18n";
import { pathKey, watchFolder } from "~/lib/api/fs";
import type { TodoNode } from "~/lib/api/items";
import { notifyExplorerChanged } from "~/lib/events";
import { folderName } from "~/lib/repoName";
import { ExplorerTree } from "./ExplorerTree";

/**
 * Right column of the project view: files of the repo of the item selected in the ToDo
 * (`repos.path`; a task uses its macro's; an epic has none: it groups macros of several
 * repos). Folders load one level at a time when expanded,
 * and reload when the repo folder changes on disk.
 */
export function FileExplorer({ item }: { item: TodoNode | null }) {
  const t = useTranslation("fileExplorer");
  const repoPath = item?.repo_path || null;

  // Watches the repo folder: when entries are created, deleted or renamed, the open
  // folders affected read their contents again (see `ExplorerTree`).
  useEffect(() => {
    if (!repoPath) return;
    let stop: (() => void) | null = null;
    let cancelled = false;
    watchFolder(repoPath, (dirs) => notifyExplorerChanged(dirs.map(pathKey)))
      .then((unwatch) => {
        if (cancelled) unwatch();
        else stop = unwatch;
      })
      .catch(() => {
        // Without a watch the explorer still works; it just does not refresh by itself.
      });
    return () => {
      cancelled = true;
      stop?.();
    };
  }, [repoPath]);

  let content;
  if (!item) content = <p className="file-explorer__message">{t("noSelection")}</p>;
  else if (item.type === "epic") content = <p className="file-explorer__message">{t("epic")}</p>;
  else if (item.repo_id === null) content = <p className="file-explorer__message">{t("noRepo")}</p>;
  else if (!item.repo_path) content = <p className="file-explorer__message">{t("noPath")}</p>;
  else {
    content = (
      <>
        <div className="file-explorer__root" title={item.repo_path}>
          {folderName(item.repo_path)}
        </div>
        <ExplorerTree key={item.repo_path} path={item.repo_path} />
      </>
    );
  }

  return (
    <div className="file-explorer">
      <h2 className="file-explorer__title">{t("title")}</h2>
      {content}
    </div>
  );
}

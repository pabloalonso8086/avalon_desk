import { useEffect, useState } from "react";
import { useTranslation } from "~/i18n";
import { listDir, pathKey } from "~/lib/api/fs";
import type { DirEntry } from "~/lib/api/fs";
import { EXPLORER_CHANGED } from "~/lib/events";
import { ExplorerEntry } from "./ExplorerEntry";

type LoadState =
  | { kind: "loading" }
  | { kind: "error"; message: string }
  | { kind: "ready"; entries: DirEntry[] };

/**
 * Contents of one folder: folders first, then files. Loaded when mounted, that is,
 * when the folder is shown or expanded, and again when its contents change on disk.
 * Nothing is shown while loading (local disk).
 */
export function ExplorerTree({ path }: { path: string }) {
  const t = useTranslation("explorerTree");
  const [state, setState] = useState<LoadState>({ kind: "loading" });
  // Increased when this folder changes on disk, to read it again.
  const [version, setVersion] = useState(0);

  useEffect(() => {
    const key = pathKey(path);
    const onChange = (event: Event) => {
      if ((event as CustomEvent<string[]>).detail.includes(key)) setVersion((value) => value + 1);
    };
    window.addEventListener(EXPLORER_CHANGED, onChange);
    return () => window.removeEventListener(EXPLORER_CHANGED, onChange);
  }, [path]);

  // On a reload the current list stays visible until the new one arrives.
  useEffect(() => {
    let cancelled = false;
    listDir(path)
      .then((entries) => {
        if (!cancelled) setState({ kind: "ready", entries });
      })
      .catch((error: unknown) => {
        if (!cancelled) setState({ kind: "error", message: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [path, version]);

  if (state.kind === "loading") return null;
  if (state.kind === "error") {
    return (
      <p className="explorer-tree__message explorer-tree__message--error">
        {t("loadError")} {state.message}
      </p>
    );
  }
  if (state.entries.length === 0) return <p className="explorer-tree__message">{t("empty")}</p>;
  return (
    <ul className="explorer-tree">
      {state.entries.map((entry) => (
        <ExplorerEntry key={entry.path} entry={entry} />
      ))}
    </ul>
  );
}

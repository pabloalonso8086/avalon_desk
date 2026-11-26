import { useState } from "react";
import type { DirEntry } from "~/lib/api/fs";
import { ExplorerEntryIcon } from "./ExplorerEntryIcon";
import { ExplorerTree } from "./ExplorerTree";

/**
 * One file or folder. Clicking a folder expands or collapses it; its contents are read
 * again each time it is expanded. Files do nothing yet.
 */
export function ExplorerEntry({ entry }: { entry: DirEntry }) {
  const [expanded, setExpanded] = useState(false);

  return (
    <li className="explorer-entry">
      <button
        type="button"
        className="explorer-entry__row"
        title={entry.path}
        aria-expanded={entry.is_dir ? expanded : undefined}
        onClick={() => {
          if (entry.is_dir) setExpanded((value) => !value);
        }}
      >
        <ExplorerEntryIcon name={entry.name} isDir={entry.is_dir} expanded={expanded} />
        <span className="explorer-entry__name">{entry.name}</span>
      </button>
      {entry.is_dir && expanded && <ExplorerTree path={entry.path} />}
    </li>
  );
}

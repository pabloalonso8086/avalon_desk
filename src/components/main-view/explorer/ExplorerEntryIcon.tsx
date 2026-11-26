import IconChevronDown from "~icons/lucide/chevron-down";
import IconChevronRight from "~icons/lucide/chevron-right";
import { fileIconName, folderIconName } from "~/lib/file-icons/fileIcons";
import { CatppuccinIcon } from "./CatppuccinIcon";

/**
 * Chevron and icon of an explorer entry. Folders: chevron plus open/closed folder icon.
 * Files: spacer (aligned with folders) plus the icon of their type. Catppuccin icons,
 * chosen by name and extension.
 */
export function ExplorerEntryIcon({ name, isDir, expanded }: { name: string; isDir: boolean; expanded: boolean }) {
  if (!isDir) {
    return (
      <span className="explorer-entry__icons" aria-hidden="true">
        <span className="explorer-entry__chevron-spacer" />
        <CatppuccinIcon name={fileIconName(name)} />
      </span>
    );
  }
  return (
    <span className="explorer-entry__icons" aria-hidden="true">
      {expanded ? <IconChevronDown /> : <IconChevronRight />}
      <CatppuccinIcon name={folderIconName(name, expanded)} />
    </span>
  );
}

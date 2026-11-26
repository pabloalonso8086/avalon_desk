import { useTranslation } from "~/i18n";
import { MinionTab } from "./MinionTab";

/** Tab bar of the minion: "Notes", the only tab for now. Terminals open from the sidebar. */
export function MinionTabs() {
  const t = useTranslation("minionTabs");
  return (
    <div className="minion-tabs">
      <div className="minion-tabs__list" role="tablist" aria-label={t("label")}>
        <MinionTab label={t("notes")} active />
      </div>
    </div>
  );
}

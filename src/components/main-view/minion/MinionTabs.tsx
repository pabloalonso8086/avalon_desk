import { useTranslation } from "~/i18n";
import { MinionTab } from "./MinionTab";

/** Tabs of the minion top area. */
export type MinionTabId = "notes" | "specs";

/**
 * Tab bar of the minion: "Notes" (the item's notes file, editable) and, only for macros,
 * "Specs" (the Faro specs of the macro, read from GitHub). Terminals open from the sidebar.
 */
export function MinionTabs({
  tabs,
  active,
  onChange,
}: {
  tabs: readonly MinionTabId[];
  active: MinionTabId;
  onChange: (tab: MinionTabId) => void;
}) {
  const t = useTranslation("minionTabs");
  return (
    <div className="minion-tabs">
      <div className="minion-tabs__list" role="tablist" aria-label={t("label")}>
        {tabs.map((tab) => (
          <MinionTab key={tab} label={t(tab)} active={tab === active} onClick={() => onChange(tab)} />
        ))}
      </div>
    </div>
  );
}

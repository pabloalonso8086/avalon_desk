import { useTranslation } from "~/i18n";
import { MinionTab } from "./MinionTab";

/** Tabs of the minion top area. */
export type MinionTabId = "notes" | "specs";

const TABS: readonly MinionTabId[] = ["notes", "specs"];

/**
 * Tab bar of the minion: "Notes" (the macro's notes file, editable) and "Specs" (the Faro
 * specs of the macro, read from GitHub). Terminals open from the sidebar.
 */
export function MinionTabs({ active, onChange }: { active: MinionTabId; onChange: (tab: MinionTabId) => void }) {
  const t = useTranslation("minionTabs");
  return (
    <div className="minion-tabs">
      <div className="minion-tabs__list" role="tablist" aria-label={t("label")}>
        {TABS.map((tab) => (
          <MinionTab key={tab} label={t(tab)} active={tab === active} onClick={() => onChange(tab)} />
        ))}
      </div>
    </div>
  );
}

import { useNavigate } from "@tanstack/react-router";
import IconSettingsGear from "~icons/codicon/settings-gear";
import { useTranslation } from "~/i18n";
import { MenuItem } from "./MenuItem";

/** "Settings" menu entry, pinned to the bottom of the sidebar, with the codicon `settings-gear`. Opens the Settings view. */
export function SettingsMenuItem() {
  const t = useTranslation("settingsMenuItem");
  const navigate = useNavigate();
  return (
    <MenuItem
      label={t("label")}
      icon={<IconSettingsGear className="menu-item__icon" aria-hidden="true" />}
      onClick={() => void navigate({ to: "/settings" })}
    />
  );
}

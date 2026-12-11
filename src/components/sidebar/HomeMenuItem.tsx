import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import IconHouseArrowLeft from "~icons/lucide/house-arrow-left";
import { useTranslation } from "~/i18n";
import { MenuItem } from "./MenuItem";

/** "Home" menu entry. Opens the Home view, the dashboard (`/`). Marked while it is open. */
export function HomeMenuItem() {
  const t = useTranslation("homeMenuItem");
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const active = Boolean(matchRoute({ to: "/" }));
  return (
    <MenuItem
      label={t("label")}
      icon={<IconHouseArrowLeft className="menu-item__icon" aria-hidden="true" />}
      active={active}
      onClick={() => void navigate({ to: "/" })}
    />
  );
}

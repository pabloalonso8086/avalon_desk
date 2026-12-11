import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import IconCoffee from "~icons/codicon/coffee";
import { useTranslation } from "~/i18n";
import { MenuItem } from "./MenuItem";

/** "Agenda" menu entry, between Home and the projects. Opens the Agenda view (`/personal`). */
export function PersonalMenuItem() {
  const t = useTranslation("personalMenuItem");
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const active = Boolean(matchRoute({ to: "/personal" }));
  return (
    <MenuItem
      label={t("label")}
      icon={<IconCoffee className="menu-item__icon" aria-hidden="true" />}
      active={active}
      onClick={() => void navigate({ to: "/personal" })}
    />
  );
}

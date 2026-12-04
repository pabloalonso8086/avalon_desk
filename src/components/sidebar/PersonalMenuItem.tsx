import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "~/i18n";
import { MenuItem } from "./MenuItem";

/** "Personal" menu entry, above the projects. Opens the Personal view (`/personal`). */
export function PersonalMenuItem() {
  const t = useTranslation("personalMenuItem");
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const active = Boolean(matchRoute({ to: "/personal" }));
  return <MenuItem label={t("label")} active={active} onClick={() => void navigate({ to: "/personal" })} />;
}

import IconHouseArrowLeft from "~icons/lucide/house-arrow-left";
import { useTranslation } from "~/i18n";
import { MenuItem } from "./MenuItem";

/** "Home" menu entry. No functionality yet. */
export function HomeMenuItem() {
  const t = useTranslation("homeMenuItem");
  return <MenuItem label={t("label")} icon={<IconHouseArrowLeft className="menu-item__icon" aria-hidden="true" />} />;
}

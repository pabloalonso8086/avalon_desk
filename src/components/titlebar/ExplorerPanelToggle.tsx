import IconExplorerVisible from "~icons/codicon/layout-sidebar-right";
import IconExplorerHidden from "~icons/codicon/layout-sidebar-right-off";
import { useMainViewPanels } from "~/components/main-view/MainViewPanelsProvider";
import { useTranslation } from "~/i18n";
import { TitleBarButton } from "./TitleBarButton";

/** Shows or hides the file explorer column (right) of the project view. */
export function ExplorerPanelToggle() {
  const t = useTranslation("explorerPanelToggle");
  const { explorerVisible, toggleExplorer } = useMainViewPanels();
  return (
    <TitleBarButton
      label={explorerVisible ? t("hide") : t("show")}
      pressed={explorerVisible}
      onClick={toggleExplorer}
    >
      {explorerVisible ? <IconExplorerVisible aria-hidden="true" /> : <IconExplorerHidden aria-hidden="true" />}
    </TitleBarButton>
  );
}

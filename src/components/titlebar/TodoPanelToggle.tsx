import IconTodoVisible from "~icons/codicon/layout-sidebar-left";
import IconTodoHidden from "~icons/codicon/layout-sidebar-left-off";
import { useMainViewPanels } from "~/components/main-view/MainViewPanelsProvider";
import { useTranslation } from "~/i18n";
import { TitleBarButton } from "./TitleBarButton";

/** Shows or hides the ToDo column (left) of the project view. */
export function TodoPanelToggle() {
  const t = useTranslation("todoPanelToggle");
  const { todoVisible, toggleTodo } = useMainViewPanels();
  return (
    <TitleBarButton label={todoVisible ? t("hide") : t("show")} pressed={todoVisible} onClick={toggleTodo}>
      {todoVisible ? <IconTodoVisible aria-hidden="true" /> : <IconTodoHidden aria-hidden="true" />}
    </TitleBarButton>
  );
}

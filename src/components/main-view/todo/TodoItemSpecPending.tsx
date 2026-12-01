import IconReportQuestion from "~icons/codicon/report-question";
import { useTranslation } from "~/i18n";

/** Mark (codicon `report-question`) of a macro whose Faro spec waits for approval. */
export function TodoItemSpecPending() {
  const t = useTranslation("todoItemSpecPending");
  return (
    <span className="todo-item__spec-pending" title={t("label")} role="img" aria-label={t("label")}>
      <IconReportQuestion />
    </span>
  );
}

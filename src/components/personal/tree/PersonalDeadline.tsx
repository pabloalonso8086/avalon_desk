import { useLanguage, useTranslation } from "~/i18n";
import { formatDate } from "~/lib/format";

/** Deadline of an item in the Personal tree, as a short date in the UI language. Nothing without deadline. */
export function PersonalDeadline({ deadline }: { deadline: number | null }) {
  const t = useTranslation("personalDeadline");
  const { language } = useLanguage();
  if (deadline === null) return null;
  const date = formatDate(deadline, language);
  return (
    <span className="personal-tree__deadline" title={`${t("label")}: ${date}`}>
      {date}
    </span>
  );
}

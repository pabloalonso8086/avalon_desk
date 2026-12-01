import { useTranslation } from "~/i18n";
import type { SpecChange as SpecChangeData } from "~/lib/api/specs";
import { SpecFile } from "./SpecFile";

/** One Faro change of the macro: its slug (flagged when archived) and its files. */
export function SpecChange({ change }: { change: SpecChangeData }) {
  const t = useTranslation("specChange");
  return (
    <section className="spec-change">
      <h3 className="spec-change__title">
        <span className="spec-change__slug">{change.slug}</span>
        {change.archived && <span className="spec-change__archived">{t("archived")}</span>}
      </h3>
      {change.files.length === 0 ? (
        <p className="specs-view__message">{t("empty")}</p>
      ) : (
        change.files.map((file) => <SpecFile key={file.path} file={file} />)
      )}
    </section>
  );
}

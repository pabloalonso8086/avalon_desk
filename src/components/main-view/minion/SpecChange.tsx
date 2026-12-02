import { useTranslation } from "~/i18n";
import type { SpecChange as SpecChangeData } from "~/lib/api/specs";
import { isSafeSlug } from "~/lib/faro";
import { SpecChangeActions } from "./SpecChangeActions";
import type { SpecsTarget } from "./SpecChangeActions";
import { SpecFile } from "./SpecFile";

/**
 * One Faro change of the macro: its slug (flagged when archived), its Faro actions (only
 * while it is active) and its files.
 */
export function SpecChange({ change, target }: { change: SpecChangeData; target: SpecsTarget }) {
  const t = useTranslation("specChange");
  return (
    <section className="spec-change">
      <h3 className="spec-change__title">
        <span className="spec-change__slug">{change.slug}</span>
        {change.archived && <span className="spec-change__archived">{t("archived")}</span>}
      </h3>
      {!change.archived && isSafeSlug(change.slug) && <SpecChangeActions change={change} target={target} />}
      {change.files.length === 0 ? (
        <p className="specs-view__message">{t("empty")}</p>
      ) : (
        change.files.map((file) => <SpecFile key={file.path} file={file} />)
      )}
    </section>
  );
}

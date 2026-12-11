import { useEffect, useState } from "react";
import IconBoxes from "~icons/lucide/boxes";
import IconGem from "~icons/lucide/gem";
import IconPickaxe from "~icons/lucide/pickaxe";
import { CardCount } from "~/components/dashboard/CardCount";
import { CardRow } from "~/components/dashboard/CardRow";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { getDashboardCounts } from "~/lib/api/dashboard";
import type { DashboardCounts } from "~/lib/api/dashboard";

/**
 * Home view: a dashboard. For now, one line with the totals of projects, epics and macros,
 * with the icons and colors they have in the sidebar and the ToDo. Read every time the
 * view opens.
 */
export function HomeView() {
  const t = useTranslation("homeView");
  const [counts, setCounts] = useState<DashboardCounts | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    getDashboardCounts()
      .then((result) => {
        if (alive) setCounts(result);
      })
      .catch((reason: unknown) => {
        if (alive) setError(String(reason));
      });
    return () => {
      alive = false;
    };
  }, []);

  const value = (count: number | undefined) => (count === undefined ? "…" : count);

  return (
    <div className="home-view">
      {error && <FormMessage kind="error" text={`${t("loadError")} ${error}`} />}
      <CardRow>
        <CardCount icon={IconPickaxe} name={t("projects")} value={value(counts?.projects)} />
        <CardCount
          icon={IconGem}
          name={t("epics")}
          color="var(--theme-color-item-epic)"
          value={value(counts?.epics)}
        />
        <CardCount
          icon={IconBoxes}
          name={t("macros")}
          color="var(--theme-color-item-macro)"
          value={value(counts?.macros)}
        />
      </CardRow>
    </div>
  );
}

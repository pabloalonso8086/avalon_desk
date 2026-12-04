import { MinionTabs } from "~/components/main-view/minion/MinionTabs";
import { NotesEditor } from "~/components/main-view/minion/NotesEditor";
import type { TodoNode } from "~/lib/api/items";

const TABS = ["notes"] as const;

/**
 * Center column of the Personal view: the notes of the selected item (the same file as in
 * its project view). Nothing without selection. Terminals are only shown in project views.
 */
export function PersonalMinion({ item }: { item: TodoNode | null }) {
  return (
    <div className="minion">
      <div className="minion__top">
        {item && (
          <>
            <MinionTabs tabs={TABS} active="notes" onChange={() => {}} />
            <NotesEditor key={item.key} item={{ kind: item.type, id: item.id }} />
          </>
        )}
      </div>
    </div>
  );
}

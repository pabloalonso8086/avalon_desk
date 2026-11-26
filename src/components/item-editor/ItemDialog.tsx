import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { Modal } from "~/components/dialog/Modal";
import { useTranslation } from "~/i18n";
import { getItem } from "~/lib/api/items";
import type { ItemDetail } from "~/lib/api/items";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { listStatuses } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";
import { ItemForm } from "./ItemForm";
import type { ItemEditorTarget } from "./itemEditorTarget";

type LoadState =
  | { kind: "loading" }
  | { kind: "error"; message: string }
  | { kind: "ready"; statuses: Status[]; repos: Repo[]; item: ItemDetail | null };

const TITLE_KEYS = {
  create: { epic: "createEpic", macro: "createMacro", task: "createTask" },
  edit: { epic: "editEpic", macro: "editMacro", task: "editTask" },
} as const;

/**
 * Popup to create or edit an epic, macro or task (projects are edited in Settings).
 * Loads the statuses, the repos of the project and, when editing, the item.
 * From a macro without epic it opens a second popup, on top, to create its epic. Once
 * created, the macro already belongs to it (`onChanged` tells the ToDo to reload) and the
 * macro popup stays open with its unsaved changes.
 */
export function ItemDialog({
  projectId,
  target,
  onClose,
  onSaved,
  onChanged,
}: {
  projectId: number;
  target: ItemEditorTarget;
  onClose: () => void;
  onSaved: (item: ItemDetail) => void;
  /** The project changed without closing the popup (an epic was created for the macro). */
  onChanged?: () => void;
}) {
  const t = useTranslation("itemDialog");
  const [state, setState] = useState<LoadState>({ kind: "loading" });
  const [creatingEpic, setCreatingEpic] = useState(false);
  const item = state.kind === "ready" ? state.item : null;

  function epicCreated(epic: ItemDetail) {
    setCreatingEpic(false);
    setState((current) =>
      current.kind === "ready" && current.item
        ? { ...current, item: { ...current.item, epic_id: epic.id, epic_name: epic.name } }
        : current,
    );
    onChanged?.();
  }

  useEffect(() => {
    let cancelled = false;
    const item = target.mode === "edit" ? getItem(target.type, target.id) : Promise.resolve(null);
    Promise.all([listStatuses(), listRepos(projectId), item])
      .then(([statuses, repos, detail]) => {
        if (!cancelled) setState({ kind: "ready", statuses, repos, item: detail });
      })
      .catch((error: unknown) => {
        if (!cancelled) setState({ kind: "error", message: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [projectId, target]);

  return (
    <Modal title={t(TITLE_KEYS[target.mode][target.type])} onClose={onClose}>
      {state.kind === "loading" && <p className="modal__message">{t("loading")}</p>}
      {state.kind === "error" && (
        <p className="modal__message modal__message--error" role="alert">
          {t("loadError")} {state.message}
        </p>
      )}
      {state.kind === "ready" && (
        <ItemForm
          target={target}
          item={state.item}
          statuses={state.statuses}
          repos={state.repos}
          onSaved={onSaved}
          onCancel={onClose}
          onCreateEpic={() => setCreatingEpic(true)}
        />
      )}
      {creatingEpic &&
        item &&
        createPortal(
          <ItemDialog
            projectId={projectId}
            target={{
              mode: "create",
              type: "epic",
              parent: { kind: "project", id: projectId },
              parentNode: null,
              forMacro: item,
            }}
            onClose={() => setCreatingEpic(false)}
            onSaved={epicCreated}
          />,
          document.body,
        )}
    </Modal>
  );
}

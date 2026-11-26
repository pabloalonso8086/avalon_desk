import { useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { DateField } from "~/components/form/DateField";
import { FormMessage } from "~/components/form/FormMessage";
import { StatusSelect } from "~/components/form/StatusSelect";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { createEpicForMacro, createItem, updateItem } from "~/lib/api/items";
import type { ItemDetail, ItemInput } from "~/lib/api/items";
import type { Repo } from "~/lib/api/repos";
import { DEFAULT_STATUS_NAME } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";
import { fromDateInput, slugify, toDateInput } from "~/lib/format";
import { BranchSelect } from "./BranchSelect";
import type { ItemEditorTarget } from "./itemEditorTarget";
import { MacroEpicField } from "./MacroEpicField";
import { RepoSelect } from "./RepoSelect";
import { StatusChangeConfirm } from "./StatusChangeConfirm";

/**
 * Fields of an epic, macro or task, adapted to its type:
 * - All: name, slug, status and deadline.
 * - Epics and macros: repo, chosen among those of the project.
 * - Macros: branch (listed from git) and issue (free text).
 * Tasks use the repo and branch of their macro.
 * - Macros (when editing): their epic. Without epic, a button creates one and puts the macro inside.
 * A new epic created for a macro starts with the macro's status and repo.
 * Changing the status of an item with lower items asks for confirmation first.
 */
export function ItemForm({
  target,
  item,
  statuses,
  repos,
  onSaved,
  onCancel,
  onCreateEpic,
}: {
  target: ItemEditorTarget;
  item: ItemDetail | null;
  statuses: Status[];
  repos: Repo[];
  onSaved: (item: ItemDetail) => void;
  onCancel: () => void;
  /** Opens the popup to create an epic for this macro. */
  onCreateEpic?: () => void;
}) {
  const t = useTranslation("itemForm");
  const type = target.type;
  const hasRepo = type !== "task";
  const defaultStatusId = statuses.find((s) => s.name === DEFAULT_STATUS_NAME)?.id ?? statuses[0]?.id ?? null;

  const [name, setName] = useState(item?.name ?? "");
  const [slug, setSlug] = useState(item?.slug ?? "");
  // While the slug has not been edited by hand, it follows the name.
  const [slugEdited, setSlugEdited] = useState(item !== null);
  const forMacro = target.mode === "create" ? (target.forMacro ?? null) : null;
  const [statusId, setStatusId] = useState<number | null>(
    item?.status_id ?? forMacro?.status_id ?? defaultStatusId,
  );
  const [deadline, setDeadline] = useState(toDateInput(item?.deadline ?? null));
  const [repoId, setRepoId] = useState<number | null>(() => initialRepoId(target, item, repos));
  const [branch, setBranch] = useState(item?.branch ?? "");
  const [issue, setIssue] = useState(item?.issue ?? "");
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const repoPath = repos.find((repo) => repo.id === repoId)?.path ?? null;
  const statusName = statuses.find((status) => status.id === statusId)?.name ?? "";
  const needsConfirmation = item !== null && item.has_children && statusId !== item.status_id;

  function changeName(value: string) {
    setName(value);
    if (!slugEdited) setSlug(slugify(value));
  }

  function changeSlug(value: string) {
    setSlug(value);
    setSlugEdited(value !== "");
  }

  function changeRepo(value: number | null) {
    setRepoId(value);
    // Branches belong to the repo.
    setBranch("");
  }

  function errorText(code: string): string {
    if (code === "item_name_required") return t("errorNameRequired");
    if (code === "macro_branch_requires_repo") return t("errorBranchRequiresRepo");
    if (code === "item_repo_not_in_project") return t("errorRepoNotInProject");
    if (code === "item_move_other_project") return t("errorMoveOtherProject");
    return `${t("errorGeneric")} ${code}`;
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (needsConfirmation) setConfirming(true);
    else void save();
  }

  async function save() {
    setConfirming(false);
    setBusy(true);
    setError(null);
    const input: ItemInput = {
      name,
      slug,
      status_id: statusId,
      deadline: fromDateInput(deadline),
      repo_id: hasRepo ? repoId : null,
      branch: type === "macro" ? branch : null,
      issue: type === "macro" ? issue : null,
    };
    try {
      let saved: ItemDetail;
      if (target.mode === "edit") saved = await updateItem(type, target.id, input);
      else if (forMacro) saved = await createEpicForMacro(forMacro.id, input);
      else saved = await createItem(type, target.parent, input);
      onSaved(saved);
    } catch (reason) {
      setError(errorText(String(reason)));
      setBusy(false);
    }
  }

  return (
    <form className="item-form" onSubmit={submit}>
      <div className="form-grid">
        <TextField label={t("name")} value={name} onChange={changeName} autoFocus />
        <TextField label={t("slug")} value={slug} onChange={changeSlug} hint={t("slugHint")} />
        <StatusSelect label={t("status")} statuses={statuses} value={statusId} onChange={setStatusId} />
        <DateField label={t("deadline")} value={deadline} onChange={setDeadline} />
        {hasRepo && <RepoSelect label={t("repo")} repos={repos} value={repoId} onChange={changeRepo} />}
        {type === "macro" && (
          <BranchSelect
            label={t("branch")}
            hasRepo={repoId !== null}
            repoPath={repoPath}
            value={branch}
            onChange={setBranch}
          />
        )}
        {type === "macro" && (
          <TextField label={t("issue")} value={issue} onChange={setIssue} hint={t("issueHint")} />
        )}
      </div>
      {type === "macro" && item && (
        <MacroEpicField epicName={item.epic_name} onCreate={onCreateEpic} disabled={busy} />
      )}
      {type === "task" && <p className="item-form__note">{t("taskInherits")}</p>}

      {confirming ? (
        <StatusChangeConfirm statusName={statusName} onConfirm={() => void save()} onCancel={() => setConfirming(false)} />
      ) : (
        <div className="form-actions">
          <Button
            type="submit"
            label={target.mode === "create" ? t("create") : t("update")}
            disabled={busy || !name.trim()}
          />
          <Button variant="secondary" label={t("cancel")} onClick={onCancel} disabled={busy} />
        </div>
      )}
      {error && <FormMessage kind="error" text={error} />}
    </form>
  );
}

/**
 * Repo of the form when it opens: the item's own when editing. A new epic for a macro takes
 * the macro's. Any other new epic or macro takes the repo of its parent or, if the
 * project has only one repo, that one.
 */
function initialRepoId(target: ItemEditorTarget, item: ItemDetail | null, repos: Repo[]): number | null {
  if (target.type === "task") return null;
  if (item) return item.repo_id;
  if (target.mode !== "create") return null;
  const macroRepo = target.forMacro?.repo_id ?? null;
  if (macroRepo !== null && repos.some((repo) => repo.id === macroRepo)) return macroRepo;
  const parentRepo = target.parentNode?.repo_id ?? null;
  if (parentRepo !== null && repos.some((repo) => repo.id === parentRepo)) return parentRepo;
  return repos.length === 1 ? repos[0].id : null;
}

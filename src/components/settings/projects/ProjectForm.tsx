import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { DateField } from "~/components/form/DateField";
import { FormMessage } from "~/components/form/FormMessage";
import { StatusSelect } from "~/components/form/StatusSelect";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { listGithubAccounts } from "~/lib/api/githubAccounts";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import { createProject, updateProject } from "~/lib/api/projects";
import type { ProjectDetail, ProjectInput } from "~/lib/api/projects";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { DEFAULT_STATUS_NAME } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";
import { fromDateInput, slugify, toDateInput } from "~/lib/format";
import { AddExistingRepoForm } from "./AddExistingRepoForm";
import { EditRepoForm } from "./EditRepoForm";
import { NewRepoForm } from "./NewRepoForm";
import { ProjectRepoCatalog } from "./ProjectRepoCatalog";

type Message = { kind: "success" | "error"; text: string };

/**
 * Create / edit form of a project. Empty (`project` null) it shows "Create";
 * filled from the catalog it shows "Update".
 * The parent remounts it (via `key`) to load another project or reset it.
 *
 * Repositories: its own and the ones added from other projects (its workspace), in a
 * table below their forms. "Add repository" creates one already in the project and "Add
 * existing repository" adds one of another project, both saved right away. So a new project
 * must be created before adding them. Clicking a repo of the table loads it in the form
 * (`EditRepoForm`), where "Update repository" saves its path, role, description and account
 * right away.
 */
export function ProjectForm({
  project,
  statuses,
  onSaved,
  onReposChanged,
}: {
  project: ProjectDetail | null;
  statuses: Status[];
  onSaved: (project: ProjectDetail) => void;
  /** A repo was added to the project (the catalog shows how many it has). */
  onReposChanged: () => void;
}) {
  const t = useTranslation("projectForm");
  const defaultStatusId = statuses.find((s) => s.name === DEFAULT_STATUS_NAME)?.id ?? statuses[0]?.id ?? null;

  const [projectId, setProjectId] = useState<number | null>(project?.id ?? null);
  const [name, setName] = useState(project?.name ?? "");
  const [slug, setSlug] = useState(project?.slug ?? "");
  // While the slug has not been edited by hand, it follows the name.
  const [slugEdited, setSlugEdited] = useState(project !== null);
  const [statusId, setStatusId] = useState<number | null>(project?.status_id ?? null);
  const [deadline, setDeadline] = useState(toDateInput(project?.deadline ?? null));
  const [repos, setRepos] = useState<Repo[]>([]);
  // Repo of the table loaded in the repository form. `null`: the form adds a new one.
  const [repoId, setRepoId] = useState<number | null>(null);
  const [accounts, setAccounts] = useState<GithubAccount[]>([]);
  // Changes when repos are added or removed: the lists are loaded again.
  const [reposVersion, setReposVersion] = useState(0);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);

  const editingRepo = repos.find((repo) => repo.id === repoId) ?? null;
  // With epics or macros, the project status only changes through propagation.
  const statusLocked = project?.has_children ?? false;

  useEffect(() => {
    if (projectId === null) return;
    let cancelled = false;
    listRepos(projectId)
      .then((list) => {
        if (!cancelled) setRepos(list);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setMessage({ kind: "error", text: `${t("errorRepos")} ${String(reason)}` });
      });
    return () => {
      cancelled = true;
    };
  }, [projectId, reposVersion, t]);

  useEffect(() => {
    let cancelled = false;
    listGithubAccounts()
      .then((list) => {
        if (!cancelled) setAccounts(list);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setMessage({ kind: "error", text: `${t("errorAccounts")} ${String(reason)}` });
      });
    return () => {
      cancelled = true;
    };
  }, [t]);

  function changeName(value: string) {
    setName(value);
    if (!slugEdited) setSlug(slugify(value));
  }

  function changeSlug(value: string) {
    setSlug(value);
    setSlugEdited(value !== "");
  }

  function repoCreated(repo: Repo) {
    setRepos((current) =>
      [...current, repo].sort((a, b) => a.url.localeCompare(b.url, undefined, { sensitivity: "base" })),
    );
    setReposVersion((version) => version + 1);
    onReposChanged();
  }

  function repoSaved(saved: Repo) {
    setRepos((current) => current.map((repo) => (repo.id === saved.id ? saved : repo)));
  }

  function repoUnlinked() {
    setRepoId(null);
    reposLinkedOrUnlinked();
  }

  // Listed again from the database.
  function reposLinkedOrUnlinked() {
    setReposVersion((version) => version + 1);
    onReposChanged();
  }

  function errorText(code: string): string {
    if (code === "project_name_required") return t("errorNameRequired");
    return `${t("errorGeneric")} ${code}`;
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setMessage(null);
    try {
      const input: ProjectInput = {
        name,
        slug,
        status_id: statusId ?? defaultStatusId,
        deadline: fromDateInput(deadline),
      };
      const saved = projectId === null ? await createProject(input) : await updateProject(projectId, input);

      setProjectId(saved.id);
      setSlug(saved.slug);
      setSlugEdited(true);
      setMessage({ kind: "success", text: t("saved") });
      onSaved(saved);
    } catch (reason) {
      setMessage({ kind: "error", text: errorText(String(reason)) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className="project-form" onSubmit={(event) => void save(event)}>
      <h2 className="settings-panel__title">{projectId === null ? t("titleNew") : t("titleEdit")}</h2>

      <div className="form-grid">
        <TextField label={t("name")} value={name} onChange={changeName} autoFocus />
        <TextField label={t("slug")} value={slug} onChange={changeSlug} hint={t("slugHint")} />
        <StatusSelect
          label={t("status")}
          statuses={statuses}
          value={statusId ?? defaultStatusId}
          onChange={setStatusId}
          disabled={statusLocked}
          hint={statusLocked ? t("statusLocked") : undefined}
        />
        <DateField label={t("deadline")} value={deadline} onChange={setDeadline} />
      </div>

      <h3 className="project-form__section">{t("repos")}</h3>
      {projectId === null ? (
        <p className="project-form__note">{t("reposAfterCreate")}</p>
      ) : (
        <>
          {editingRepo ? (
            <EditRepoForm
              key={editingRepo.id}
              projectId={projectId}
              repo={editingRepo}
              accounts={accounts}
              onSaved={repoSaved}
              onClose={() => setRepoId(null)}
              onUnlinked={repoUnlinked}
            />
          ) : (
            <NewRepoForm projectId={projectId} onCreated={repoCreated} />
          )}
          <AddExistingRepoForm projectId={projectId} reload={reposVersion} onLinked={reposLinkedOrUnlinked} />
          <ProjectRepoCatalog
            projectId={projectId}
            repos={repos}
            accounts={accounts}
            selectedId={repoId}
            onSelect={(repo) => setRepoId(repo.id)}
          />
        </>
      )}

      <div className="form-actions">
        <Button
          type="submit"
          label={projectId === null ? t("create") : t("update")}
          disabled={busy || !name.trim()}
        />
      </div>
      {message && <FormMessage kind={message.kind} text={message.text} />}
    </form>
  );
}

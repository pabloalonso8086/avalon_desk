import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { DateField } from "~/components/form/DateField";
import { FormMessage } from "~/components/form/FormMessage";
import { StatusSelect } from "~/components/form/StatusSelect";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { listGithubAccounts, setRepoGithubAccount } from "~/lib/api/githubAccounts";
import type { GithubAccount } from "~/lib/api/githubAccounts";
import { createProject, updateProject } from "~/lib/api/projects";
import type { ProjectDetail, ProjectInput } from "~/lib/api/projects";
import { listRepos, updateRepoDetails, updateRepoPath } from "~/lib/api/repos";
import type { Repo, RepoRole } from "~/lib/api/repos";
import { DEFAULT_STATUS_NAME } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";
import { fromDateInput, slugify, toDateInput } from "~/lib/format";
import { AddExistingRepoForm } from "./AddExistingRepoForm";
import { NewRepoForm } from "./NewRepoForm";
import { ProjectRepoList } from "./ProjectRepoList";

type Message = { kind: "success" | "error"; text: string };

/**
 * Create / edit form of a project. Empty (`project` null) it shows "Create";
 * filled from the catalog it shows "Update".
 * The parent remounts it (via `key`) to load another project or reset it.
 *
 * Repositories: its own and the ones added from other projects (its workspace). "Add
 * repository" creates one already in the project and "Add existing repository" adds one of
 * another project, both saved right away. So a new project must be created before adding
 * them. Path, role, description and account belong to the repo and are saved with "Update".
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
  // Local paths edited in the form, by repo id. Saved on the repo itself.
  const [paths, setPaths] = useState<Record<number, string>>({});
  // GitHub account chosen in the form, by repo id. Saved on the repo itself.
  const [accountIds, setAccountIds] = useState<Record<number, number | null>>({});
  // Role and description edited in the form, by repo id. Saved on the repo itself.
  const [roles, setRoles] = useState<Record<number, RepoRole | null>>({});
  const [descriptions, setDescriptions] = useState<Record<number, string>>({});
  const [accounts, setAccounts] = useState<GithubAccount[]>([]);
  // Changes when repos are added or removed: the lists are loaded again.
  const [reposVersion, setReposVersion] = useState(0);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);

  const pathOf = (repo: Repo) => paths[repo.id] ?? repo.path ?? "";
  const roleOf = (repo: Repo) => (repo.id in roles ? (roles[repo.id] ?? null) : repo.role);
  const descriptionOf = (repo: Repo) => descriptions[repo.id] ?? repo.description ?? "";
  const accountOf = (repo: Repo) => (repo.id in accountIds ? (accountIds[repo.id] ?? null) : repo.github_account_id);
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

  // Linked: listed again from the database, keeping what is being edited.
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
      // Paths, roles, descriptions and accounts first: they belong to the repos, not to the project.
      const savedRepos: Repo[] = [];
      for (const repo of repos) {
        const path = pathOf(repo).trim();
        if (path !== (repo.path ?? "")) await updateRepoPath(repo.id, path);
        const role = roleOf(repo);
        const description = descriptionOf(repo).trim();
        if (role !== repo.role || description !== (repo.description ?? "")) {
          await updateRepoDetails(repo.id, role, description);
        }
        const accountId = accountOf(repo);
        if (accountId !== repo.github_account_id) await setRepoGithubAccount(repo.id, accountId);
        savedRepos.push({
          ...repo,
          path: path || null,
          role,
          description: description || null,
          github_account_id: accountId,
        });
      }
      setRepos(savedRepos);
      setPaths({});
      setRoles({});
      setDescriptions({});
      setAccountIds({});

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
          <ProjectRepoList
            projectId={projectId}
            repos={repos}
            pathOf={pathOf}
            onPathChange={(repoId, path) => setPaths((current) => ({ ...current, [repoId]: path }))}
            roleOf={roleOf}
            onRoleChange={(repoId, role) => setRoles((current) => ({ ...current, [repoId]: role }))}
            descriptionOf={descriptionOf}
            onDescriptionChange={(repoId, description) =>
              setDescriptions((current) => ({ ...current, [repoId]: description }))
            }
            accounts={accounts}
            accountOf={accountOf}
            onAccountChange={(repoId, accountId) => setAccountIds((current) => ({ ...current, [repoId]: accountId }))}
            onUnlinked={reposLinkedOrUnlinked}
          />
          <NewRepoForm projectId={projectId} onCreated={repoCreated} />
          <AddExistingRepoForm projectId={projectId} reload={reposVersion} onLinked={reposLinkedOrUnlinked} />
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

import { invoke, isTauri } from "@tauri-apps/api/core";

/**
 * GitHub account of Avalon. Only the login is stored: the token stays in the GitHub CLI
 * (`gh auth login`), which gives it to Avalon for every synchronization.
 */
export type GithubAccount = {
  id: number;
  label: string;
  login: string;
  is_default: boolean;
};

/** Account logged in to `gh` for github.com. */
export type GhLogin = {
  login: string;
  /** Account `gh` uses when no other is given. */
  active: boolean;
  /** `gh` could validate its token. */
  valid: boolean;
};

/** Account used for every repo of a GitHub owner (user or organization). */
export type OwnerRule = { owner: string; account_id: number };

export type AccountStatus = "valid" | "unauthorized" | "missing_scopes" | "not_logged_in" | "error";

/** Result of checking an account against GitHub. */
export type AccountCheck = {
  status: AccountStatus;
  name: string | null;
  avatar_url: string | null;
  /** Scopes of a classic token. `null` for fine-grained tokens. */
  scopes: string | null;
  message: string | null;
};

/** Error codes of the backend. */
export const ERROR_ACCOUNT_EXISTS = "github_account_exists";
export const ERROR_LOGIN_REQUIRED = "github_account_login_required";
export const ERROR_OWNER_REQUIRED = "github_owner_required";
export const ERROR_NO_ACCOUNT = "github_no_account";
export const ERROR_ACCOUNT_NOT_LOGGED_IN = "github_account_not_logged_in";
export const ERROR_SAML = "github_saml_required";
export const ERROR_LOGIN_UNSUPPORTED = "github_login_unsupported";

/** Accounts of Avalon, by label. Empty outside Tauri. */
export async function listGithubAccounts(): Promise<GithubAccount[]> {
  if (!isTauri()) return [];
  return invoke<GithubAccount[]>("list_github_accounts");
}

/** Accounts logged in to `gh`. Empty outside Tauri. */
export async function listGhLogins(): Promise<GhLogin[]> {
  if (!isTauri()) return [];
  return invoke<GhLogin[]>("list_gh_logins");
}

/** Opens a console with `gh auth login` (in the browser) to log in to another account. */
export async function openGhLogin(): Promise<void> {
  return invoke<void>("open_gh_login");
}

/** Adds an account logged in to `gh`. The first one becomes the default. */
export async function addGithubAccount(label: string, login: string): Promise<GithubAccount> {
  return invoke<GithubAccount>("add_github_account", { label, login });
}

/** Removes an account from Avalon (it stays logged in to `gh`). */
export async function removeGithubAccount(id: number): Promise<void> {
  return invoke<void>("remove_github_account", { id });
}

export async function setDefaultGithubAccount(id: number): Promise<void> {
  return invoke<void>("set_default_github_account", { id });
}

/** Checks an account: token in `gh`, accepted by GitHub, permissions and avatar. */
export async function verifyGithubAccount(login: string): Promise<AccountCheck> {
  return invoke<AccountCheck>("verify_github_account", { login });
}

/** Owner rules, by owner. Empty outside Tauri. */
export async function listGithubOwnerRules(): Promise<OwnerRule[]> {
  if (!isTauri()) return [];
  return invoke<OwnerRule[]>("list_github_owner_rules");
}

/** Creates or replaces the rule of an owner. */
export async function setGithubOwnerRule(owner: string, accountId: number): Promise<OwnerRule> {
  return invoke<OwnerRule>("set_github_owner_rule", { owner, accountId });
}

export async function deleteGithubOwnerRule(owner: string): Promise<void> {
  return invoke<void>("delete_github_owner_rule", { owner });
}

/** Chooses the account of a repo (`null`: owner rule or default account). */
export async function setRepoGithubAccount(repoId: number, accountId: number | null): Promise<void> {
  return invoke<void>("set_repo_github_account", { repoId, accountId });
}

/** First account (the default one first) that can read the repo. `null` if none can. */
export async function detectRepoGithubAccount(url: string): Promise<number | null> {
  return invoke<number | null>("detect_repo_github_account", { url });
}

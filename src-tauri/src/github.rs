//! Reads branches and issues from GitHub through the `gh` CLI (`gh api`), with the
//! accounts logged in to `gh` (`gh auth login`). The app stores no token: it asks `gh`
//! for the token of an account (`account_token`) and passes it to each call as `GH_TOKEN`.
//!
//! Only reads: writing the result to the database is done by `db::github_sync`.

use std::collections::HashMap;
use std::process::Command;

use serde::Serialize;
use serde_json::Value;

/// `gh` is not installed or not in the PATH.
pub const ERROR_GH_NOT_FOUND: &str = "github_gh_not_found";
/// The repo has no account: none chosen, no rule for its owner and no default account.
pub const ERROR_NO_ACCOUNT: &str = "github_no_account";
/// The account is in Avalon but `gh` has no login for it.
pub const ERROR_ACCOUNT_NOT_LOGGED_IN: &str = "github_account_not_logged_in";
/// The organization uses SAML SSO and the token is not authorized for it.
pub const ERROR_SAML: &str = "github_saml_required";
/// Opening a console for `gh auth login` is only supported on Windows.
pub const ERROR_LOGIN_UNSUPPORTED: &str = "github_login_unsupported";

/// The only host supported.
const HOST: &str = "github.com";

/// Branches that never become macros (same ones the item popup can hide).
pub const MAIN_BRANCHES: [&str; 3] = ["main", "develop", "master"];

/// Owner and name of a GitHub repo (`owner/name`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoName {
    pub owner: String,
    pub name: String,
}

/// Open issue, with the branches linked to it (linked branches first, then the head
/// branches of the pull requests that close it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenIssue {
    pub number: i64,
    pub title: String,
    pub branches: Vec<String>,
    /// Logins assigned to the issue.
    pub assignees: Vec<String>,
}

/// How an issue that is no longer open ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueEnd {
    /// Closed as completed.
    Completed,
    /// Closed as not planned, or no longer in the repo (deleted or transferred).
    NotPlanned,
}

/// GitHub repo of a remote URL. `None` if the URL is not from github.com.
/// Accepts `https://github.com/o/r(.git)`, `git@github.com:o/r.git` and `ssh://git@github.com/o/r.git`.
pub fn parse_repo_url(url: &str) -> Option<RepoName> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    let prefix = ["https://github.com/", "http://github.com/", "git@github.com:", "ssh://git@github.com/"]
        .into_iter()
        .find(|prefix| lower.starts_with(prefix))?;
    let rest = url[prefix.len()..].trim_end_matches('/');
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let mut parts = rest.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    if owner.is_empty() || name.is_empty() || parts.next().is_some() {
        return None;
    }
    Some(RepoName {
        owner: owner.to_string(),
        name: name.to_string(),
    })
}

/// Branches of the repo on GitHub that can become macros: all but the default branch
/// and `main`, `develop` and `master`.
pub fn work_branches(token: &str, repo: &RepoName) -> Result<Vec<String>, String> {
    let default_branch =
        lines(&gh(token, &["api", &format!("repos/{}/{}", repo.owner, repo.name), "--jq", ".default_branch"])?);
    let branches = lines(&gh(token, &[
        "api",
        "--paginate",
        &format!("repos/{}/{}/branches?per_page=100", repo.owner, repo.name),
        "--jq",
        ".[].name",
    ])?);
    Ok(branches
        .into_iter()
        .filter(|branch| !is_main_branch(branch) && !default_branch.contains(branch))
        .collect())
}

/// Default branch of the repo on GitHub.
pub fn default_branch(token: &str, repo: &RepoName) -> Result<String, String> {
    let output = gh(token, &["api", &format!("repos/{}/{}", repo.owner, repo.name), "--jq", ".default_branch"])?;
    lines(&output).into_iter().next().ok_or_else(|| "no default branch".to_string())
}

/// Paths of every file (blob) of the repo at `reference` (branch, tag or commit).
pub fn file_paths(token: &str, repo: &RepoName, reference: &str) -> Result<Vec<String>, String> {
    let path = format!(
        "repos/{}/{}/git/trees/{}?recursive=1",
        repo.owner,
        repo.name,
        percent_encode(reference)
    );
    Ok(lines(&gh(token, &["api", &path, "--jq", ".tree[] | select(.type == \"blob\") | .path"])?))
}

/// Text of a file of the repo at `reference` (branch, tag or commit).
pub fn file_text(token: &str, repo: &RepoName, path: &str, reference: &str) -> Result<String, String> {
    let path: Vec<String> = path.split('/').map(percent_encode).collect();
    let url = format!(
        "repos/{}/{}/contents/{}?ref={}",
        repo.owner,
        repo.name,
        path.join("/"),
        percent_encode(reference)
    );
    gh(token, &["api", &url, "-H", "Accept: application/vnd.github.raw"])
}

/// Text of a file of the repo at `reference`, or `None` if it does not exist there.
pub fn file_text_if_exists(token: &str, repo: &RepoName, path: &str, reference: &str) -> Result<Option<String>, String> {
    match file_text(token, repo, path, reference) {
        Ok(text) => Ok(Some(text)),
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether a file or folder exists in the repo at `reference`.
pub fn path_exists(token: &str, repo: &RepoName, path: &str, reference: &str) -> Result<bool, String> {
    let path: Vec<String> = path.split('/').map(percent_encode).collect();
    let url = format!(
        "repos/{}/{}/contents/{}?ref={}",
        repo.owner,
        repo.name,
        path.join("/"),
        percent_encode(reference)
    );
    match gh(token, &["api", &url, "--silent"]) {
        Ok(_) => Ok(true),
        Err(error) if is_not_found(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Error of `gh api` for a path that does not exist.
fn is_not_found(error: &str) -> bool {
    error.contains("HTTP 404")
}

/// Assignees of the open pull requests of the repo (not from forks), by head branch.
/// A branch with an open pull request and nobody assigned has an empty list.
pub fn open_pull_assignees(token: &str, repo: &RepoName) -> Result<HashMap<String, Vec<String>>, String> {
    let full_name = format!("{}/{}", repo.owner, repo.name).to_ascii_lowercase();
    let jq = format!(
        r#".[] | select((.head.repo.full_name // "" | ascii_downcase) == "{full_name}") | .head.ref + "\t" + ([.assignees[].login] | join(","))"#
    );
    let path = format!("repos/{}/{}/pulls?state=open&per_page=100", repo.owner, repo.name);
    let output = gh(token, &["api", "--paginate", &path, "--jq", &jq])?;
    Ok(parse_pull_assignees(&output))
}

fn parse_pull_assignees(output: &str) -> HashMap<String, Vec<String>> {
    let mut pulls: HashMap<String, Vec<String>> = HashMap::new();
    for line in output.lines() {
        let (branch, logins) = line.split_once('\t').unwrap_or((line, ""));
        if branch.is_empty() {
            continue;
        }
        let assignees = pulls.entry(branch.to_string()).or_default();
        for login in logins.split(',').map(str::trim).filter(|login| !login.is_empty()) {
            if !assignees.iter().any(|a| a == login) {
                assignees.push(login.to_string());
            }
        }
    }
    pulls
}

pub fn is_main_branch(branch: &str) -> bool {
    MAIN_BRANCHES.contains(&branch)
}

const OPEN_ISSUES_QUERY: &str = "query($owner: String!, $name: String!, $cursor: String) {
  repository(owner: $owner, name: $name) {
    issues(states: OPEN, first: 100, after: $cursor) {
      pageInfo { hasNextPage endCursor }
      nodes {
        number
        title
        assignees(first: 10) { nodes { login } }
        linkedBranches(first: 10) { nodes { ref { name } } }
        closedByPullRequestsReferences(first: 10, includeClosedPrs: true) { nodes { headRefName } }
      }
    }
  }
}";

/// Every open issue of the repo (pull requests are not issues here).
pub fn open_issues(token: &str, repo: &RepoName) -> Result<Vec<OpenIssue>, String> {
    let mut issues = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut args = vec![
            "api".to_string(),
            "graphql".to_string(),
            "-f".to_string(),
            format!("query={OPEN_ISSUES_QUERY}"),
            "-f".to_string(),
            format!("owner={}", repo.owner),
            "-f".to_string(),
            format!("name={}", repo.name),
        ];
        if let Some(cursor) = &cursor {
            args.push("-f".to_string());
            args.push(format!("cursor={cursor}"));
        }
        let data = graphql(token, &args)?;
        let page = &data["repository"]["issues"];
        issues.extend(parse_open_issues(page));
        match page["pageInfo"]["endCursor"].as_str() {
            Some(next) if page["pageInfo"]["hasNextPage"].as_bool() == Some(true) => cursor = Some(next.to_string()),
            _ => return Ok(issues),
        }
    }
}

fn parse_open_issues(page: &Value) -> Vec<OpenIssue> {
    let Some(nodes) = page["nodes"].as_array() else {
        return Vec::new();
    };
    nodes
        .iter()
        .filter_map(|node| {
            let number = node["number"].as_i64()?;
            let title = node["title"].as_str()?.to_string();
            let linked = node["linkedBranches"]["nodes"].as_array().into_iter().flatten();
            let by_pr = node["closedByPullRequestsReferences"]["nodes"].as_array().into_iter().flatten();
            let mut branches: Vec<String> = Vec::new();
            let names = linked
                .filter_map(|n| n["ref"]["name"].as_str())
                .chain(by_pr.filter_map(|n| n["headRefName"].as_str()));
            for name in names {
                if !branches.iter().any(|b| b == name) {
                    branches.push(name.to_string());
                }
            }
            let assignees = node["assignees"]["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| n["login"].as_str())
                .map(str::to_string)
                .collect();
            Some(OpenIssue { number, title, branches, assignees })
        })
        .collect()
}

/// How each of these issues ended. Call it only with issues that are not open: an open
/// one would show up as `Completed`. Issues that no longer exist end as `NotPlanned`.
pub fn ended_issues(token: &str, repo: &RepoName, numbers: &[i64]) -> Result<HashMap<i64, IssueEnd>, String> {
    let mut ends = HashMap::new();
    for chunk in numbers.chunks(50) {
        let fields: String = chunk
            .iter()
            .map(|number| format!("i{number}: issue(number: {number}) {{ stateReason }} "))
            .collect();
        let query = format!(
            "query($owner: String!, $name: String!) {{ repository(owner: $owner, name: $name) {{ {fields}}} }}"
        );
        let args = [
            "api".to_string(),
            "graphql".to_string(),
            "-f".to_string(),
            format!("query={query}"),
            "-f".to_string(),
            format!("owner={}", repo.owner),
            "-f".to_string(),
            format!("name={}", repo.name),
        ];
        let data = graphql(token, &args)?;
        for number in chunk {
            let reason = data["repository"][format!("i{number}")]["stateReason"].as_str();
            let end = match reason {
                Some("NOT_PLANNED") | Some("DUPLICATE") | None => IssueEnd::NotPlanned,
                Some(_) => IssueEnd::Completed,
            };
            ends.insert(*number, end);
        }
    }
    Ok(ends)
}

/// Whether a pull request from `branch` was merged.
pub fn branch_merged(token: &str, repo: &RepoName, branch: &str) -> Result<bool, String> {
    let path = format!(
        "repos/{}/{}/pulls?state=closed&per_page=100&head={}",
        repo.owner,
        repo.name,
        percent_encode(&format!("{}:{}", repo.owner, branch))
    );
    let count = gh(token, &["api", &path, "--jq", "[.[] | select(.merged_at != null)] | length"])?;
    Ok(count.trim().parse::<i64>().unwrap_or(0) > 0)
}

/// Runs a GraphQL query. GitHub answers with partial data plus errors when an aliased
/// issue does not exist, and `gh` then exits with an error: the data is still used.
fn graphql(token: &str, args: &[String]) -> Result<Value, String> {
    let output = run_gh(args, Some(token))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut value: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    if value["data"]["repository"].is_null() {
        return Err(error_text(&output));
    }
    Ok(value["data"].take())
}

/// Runs `gh` with the token of an account and returns its standard output, or its error.
fn gh(token: &str, args: &[&str]) -> Result<String, String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let output = run_gh(&args, Some(token))?;
    if !output.status.success() {
        return Err(error_text(&output));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Runs `gh`. With a token, as that account (`GH_TOKEN`); without it, with the logins
/// stored by `gh` (the token variables of the environment are removed so they do not hide them).
fn run_gh(args: &[String], token: Option<&str>) -> Result<std::process::Output, String> {
    let mut command = Command::new("gh");
    command.args(args).env("GH_NO_UPDATE_NOTIFIER", "1").env("GH_PROMPT_DISABLED", "1");
    command.env_remove("GITHUB_TOKEN").env_remove("GH_ENTERPRISE_TOKEN").env_remove("GITHUB_ENTERPRISE_TOKEN");
    match token {
        Some(token) => command.env("GH_TOKEN", token),
        None => command.env_remove("GH_TOKEN"),
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Does not open a console window for gh.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.output().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => ERROR_GH_NOT_FOUND.to_string(),
        _ => error.to_string(),
    })
}

fn error_text(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if stderr.is_empty() {
        format!("gh exited with {}", output.status)
    } else if stderr.contains("SAML") {
        // The frontend replaces the code with an explanation and keeps the text of gh.
        format!("{ERROR_SAML} {stderr}")
    } else {
        stderr
    }
}

/// An account logged in to `gh` for github.com.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GhLogin {
    pub login: String,
    /// Account `gh` uses when no other is given.
    pub active: bool,
    /// `gh` could validate its token.
    pub valid: bool,
}

/// Accounts logged in to `gh` for github.com.
pub fn gh_logins() -> Result<Vec<GhLogin>, String> {
    let args = ["auth", "status", "--json", "hosts"].map(String::from);
    let output = run_gh(&args, None)?;
    let value: Value = serde_json::from_slice(&output.stdout).map_err(|_| error_text(&output))?;
    Ok(parse_gh_logins(&value))
}

fn parse_gh_logins(value: &Value) -> Vec<GhLogin> {
    let mut logins: Vec<GhLogin> = Vec::new();
    for entry in value["hosts"][HOST].as_array().into_iter().flatten() {
        let Some(login) = entry["login"].as_str().filter(|login| !login.is_empty()) else {
            continue;
        };
        if logins.iter().any(|known| known.login.eq_ignore_ascii_case(login)) {
            continue;
        }
        logins.push(GhLogin {
            login: login.to_string(),
            active: entry["active"].as_bool().unwrap_or(false),
            valid: entry["state"].as_str() == Some("success"),
        });
    }
    logins
}

/// Token of an account logged in to `gh`. Never stored: asked for every synchronization.
pub fn account_token(login: &str) -> Result<String, String> {
    let args = ["auth", "token", "--hostname", HOST, "--user", login].map(String::from);
    let output = run_gh(&args, None)?;
    let token = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || token.is_empty() {
        return Err(ERROR_ACCOUNT_NOT_LOGGED_IN.to_string());
    }
    Ok(token)
}

/// Result of checking an account against GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    /// The token works and has the permissions needed.
    Valid,
    /// GitHub rejects the token (HTTP 401): log in again with `gh auth login`.
    Unauthorized,
    /// The token works but lacks the `repo` scope: private repos cannot be read.
    MissingScopes,
    /// `gh` has no login for this account.
    NotLoggedIn,
    /// Anything else (no network, no gh…): see `message`.
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountCheck {
    pub status: AccountStatus,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    /// Scopes of a classic token (`X-OAuth-Scopes`). `None` for fine-grained tokens.
    pub scopes: Option<String>,
    pub message: Option<String>,
}

impl AccountCheck {
    fn failed(status: AccountStatus, message: Option<String>) -> Self {
        Self {
            status,
            name: None,
            avatar_url: None,
            scopes: None,
            message,
        }
    }
}

/// Checks an account: its token in `gh`, that GitHub accepts it and its permissions.
pub fn verify_account(login: &str) -> AccountCheck {
    let token = match account_token(login) {
        Ok(token) => token,
        Err(error) if error == ERROR_ACCOUNT_NOT_LOGGED_IN => return AccountCheck::failed(AccountStatus::NotLoggedIn, None),
        Err(error) => return AccountCheck::failed(AccountStatus::Error, Some(error)),
    };
    let args = ["api", "--include", "user"].map(String::from);
    match run_gh(&args, Some(&token)) {
        Ok(output) => parse_user_response(&output),
        Err(error) => AccountCheck::failed(AccountStatus::Error, Some(error)),
    }
}

/// Reads the answer of `gh api --include user`: status line, headers, blank line, body.
fn parse_user_response(output: &std::process::Output) -> AccountCheck {
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let (head, body) = stdout.split_once("\n\n").unwrap_or(("", stdout.as_str()));
    let status_code = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok());
    let stderr = String::from_utf8_lossy(&output.stderr);
    if status_code == Some(401) || stderr.contains("HTTP 401") {
        return AccountCheck::failed(AccountStatus::Unauthorized, None);
    }
    if !output.status.success() {
        return AccountCheck::failed(AccountStatus::Error, Some(error_text(output)));
    }
    let scopes = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim().eq_ignore_ascii_case("x-oauth-scopes").then(|| value.trim().to_string())
    });
    let user: Value = serde_json::from_str(body.trim()).unwrap_or(Value::Null);
    let has_repo_scope = scopes
        .as_deref()
        .map_or(true, |scopes| scopes.split(',').any(|scope| scope.trim() == "repo"));
    AccountCheck {
        status: if has_repo_scope { AccountStatus::Valid } else { AccountStatus::MissingScopes },
        name: user["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string),
        avatar_url: user["avatar_url"].as_str().map(str::to_string),
        scopes,
        message: None,
    }
}

/// Whether the account of `token` can read the repo. Missing or forbidden repos are `false`;
/// other errors (network…) are errors.
pub fn has_access(token: &str, repo: &RepoName) -> Result<bool, String> {
    let args = ["api", &format!("repos/{}/{}", repo.owner, repo.name), "--jq", ".id"].map(|a| a.to_string());
    let output = run_gh(&args, Some(token))?;
    if output.status.success() {
        return Ok(true);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if ["HTTP 404", "HTTP 403", "HTTP 401"].iter().any(|code| stderr.contains(code)) {
        return Ok(false);
    }
    Err(error_text(&output))
}

/// Opens a console window running `gh auth login` for github.com in the browser. The user
/// finishes it there; then the account appears in `gh_logins`.
pub fn open_login_console() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // `start` opens a new console of its own; the intermediate `cmd` stays hidden.
        Command::new("cmd")
            .args(["/C", "start", "gh auth login", "cmd", "/K", "gh auth login --hostname github.com --web"])
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(not(windows))]
    {
        Err(ERROR_LOGIN_UNSUPPORTED.to_string())
    }
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// Encodes a value for a URL query string.
fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(owner: &str, name: &str) -> Option<RepoName> {
        Some(RepoName {
            owner: owner.to_string(),
            name: name.to_string(),
        })
    }

    #[test]
    fn parses_github_urls() {
        assert_eq!(parse_repo_url("https://github.com/org/avalon.git"), repo("org", "avalon"));
        assert_eq!(parse_repo_url("https://GitHub.com/org/avalon/"), repo("org", "avalon"));
        assert_eq!(parse_repo_url("git@github.com:org/avalon.git"), repo("org", "avalon"));
        assert_eq!(parse_repo_url("ssh://git@github.com/org/avalon"), repo("org", "avalon"));
    }

    #[test]
    fn ignores_other_hosts_and_bad_paths() {
        assert_eq!(parse_repo_url("https://gitlab.com/org/avalon.git"), None);
        assert_eq!(parse_repo_url("https://github.com/org"), None);
        assert_eq!(parse_repo_url("https://github.com/org/avalon/tree/main"), None);
    }

    #[test]
    fn reads_issue_branches_without_repeats() {
        let page: Value = serde_json::from_str(
            r#"{"nodes": [{
                "number": 7, "title": "Login",
                "assignees": {"nodes": [{"login": "alice"}]},
                "linkedBranches": {"nodes": [{"ref": {"name": "feat/login"}}]},
                "closedByPullRequestsReferences": {"nodes": [{"headRefName": "feat/login"}, {"headRefName": "fix/login"}]}
            }]}"#,
        )
        .unwrap();
        assert_eq!(
            parse_open_issues(&page),
            vec![OpenIssue {
                number: 7,
                title: "Login".to_string(),
                branches: vec!["feat/login".to_string(), "fix/login".to_string()],
                assignees: vec!["alice".to_string()],
            }]
        );
    }

    #[test]
    fn reads_pull_assignees_by_branch() {
        let pulls = parse_pull_assignees("feat/1-a\talice,bob\nfix/2-b\t\nfeat/1-a\tbob,carol\n");
        assert_eq!(pulls["feat/1-a"], vec!["alice", "bob", "carol"]);
        assert!(pulls["fix/2-b"].is_empty());
        assert_eq!(pulls.len(), 2);
    }

    #[test]
    fn reads_the_logins_of_github_com() {
        let value: Value = serde_json::from_str(
            r#"{"hosts": {"github.com": [
                {"state": "error", "active": true, "host": "github.com", "login": "alice"},
                {"state": "success", "active": false, "host": "github.com", "login": "bob"}
            ], "ghe.example.com": [{"state": "success", "login": "carol"}]}}"#,
        )
        .unwrap();
        assert_eq!(
            parse_gh_logins(&value),
            vec![
                GhLogin { login: "alice".into(), active: true, valid: false },
                GhLogin { login: "bob".into(), active: false, valid: true },
            ]
        );
    }

    fn output(code: i32, stdout: &str, stderr: &str) -> std::process::Output {
        #[cfg(windows)]
        use std::os::windows::process::ExitStatusExt;
        #[cfg(unix)]
        use std::os::unix::process::ExitStatusExt;
        #[cfg(windows)]
        let status = std::process::ExitStatus::from_raw(code as u32);
        #[cfg(unix)]
        let status = std::process::ExitStatus::from_raw(code << 8);
        std::process::Output {
            status,
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn reads_the_user_check() {
        let ok = output(
            0,
            "HTTP/2.0 200 OK\r\nX-Oauth-Scopes: gist, read:org, repo\r\n\r\n{\"login\":\"a\",\"name\":\"Al\",\"avatar_url\":\"https://x/a.png\"}",
            "",
        );
        let check = parse_user_response(&ok);
        assert_eq!(check.status, AccountStatus::Valid);
        assert_eq!(check.name.as_deref(), Some("Al"));
        assert_eq!(check.avatar_url.as_deref(), Some("https://x/a.png"));

        let no_repo = output(0, "HTTP/2.0 200 OK\nX-Oauth-Scopes: gist\n\n{}", "");
        assert_eq!(parse_user_response(&no_repo).status, AccountStatus::MissingScopes);

        let fine_grained = output(0, "HTTP/2.0 200 OK\n\n{}", "");
        assert_eq!(parse_user_response(&fine_grained).status, AccountStatus::Valid);

        let bad = output(1, "HTTP/2.0 401 Unauthorized\n\n{}", "gh: Bad credentials (HTTP 401)");
        assert_eq!(parse_user_response(&bad).status, AccountStatus::Unauthorized);
    }

    #[test]
    fn encodes_query_values() {
        assert_eq!(percent_encode("org:feat/a b"), "org%3Afeat%2Fa%20b");
    }
}

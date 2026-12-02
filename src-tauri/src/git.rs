//! Git on the local clone of a repo (`repos.path`): read-only queries, and the update
//! from its remotes of *Refresh* (`update_from_remote`).

use std::io;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

/// Branch of the repo. A branch can exist locally, in a remote, or in both.
#[derive(Debug, Serialize, PartialEq)]
pub struct Branch {
    /// Name without remote prefix (`feat/x`, not `origin/feat/x`).
    pub name: String,
    pub local: bool,
    pub remote: bool,
}

/// Local and remote branches of the repo cloned in `path`, sorted by name.
pub fn list_branches(path: &Path) -> io::Result<Vec<Branch>> {
    let stdout = run_git(path, &["for-each-ref", "--format=%(refname)", "refs/heads", "refs/remotes"])?;
    Ok(parse_refs(&stdout))
}

/// Branch checked out in `path` (a repo or any folder inside it). `None` when HEAD is
/// detached (no branch checked out).
pub fn current_branch(path: &Path) -> io::Result<Option<String>> {
    let stdout = run_git(path, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    Ok(parse_head(&stdout))
}

/// Output of `git rev-parse --abbrev-ref HEAD`: the branch, or `HEAD` when detached.
fn parse_head(text: &str) -> Option<String> {
    match text.trim() {
        "" | "HEAD" => None,
        branch => Some(branch.to_string()),
    }
}

/// Brings the local clone in `path` up to date with its remotes: fetches every remote
/// (pruning deleted branches) and fast-forwards the checked-out branch to its upstream.
/// Never merges nor touches local changes: if the branch diverged or local changes would
/// be overwritten, git refuses and its message is the error. Nothing is merged when HEAD
/// is detached, the branch has no upstream or it is already up to date.
///
/// `token`: GitHub token of the repo account, sent only to github.com over HTTPS (an SSH
/// remote uses its keys). It goes in the environment, never in the command line.
pub fn update_from_remote(path: &Path, token: Option<&str>) -> io::Result<()> {
    let env = auth_env(token);
    run_git_with(path, &["fetch", "--all", "--prune"], &env)?;
    if current_branch(path)?.is_none() {
        return Ok(());
    }
    // Fails when the branch has no upstream: nothing to update.
    if run_git(path, &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]).is_err() {
        return Ok(());
    }
    let behind = run_git(path, &["rev-list", "--count", "HEAD..@{u}"])?;
    if behind.trim() == "0" {
        return Ok(());
    }
    run_git(path, &["merge", "--ff-only", "@{u}"]).map(|_| ())
}

/// Environment for a git command that may go to the network: never asks for credentials
/// (no console nor credential manager window) and, with a token, authenticates to
/// github.com with it (`GIT_CONFIG_*`, git 2.31+).
fn auth_env(token: Option<&str>) -> Vec<(&'static str, String)> {
    let mut env = vec![("GIT_TERMINAL_PROMPT", "0".to_string()), ("GCM_INTERACTIVE", "never".to_string())];
    if let Some(token) = token {
        let credentials = base64(format!("x-access-token:{token}").as_bytes());
        env.push(("GIT_CONFIG_COUNT", "1".to_string()));
        env.push(("GIT_CONFIG_KEY_0", "http.https://github.com/.extraheader".to_string()));
        env.push(("GIT_CONFIG_VALUE_0", format!("AUTHORIZATION: basic {credentials}")));
    }
    env
}

/// Standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                text.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 0x3f) as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// Runs `git -C path <args>` without a console window and returns its stdout.
fn run_git(path: &Path, args: &[&str]) -> io::Result<String> {
    run_git_with(path, args, &[])
}

/// `run_git` with extra environment variables.
fn run_git_with(path: &Path, args: &[&str], env: &[(&str, String)]) -> io::Result<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(path).args(args);
    command.envs(env.iter().map(|(key, value)| (*key, value.as_str())));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Does not open a console window for git.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Turns full ref names (one per line) into branches. Local and remote refs with the
/// same name become one branch; the `HEAD` pointer of each remote is skipped.
fn parse_refs(text: &str) -> Vec<Branch> {
    let mut branches: Vec<Branch> = Vec::new();
    for line in text.lines().map(str::trim) {
        let (name, local) = if let Some(name) = line.strip_prefix("refs/heads/") {
            (name, true)
        } else if let Some(rest) = line.strip_prefix("refs/remotes/") {
            match rest.split_once('/') {
                Some((_remote, name)) if name != "HEAD" => (name, false),
                _ => continue,
            }
        } else {
            continue;
        };
        match branches.iter_mut().find(|branch| branch.name == name) {
            Some(branch) if local => branch.local = true,
            Some(branch) => branch.remote = true,
            None => branches.push(Branch {
                name: name.to_string(),
                local,
                remote: !local,
            }),
        }
    }
    branches.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.name.cmp(&b.name)));
    branches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_local_and_remote_branches_and_skips_head() {
        let refs = "refs/heads/main\n\
                    refs/heads/feat/local-only\n\
                    refs/remotes/origin/HEAD\n\
                    refs/remotes/origin/main\n\
                    refs/remotes/origin/Develop\n";
        assert_eq!(
            parse_refs(refs),
            vec![
                Branch { name: "Develop".to_string(), local: false, remote: true },
                Branch { name: "feat/local-only".to_string(), local: true, remote: false },
                Branch { name: "main".to_string(), local: true, remote: true },
            ]
        );
    }

    #[test]
    fn encodes_base64_with_padding() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"x-access-token:abc"), "eC1hY2Nlc3MtdG9rZW46YWJj");
    }

    #[test]
    fn auth_env_sends_the_token_only_to_github() {
        let env = auth_env(Some("abc"));
        assert!(env.contains(&("GIT_TERMINAL_PROMPT", "0".to_string())));
        assert!(env.contains(&("GIT_CONFIG_KEY_0", "http.https://github.com/.extraheader".to_string())));
        assert!(env.contains(&("GIT_CONFIG_VALUE_0", "AUTHORIZATION: basic eC1hY2Nlc3MtdG9rZW46YWJj".to_string())));
        assert!(!auth_env(None).iter().any(|(key, _)| key.starts_with("GIT_CONFIG")));
    }

    #[test]
    fn empty_output_has_no_branches() {
        assert!(parse_refs("").is_empty());
    }

    #[test]
    fn head_is_the_branch_or_none_when_detached() {
        assert_eq!(parse_head("feat/x
"), Some("feat/x".to_string()));
        assert_eq!(parse_head("HEAD
"), None);
        assert_eq!(parse_head(""), None);
    }
}

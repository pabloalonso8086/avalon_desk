//! Read-only git queries on the local clone of a repo (`repos.path`).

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

/// Runs `git -C path <args>` without a console window and returns its stdout.
fn run_git(path: &Path, args: &[&str]) -> io::Result<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(path).args(args);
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

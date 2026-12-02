//! Links the branches and issues that Claude Code creates in a terminal to the macro
//! working there (`spec/data-model.md`, "Vincular rama e issue a una macro").
//!
//! The Claude Code hook (`claude_hooks.rs`) reports every Bash command that may create a
//! branch or an issue (Faro's `harness.js rama` / `asignar-tarea`, `git switch -c`,
//! `git checkout -b`, `gh issue create`), with its output and the branch checked out after
//! it. The terminal knows its macro (`Terminals::link`, set when Avalon sends it a command
//! of the macro). Here the command is read and the branch and issue it created are linked
//! to that macro; if another macro already has them, both are merged
//! (`db/macro_merge.rs`), notes included.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::Database;
use crate::db::item_ref::{ItemKind, ItemRef};
use crate::db::macro_merge;
use crate::github::MAIN_BRANCHES;
use crate::notes::Notes;
use crate::terminal::Terminals;

/// Event: a macro was merged into another one (`MacrosMerged`).
pub const MERGED_EVENT: &str = "macros-merged";
/// Event: a macro got a branch or an issue from its terminal (`{ macroId }`).
pub const LINKED_EVENT: &str = "macro-linked";

/// A Bash command run by Claude Code, as reported by the hook.
#[derive(Debug, Clone, Deserialize)]
pub struct GitActivity {
    pub command: String,
    #[serde(default)]
    pub output: String,
    /// Branch checked out after the command (`git rev-parse --abbrev-ref HEAD`).
    #[serde(default)]
    pub branch: String,
}

/// What a command created.
#[derive(Debug, Default, PartialEq)]
pub struct Detected {
    pub branch: Option<String>,
    pub issue: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MacrosMerged {
    pub from: i64,
    pub into: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MacroLinked {
    macro_id: i64,
}

/// Links what the command created to the macro of the terminal, if it has one.
pub fn apply(app: &AppHandle, terminal_id: u32, activity: &GitActivity) {
    let Some(macro_id) = app.state::<Terminals>().linked_macro(terminal_id) else {
        return;
    };
    let Some(found) = detect(activity) else {
        return;
    };
    let linked = {
        let db = app.state::<Database>();
        let conn = match db.0.lock() {
            Ok(conn) => conn,
            Err(poisoned) => poisoned.into_inner(),
        };
        macro_merge::link(&conn, macro_id, found.branch.as_deref(), found.issue)
    };
    match linked {
        Ok(linked) => {
            if let Some(from) = linked.merged {
                after_merge(app, from, linked.macro_id);
            } else if linked.changed {
                let _ = app.emit(LINKED_EVENT, MacroLinked { macro_id });
            }
        }
        Err(error) => eprintln!("Macro link: {error}"),
    }
}

/// After merging macro `from` into `into` in the database: its notes are appended to
/// those of `into`, its terminals now work for `into`, and the frontend is told.
pub fn after_merge(app: &AppHandle, from: i64, into: i64) {
    let notes = app.state::<Notes>();
    if let Err(error) = notes.merge(ItemRef::new(ItemKind::Macro, from), ItemRef::new(ItemKind::Macro, into)) {
        eprintln!("Macro merge, notes: {error}");
    }
    app.state::<Terminals>().relink(from, into);
    let _ = app.emit(MERGED_EVENT, MacrosMerged { from, into });
}

/// Branch and issue created by the command, if any.
pub fn detect(activity: &GitActivity) -> Option<Detected> {
    let words = words(&activity.command);
    let branch = if creates_branch(&words) { usable_branch(&activity.branch) } else { None };
    let issue = if creates_issue(&words) { issue_in_url(&activity.output) } else { None };
    if branch.is_none() && issue.is_none() {
        return None;
    }
    Some(Detected { branch, issue })
}

/// Words of a shell command, without quotes.
fn words(command: &str) -> Vec<&str> {
    command
        .split_whitespace()
        .map(|word| word.trim_matches(|c| c == '"' || c == '\''))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Whether a word separates two commands (`&&`, `;`, `|`…).
fn is_separator(word: &str) -> bool {
    matches!(word, "&&" | "||" | ";" | "|" | "&")
}

/// Words of each simple command after the `git <subcommand>` or the `harness.js` word.
fn after<'a>(words: &[&'a str], starts: impl Fn(&[&str]) -> Option<usize>) -> Vec<Vec<&'a str>> {
    let mut found = Vec::new();
    let mut index = 0;
    while index < words.len() {
        if let Some(skip) = starts(&words[index..]) {
            let rest: Vec<&str> =
                words[index + skip..].iter().copied().take_while(|word| !is_separator(word)).collect();
            index += skip + rest.len();
            found.push(rest);
        } else {
            index += 1;
        }
    }
    found
}

fn harness(words: &[&str]) -> Option<usize> {
    let word = words[0].trim_end_matches(';').replace('\\', "/");
    (word == "harness.js" || word.ends_with("/harness.js")).then_some(1)
}

fn git(subcommands: &'static [&'static str]) -> impl Fn(&[&str]) -> Option<usize> {
    move |words: &[&str]| (words.len() > 1 && words[0] == "git" && subcommands.iter().any(|s| *s == words[1])).then_some(2)
}

fn creates_branch(words: &[&str]) -> bool {
    let by_harness = after(words, harness).iter().any(|rest| rest.first().is_some_and(|w| *w == "rama" || *w == "branch"));
    let by_switch = after(words, git(&["switch"]))
        .iter()
        .any(|rest| rest.iter().any(|w| matches!(*w, "-c" | "-C" | "--create" | "--force-create")));
    let by_checkout =
        after(words, git(&["checkout"])).iter().any(|rest| rest.iter().any(|w| matches!(*w, "-b" | "-B")));
    by_harness || by_switch || by_checkout
}

fn creates_issue(words: &[&str]) -> bool {
    let by_harness =
        after(words, harness).iter().any(|rest| rest.first().is_some_and(|w| *w == "asignar-tarea" || *w == "asignar"));
    let by_gh = words.windows(3).any(|w| w == ["gh", "issue", "create"]);
    by_harness || by_gh
}

/// The checked out branch, unless detached or a main branch.
fn usable_branch(branch: &str) -> Option<String> {
    let branch = branch.trim();
    if branch.is_empty() || branch == "HEAD" || MAIN_BRANCHES.iter().any(|main| *main == branch) {
        return None;
    }
    Some(branch.to_string())
}

/// Number of the first issue URL (`…/issues/<N>`) in the output.
fn issue_in_url(output: &str) -> Option<i64> {
    output.match_indices("/issues/").find_map(|(at, marker)| {
        let digits: String = output[at + marker.len()..].chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn activity(command: &str, output: &str, branch: &str) -> GitActivity {
        GitActivity { command: command.into(), output: output.into(), branch: branch.into() }
    }

    #[test]
    fn detects_the_branch_created_by_faro() {
        let found = detect(&activity(
            "node .faro/harness.js rama hotfix \"v2 incidentes\" --issue 7",
            "Rama creada",
            "hotfix/7-v2-incidentes",
        ));
        assert_eq!(found, Some(Detected { branch: Some("hotfix/7-v2-incidentes".into()), issue: None }));
    }

    #[test]
    fn detects_branches_created_with_git() {
        assert!(detect(&activity("git switch -c feat/x", "", "feat/x")).is_some());
        assert!(detect(&activity("git fetch && git checkout -b feat/y origin/main", "", "feat/y")).is_some());
    }

    #[test]
    fn ignores_switching_to_an_existing_branch() {
        assert_eq!(detect(&activity("git switch feat/x", "", "feat/x")), None);
        assert_eq!(detect(&activity("git checkout feat/x && git log -b", "", "feat/x")), None);
        assert_eq!(detect(&activity("git status", "", "feat/x")), None);
    }

    #[test]
    fn ignores_main_branches_and_detached_heads() {
        assert_eq!(detect(&activity("git switch -c main", "", "main")), None);
        assert_eq!(detect(&activity("git checkout -b x", "", "HEAD")), None);
        assert_eq!(detect(&activity("git checkout -b x", "", "")), None);
    }

    #[test]
    fn detects_the_issue_created() {
        let output = "Issue creado: https://github.com/o/r/issues/42\n";
        let found = detect(&activity("node harness.js asignar-tarea \"Export\" pablo export --tipo feat", output, "develop"));
        assert_eq!(found, Some(Detected { branch: None, issue: Some(42) }));
        let found = detect(&activity("gh issue create --title x", "https://github.com/o/r/issues/9", "feat/a"));
        assert_eq!(found, Some(Detected { branch: None, issue: Some(9) }));
    }

    #[test]
    fn ignores_issue_urls_of_other_commands() {
        assert_eq!(detect(&activity("gh issue view 3", "https://github.com/o/r/issues/3", "develop")), None);
    }

    #[test]
    fn reads_the_issue_number_of_the_url() {
        assert_eq!(issue_in_url("see /issues/ and /issues/15#x"), Some(15));
        assert_eq!(issue_in_url("nothing"), None);
    }
}

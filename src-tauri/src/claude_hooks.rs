//! Installs the Claude Code hooks that tell Avalon the state of Claude in each terminal.
//!
//! - Writes `hooks/avalon-agent-state.ps1` in the Claude Code config folder
//!   (`CLAUDE_CONFIG_DIR`, or `~/.claude`). The file is managed by Avalon: it is rewritten
//!   on every start.
//! - Adds the hook entries that run it to `settings.json` of that folder, once. Everything
//!   else in the file is kept (key order included); a copy is saved before the first change.
//!
//! The script only acts inside a terminal of Avalon (`AVALON_TERMINAL_ID` and
//! `AVALON_AGENT_DIR`, see `terminal.rs`); in any other terminal it exits at once. It writes
//! one file per event in `AVALON_AGENT_DIR`, read by `agent_state.rs`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

/// Name of the script, also used to recognize our entries in `settings.json`.
pub const SCRIPT_NAME: &str = "avalon-agent-state.ps1";
/// Copy of `settings.json` saved before Avalon changes it for the first time.
const BACKUP_NAME: &str = "settings.json.avalon-backup";

/// Hook events used, whether each one runs in the background (`async`) and its matcher.
/// `SessionEnd` runs in the foreground: Claude Code is exiting and could end a background
/// hook. `PostToolUse` only for `Bash`: it tells the branches and issues Claude creates
/// (`macro_link.rs`).
const EVENTS: &[(&str, bool, Option<&str>)] = &[
    ("SessionStart", true, None),
    ("UserPromptSubmit", true, None),
    ("Notification", true, None),
    ("Stop", true, None),
    ("SessionEnd", false, None),
    ("PostToolUse", true, Some("Bash")),
];

const SCRIPT: &str = r#"# Installed by Avalon. Managed by Avalon: it is rewritten every time Avalon starts.
# Tells Avalon the state of Claude Code in its terminals. Outside them it does nothing.

if ([string]::IsNullOrWhiteSpace($env:AVALON_TERMINAL_ID)) { exit 0 }
if ([string]::IsNullOrWhiteSpace($env:AVALON_AGENT_DIR)) { exit 0 }
if (-not (Test-Path -LiteralPath $env:AVALON_AGENT_DIR -PathType Container)) { exit 0 }

# Raw UTF-8, whatever the code page of the console.
$reader = New-Object System.IO.StreamReader([Console]::OpenStandardInput(), [System.Text.Encoding]::UTF8)
$text = $reader.ReadToEnd()
try {
    $payload = if ([string]::IsNullOrWhiteSpace($text)) { $null } else { $text | ConvertFrom-Json }
} catch {
    exit 0
}
if ($null -eq $payload) { exit 0 }
# Events of subagents do not change the state of the session.
if (-not [string]::IsNullOrWhiteSpace($payload.agent_id)) { exit 0 }

function Write-Record($record) {
    try {
        $ts = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
        $record["ts"] = $ts
        $json = $record | ConvertTo-Json -Compress -Depth 4
        $name = "$($env:AVALON_TERMINAL_ID)-$ts-$([guid]::NewGuid().ToString('N'))"
        $tmp = Join-Path $env:AVALON_AGENT_DIR "$name.tmp"
        # Written aside and renamed: Avalon only reads complete files.
        [System.IO.File]::WriteAllText($tmp, $json, (New-Object System.Text.UTF8Encoding($false)))
        Move-Item -LiteralPath $tmp -Destination (Join-Path $env:AVALON_AGENT_DIR "$name.json") -Force
    } catch {
    }
}

# A Bash command that may create a branch or an issue: Avalon links them to the macro of
# the terminal. The command, its output and the branch checked out afterwards.
if ([string]$payload.hook_event_name -eq "PostToolUse") {
    if ([string]$payload.tool_name -ne "Bash") { exit 0 }
    $command = [string]$payload.tool_input.command
    if ($command -notmatch '(harness\.js.*\b(rama|branch|asignar-tarea|asignar)\b)|(\bgit\s+(switch|checkout)\b)|(\bgh\s+issue\s+create\b)') { exit 0 }
    $branch = ""
    $cwd = [string]$payload.cwd
    if (-not [string]::IsNullOrWhiteSpace($cwd)) {
        try { $branch = [string](& git -C $cwd rev-parse --abbrev-ref HEAD 2>$null) } catch { }
    }
    $response = $payload.tool_response
    $output = ""
    if ($response -is [string]) { $output = $response }
    elseif ($null -ne $response) {
        $output = (@([string]$response.stdout, [string]$response.stderr) -join "`n")
        if ([string]::IsNullOrWhiteSpace($output)) { $output = $response | ConvertTo-Json -Compress -Depth 4 }
    }
    if ($output.Length -gt 20000) { $output = $output.Substring(0, 20000) }
    Write-Record ([ordered]@{
        terminal_id = [string]$env:AVALON_TERMINAL_ID
        git = [ordered]@{ command = $command; output = $output; branch = $branch.Trim() }
    })
    exit 0
}

$state = $null
switch ([string]$payload.hook_event_name) {
    "SessionStart" { $state = "idle" }
    "UserPromptSubmit" { $state = "working" }
    "Stop" { $state = "done" }
    "SessionEnd" { $state = "ended" }
    "Notification" {
        $type = [string]$payload.notification_type
        if ($type -eq "permission_prompt" -or $type -eq "elicitation_dialog") { $state = "waiting" }
        elseif ([string]::IsNullOrWhiteSpace($type) -and ([string]$payload.message) -match "permission") { $state = "waiting" }
    }
}
if ($null -eq $state) { exit 0 }

Write-Record ([ordered]@{
    terminal_id = [string]$env:AVALON_TERMINAL_ID
    state = $state
    session_id = [string]$payload.session_id
    transcript_path = [string]$payload.transcript_path
})
exit 0
"#;

/// Config folder of Claude Code: `CLAUDE_CONFIG_DIR`, or `.claude` in the user folder.
fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".claude"))
}

/// Installs the script and the hooks. Errors are only logged: without hooks, the terminals
/// simply show no Claude state.
pub fn install() {
    let Some(dir) = config_dir() else {
        eprintln!("Claude hooks: no user folder");
        return;
    };
    if let Err(error) = install_in(&dir) {
        eprintln!("Claude hooks: {error}");
    }
}

fn install_in(dir: &Path) -> io::Result<()> {
    let hooks_dir = dir.join("hooks");
    fs::create_dir_all(&hooks_dir)?;
    let script = hooks_dir.join(SCRIPT_NAME);
    if fs::read_to_string(&script).ok().as_deref() != Some(SCRIPT) {
        fs::write(&script, SCRIPT)?;
    }

    let settings_path = dir.join("settings.json");
    let text = match fs::read_to_string(&settings_path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let mut settings: Value = match text.as_deref().map(str::trim) {
        None | Some("") => json!({}),
        // A file we cannot read as JSON is never touched.
        Some(text) => serde_json::from_str(text).map_err(|error| io::Error::other(format!("settings.json: {error}")))?,
    };
    if !add_hooks(&mut settings, &command(&script)) {
        return Ok(());
    }

    let backup = dir.join(BACKUP_NAME);
    if text.is_some() && !backup.exists() {
        fs::copy(&settings_path, &backup)?;
    }
    let mut output = serde_json::to_string_pretty(&settings).map_err(io::Error::other)?;
    output.push('\n');
    let tmp = dir.join("settings.json.avalon-tmp");
    fs::write(&tmp, output)?;
    fs::rename(&tmp, &settings_path)
}

/// Command of a hook entry: runs the script with PowerShell.
fn command(script: &Path) -> String {
    format!(
        "powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        script.display()
    )
}

/// Adds the missing hook entries. Returns whether `settings` changed. An event that
/// already runs the script (any command naming it) is left as it is.
fn add_hooks(settings: &mut Value, command: &str) -> bool {
    let Some(root) = settings.as_object_mut() else {
        return false;
    };
    let hooks = root.entry("hooks").or_insert_with(|| Value::Object(Map::new()));
    let Some(hooks) = hooks.as_object_mut() else {
        // `hooks` exists but is not an object: not ours to fix.
        return false;
    };
    let mut changed = false;
    for (event, background, matcher) in EVENTS {
        let groups = hooks.entry(*event).or_insert_with(|| Value::Array(Vec::new()));
        let Some(groups) = groups.as_array_mut() else {
            continue;
        };
        if groups.iter().any(runs_script) {
            continue;
        }
        let mut hook = json!({ "type": "command", "command": command, "timeout": 10 });
        if *background {
            hook["async"] = Value::Bool(true);
        }
        let mut group = json!({ "hooks": [hook] });
        if let Some(matcher) = matcher {
            group["matcher"] = Value::from(*matcher);
        }
        groups.push(group);
        changed = true;
    }
    changed
}

/// Whether a group of hooks runs our script.
fn runs_script(group: &Value) -> bool {
    group["hooks"].as_array().is_some_and(|hooks| {
        hooks
            .iter()
            .any(|hook| hook["command"].as_str().is_some_and(|command| command.contains(SCRIPT_NAME)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMAND: &str = "powershell -File \"C:\\x\\avalon-agent-state.ps1\"";

    #[test]
    fn adds_every_event_once_and_keeps_the_rest() {
        let mut settings = json!({
            "theme": "dark",
            "hooks": {
                "SessionStart": [{ "matcher": "startup", "hooks": [{ "type": "command", "command": "other" }] }]
            }
        });
        assert!(add_hooks(&mut settings, COMMAND));
        assert_eq!(settings["theme"], "dark");
        let start = settings["hooks"]["SessionStart"].as_array().unwrap();
        assert_eq!(start.len(), 2);
        assert_eq!(start[0]["hooks"][0]["command"], "other");
        for (event, background, matcher) in EVENTS {
            let group = settings["hooks"][*event].as_array().unwrap().last().unwrap();
            let hook = &group["hooks"][0];
            assert_eq!(hook["command"], COMMAND);
            assert_eq!(hook["async"].as_bool().unwrap_or(false), *background);
            assert_eq!(group["matcher"].as_str(), *matcher);
        }

        // Second run: nothing to add.
        let before = settings.clone();
        assert!(!add_hooks(&mut settings, COMMAND));
        assert_eq!(settings, before);
    }

    #[test]
    fn keeps_the_order_of_existing_keys() {
        let mut settings: Value = serde_json::from_str(r#"{"z": 1, "a": 2}"#).unwrap();
        add_hooks(&mut settings, COMMAND);
        let keys: Vec<&String> = settings.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["z", "a", "hooks"]);
    }

    #[test]
    fn leaves_unexpected_shapes_alone() {
        let mut settings = json!({ "hooks": "nope" });
        assert!(!add_hooks(&mut settings, COMMAND));
        let mut settings = json!([1, 2]);
        assert!(!add_hooks(&mut settings, COMMAND));
    }

    #[test]
    fn installs_in_a_folder_and_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("avalon-claude-hooks-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), "{\"theme\": \"dark\"}").unwrap();

        install_in(&dir).unwrap();
        assert!(dir.join("hooks").join(SCRIPT_NAME).is_file());
        assert_eq!(fs::read_to_string(dir.join(BACKUP_NAME)).unwrap(), "{\"theme\": \"dark\"}");
        let first = fs::read_to_string(dir.join("settings.json")).unwrap();
        assert!(first.contains(SCRIPT_NAME));

        install_in(&dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join("settings.json")).unwrap(), first);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn never_touches_invalid_json() {
        let dir = std::env::temp_dir().join(format!("avalon-claude-hooks-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), "{ not json").unwrap();
        assert!(install_in(&dir).is_err());
        assert_eq!(fs::read_to_string(dir.join("settings.json")).unwrap(), "{ not json");
        let _ = fs::remove_dir_all(&dir);
    }
}

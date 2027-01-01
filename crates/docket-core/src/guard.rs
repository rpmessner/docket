//! Scoped `PreToolUse` checks; this is not a shell sandbox.
pub(crate) mod python;
mod shell;

use serde::Deserialize;
use std::path::Path;

/// A Claude Code, Codex, Pi or Antigravity `PreToolUse` event.
#[derive(Debug, Deserialize)]
pub struct HookEvent {
    cwd: Option<String>,
    #[serde(alias = "toolName")]
    tool_name: Option<String>,
    #[serde(alias = "input")]
    tool_input: Option<Input>,
    #[serde(rename = "toolCall")]
    tool_call: Option<ToolCall>,
}

#[derive(Debug, Deserialize)]
struct ToolCall {
    name: Option<String>,
    args: Option<Input>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Input {
    Fields(Fields),
    Patch(String),
    Other(serde::de::IgnoredAny),
}

#[derive(Debug, Deserialize)]
struct Fields {
    #[serde(alias = "cmd", alias = "CommandLine")]
    command: Option<String>,
    #[serde(alias = "file_path", alias = "Path")]
    path: Option<String>,
    #[serde(alias = "cwd")]
    workdir: Option<String>,
    #[serde(alias = "input")]
    patch: Option<String>,
}

/// Antigravity requires a JSON decision; other callers use the hook exit code.
#[derive(Debug)]
pub struct Decision {
    pub antigravity: bool,
    pub refusal: Option<String>,
}

impl HookEvent {
    /// Check a tool call without running it.
    #[must_use]
    pub fn evaluate(&self, cwd: &Path) -> Decision {
        Decision {
            antigravity: self.tool_call.is_some(),
            refusal: self.check(cwd).err(),
        }
    }

    fn check(&self, cwd: &Path) -> Result<(), String> {
        let (name, input) = if let Some(call) = &self.tool_call {
            (call.name.as_deref(), call.args.as_ref())
        } else {
            (self.tool_name.as_deref(), self.tool_input.as_ref())
        };
        let cwd = self
            .cwd
            .as_ref()
            .map_or_else(|| cwd.to_owned(), |dir| cwd.join(dir));
        let tool = name.ok_or("PreToolUse payload has no tool name")?;
        if tool == "apply_patch" {
            let patch = match input {
                Some(Input::Patch(text)) => Some(text.as_str()),
                Some(Input::Fields(fields)) => {
                    fields.patch.as_deref().or(fields.command.as_deref())
                }
                Some(Input::Other(_)) | None => None,
            }
            .ok_or("PreToolUse payload has no patch text")?;
            return check_patch(patch, &cwd);
        }
        if matches!(
            tool,
            "Bash" | "bash" | "run_command" | "shell_command" | "exec_command"
        ) {
            let Some(Input::Fields(fields)) = input else {
                return Err("PreToolUse payload has no shell input".into());
            };
            let command = fields
                .command
                .as_deref()
                .ok_or("PreToolUse payload has no shell command")?;
            let cwd = fields
                .workdir
                .as_ref()
                .map_or_else(|| cwd.clone(), |dir| cwd.join(dir));
            return shell::check(command, &cwd);
        }
        if matches!(
            tool,
            "Edit" | "Write" | "MultiEdit" | "edit" | "write" | "edit_file" | "write_file"
        ) {
            let Some(Input::Fields(fields)) = input else {
                return Err("PreToolUse payload has no file input".into());
            };
            let target = fields
                .path
                .as_deref()
                .filter(|path| !path.is_empty())
                .ok_or("PreToolUse payload has no file path")?;
            if self.tool_call.is_some() || matches!(tool, "edit" | "write") {
                return python::write_path(&cwd, &normalize_tool_path(target));
            }
            return python::write_path(&cwd, target);
        }
        Ok(())
    }
}

fn normalize_tool_path(path: &str) -> String {
    // Pi and Antigravity normalize these pasted path forms before opening the file.
    path.strip_prefix('@').unwrap_or(path).replace(
        |ch| {
            matches!(
                ch,
                '\u{a0}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
            )
        },
        " ",
    )
}

fn check_patch(patch: &str, cwd: &Path) -> Result<(), String> {
    let mut has_paths = false;
    for line in patch.lines() {
        for header in ["*** Add File: ", "*** Update File: ", "*** Move to: "] {
            if let Some(path) = line.strip_prefix(header) {
                has_paths = true;
                python::write_path(cwd, path)?;
            }
        }
        has_paths |= line.starts_with("*** Delete File: ");
    }
    if !has_paths {
        return Err("could not read the file paths in apply_patch".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::shell;
    use std::path::Path;

    #[test]
    fn destructive_shell_rules_distinguish_executable_words_from_data() {
        let cwd = Path::new("/");
        for (command, denial) in [
            ("git reset --hard", "git reset --hard"),
            ("git clean -ffdx", "git clean with force"),
            ("git branch --delete --force old", "git branch -D"),
            ("git checkout -- :/", "broad git checkout/restore"),
            (
                "git restore --source=HEAD -- ./",
                "broad git checkout/restore",
            ),
            ("git push origin +HEAD:refs/heads/master", "main and master"),
            ("pkill -fx job", "kill <pid>"),
            ("pkill --full job", "kill <pid>"),
            ("/usr/bin/killall job", "kill <pid>"),
            ("command -- rm temp", "/usr/bin/rm"),
        ] {
            assert!(
                shell::check(command, cwd).unwrap_err().contains(denial),
                "{command}"
            );
        }
        for command in [
            "git reset --mixed HEAD",
            "git clean -n",
            "git branch -d old",
            "git checkout -- path",
            "git restore --source=HEAD path",
            "git push origin feat/topic:feat/topic",
            "pkill -x job",
            "kill 42",
            "/usr/bin/rm temp",
            "find . -name rm -print",
            "printf '%s' 'rm temp'",
        ] {
            assert_eq!(shell::check(command, cwd), Ok(()), "{command}");
        }
    }
}

//! What an answer of a session was at, by the tools it called (the owner, 2026-12-25: "a more thorough analysis of what uses tokens the most during development").
use serde_json::Value;

use super::text;

/// The one that weighs the most last: an answer that does several is told by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// Of sums kept before it was told, their records gone.
    #[default]
    Unknown,
    Talk,
    Other,
    Notes,
    Look,
    Help,
    Git,
    Picture,
    Write,
    Drive,
    Build,
}
impl Act {
    pub const ALL: [(Act, &str); 11] = [
        (Act::Unknown, "Not known"),
        (Act::Talk, "Thinking and answering"),
        (Act::Other, "Other tools"),
        (Act::Notes, "Notes, tasks, other sessions"),
        (Act::Look, "Reading files"),
        (Act::Help, "Helpers and the web"),
        (Act::Git, "Git and merging"),
        (Act::Picture, "Looking at pictures"),
        (Act::Write, "Writing code and docs"),
        (Act::Drive, "Driving the game or a page"),
        (Act::Build, "Builds and tests"),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].1
    }
    pub fn of(n: i64) -> Act {
        Self::ALL.get(n as usize).map_or(Act::Unknown, |a| a.0)
    }
}

/// By what a part of an answer's message says it called: nothing, it thinks or answers.
pub fn act(content: &Value) -> Act {
    let parts = content.as_array().into_iter().flatten().filter(|b| text(b, "type") == "tool_use");
    parts.map(|b| tool(&text(b, "name"), b.get("input").unwrap_or(&Value::Null))).max().unwrap_or(Act::Talk)
}
fn tool(name: &str, input: &Value) -> Act {
    match name {
        "Bash" | "PowerShell" => shell(&text(input, "command")),
        "Read" if [".png", ".jpg", ".webp"].iter().any(|e| text(input, "file_path").to_lowercase().ends_with(e)) => Act::Picture,
        "Read" | "Grep" | "Glob" => Act::Look,
        "Edit" | "Write" | "NotebookEdit" => Act::Write,
        "Agent" | "Task" | "Workflow" | "WebSearch" | "WebFetch" => Act::Help,
        "SendMessage" | "ToolSearch" | "Skill" | "Monitor" => Act::Notes,
        n if n.contains("rowser") || n.contains("chrome") => Act::Drive,
        n if n.contains("ccd_") || n.starts_with("Task") => Act::Notes,
        _ => Act::Other,
    }
}
/// A command by the programs it names; one that does several, by the heaviest.
fn shell(command: &str) -> Act {
    let c = command.to_lowercase();
    let words: Vec<&str> = c.split(|c: char| !(c.is_alphanumeric() || "._-".contains(c))).filter(|w| !w.is_empty()).collect();
    let any = |of: &[&str]| words.iter().any(|w| of.contains(w));
    let git = words.windows(2).any(|w| w[0] == "git" && !["show", "grep"].contains(&w[1]));
    if any(&["cargo", "npm", "npm.cmd", "npx", "vitest", "tsc"]) || (c.contains("turn.mjs") && c.contains(" -- ")) {
        Act::Build
    } else if git || any(&["mergedocs.mjs"]) {
        Act::Git
    } else if any(&["turn.mjs", "tell.mjs", "issue.mjs", "showref.mjs"]) {
        Act::Notes
    } else if any(&["drive.mjs", "desk.exe", "ascended.exe"]) {
        Act::Drive
    } else if c.contains("<<") || c.contains("sed -i") || c.contains(".write(") {
        Act::Write
    } else if any(&["cat", "sed", "grep", "rg", "head", "tail", "ls", "find", "wc", "awk", "git", "cut", "diff", "get-content", "select-string"]) {
        Act::Look
    } else {
        Act::Other
    }
}

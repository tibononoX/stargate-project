//! What the owner opens from here by a click: the launcher, and the newest finished game and Ascended Editor, those of the branch every finished
//! piece is merged into. Started as the launcher starts them, by their own dev runner, which builds again first what is behind; one that is open
//! already is brought to the front, never opened twice.
use std::path::{Path, PathBuf};

use winsafe::co;

use crate::read::{machine, place};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Game,
    Editor,
    Launcher,
}
/// In the order they stand in the heading.
pub const ALL: [(What, &str); 3] = [(What::Game, "The game"), (What::Editor, "Ascended Editor"), (What::Launcher, "The launcher")];

const TRUNK: &str = "rust-conversion";

fn rust(repo: &Path) -> PathBuf {
    [".claude", "worktrees", TRUNK, "rust"].iter().fold(repo.to_path_buf(), |p, k| p.join(k))
}

impl What {
    /// How the window it is started from is called, as the launcher calls it: so each knows the other's.
    fn title(self) -> String {
        match self {
            What::Game => format!("Dev runner: {TRUNK}"),
            What::Editor => format!("Ascended Editor: {TRUNK}"),
            What::Launcher => "Stargate Galaxy Launcher (dev)".into(),
        }
    }
    fn program(self) -> &'static str {
        match self {
            What::Game => "desk",
            What::Editor => "ascended",
            What::Launcher => "",
        }
    }

    /// Whether the program that lies there is it, built in that branch's own folder.
    pub fn runs(self, repo: &Path, path: &str) -> bool {
        let built = format!("{}/target/", place::key(&rust(repo).to_string_lossy()));
        let key = place::key(path);
        let name = key.strip_prefix(&built).and_then(|k| k.rsplit('/').next()).and_then(|n| n.strip_prefix(self.program()));
        self != What::Launcher && name.is_some_and(|rest| rest == ".exe" || rest.starts_with('-'))
    }
    /// Whether the window so called is the one it is started from, and built in.
    pub fn begins(self, title: &str) -> bool {
        title.starts_with(&self.title())
    }

    /// What PowerShell is told, to start it.
    pub fn line(self, repo: &Path) -> String {
        let quoted = |s: &str| format!("'{}'", s.replace('\'', "''"));
        let tool = |name: &str| quoted(&rust(repo).join("tools").join(name).to_string_lossy().replace('/', "\\"));
        let which = match self {
            What::Launcher => return format!("& {}", tool("launcher.ps1")),
            What::Game => "",
            What::Editor => " -Program ascended",
        };
        // (The owner's own game takes all turns, once what runs is done, until that window is closed: scripts/turn.mjs, `--play`.)
        let turn = match (self, rust(repo).parent()) {
            (What::Game, Some(tree)) => {
                let script = quoted(&tree.join("scripts").join("turn.mjs").to_string_lossy().replace('/', "\\"));
                format!("try {{ & node {script} --who=owner --play '--for=The game, {TRUNK}' ('--until=' + $PID) }} catch {{}}; ")
            }
            _ => String::new(),
        };
        format!(
            "$Host.UI.RawUI.WindowTitle = {}; Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue; {turn}try {{ & {}{which} -WithGame '--who={TRUNK}' }} \
             catch {{ Write-Host $_ -ForegroundColor Red; Read-Host 'Enter to close' }}",
            quoted(&self.title()),
            tool("dev.ps1"),
        )
    }
}

pub fn open(repo: &Path, what: What) {
    // (Itself first: its runner's window stands open behind it.)
    if machine::front(|_, path| what.runs(repo, path)) || machine::front(|title, _| what.begins(title)) {
        return;
    }
    let policy = ["-NoProfile", "-ExecutionPolicy", "Bypass"];
    let line = what.line(repo);
    // (The game's runner in a window of its own, where its build is seen; the launcher has its own window.)
    if what == What::Launcher {
        start("powershell.exe", &[&policy[..], &["-WindowStyle", "Hidden", "-Command", &line]].concat(), &rust(repo));
    } else {
        apart("powershell.exe", &[&policy[..], &["-Command", &line]].concat(), &rust(repo), true);
    }
}

/// The Claude app, at its sessions that wait.
pub fn claude() {
    apart("claude://code/needs-input", &[], Path::new("."), true);
}

/// The Claude app, at one session: the link its own menu on the taskbar has for each. Given to Windows itself, never to its file browser: that one takes
/// what follows a "=" for a word of its own, and shows the folder of documents (the owner, 2026-12-25: "the file browser of windows").
pub fn session(id: &str) {
    if let Some(link) = link(id) {
        apart(&link, &[], Path::new("."), true);
    }
}
pub fn link(id: &str) -> Option<String> {
    let own = id.strip_prefix("local_").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'));
    own.then(|| format!("claude://code/continue?session={id}"))
}

/// What a notice may open: a page of the web or a folder, never a file, which may be a program.
pub fn may(what: &str) -> bool {
    let link = what.strip_prefix("https://").is_some_and(|rest| !rest.is_empty() && !what.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"'));
    link || (Path::new(what).is_absolute() && Path::new(what).is_dir())
}
pub fn page(what: &str) {
    if may(what) {
        apart(what, &[], Path::new("."), true);
    }
}

/// A file, in the program Windows opens it with.
pub fn show(file: &Path) {
    // (Always between quotes: a "=" or a comma in a name is no word of the file browser's then.)
    shell("explorer.exe", &format!("\"{}\"", file.to_string_lossy().replace('/', "\\")), Path::new("."), true);
}
/// A note left to a session, by its short name (scripts/turn.mjs).
pub fn note(repo: &Path, to: &str, words: &str) {
    let script = repo.join("scripts/turn.mjs");
    start("node.exe", &[&script.to_string_lossy(), "--who=overview", &format!("--to={to}"), &format!("--say={words}")], repo);
}

/// What came into the game sent to the friends' page: scripts/progress.mjs, which goes by what is written for it.
pub fn progress(repo: &Path) {
    start("node.exe", &[&repo.join("scripts/progress.mjs").to_string_lossy()], repo);
}

/// GitHub asked for the branch that names the image of the last build pushed: of this repository's branches it moves that one alone, git's copy of GitHub's.
pub fn image(repo: &Path) {
    let what = "+refs/heads/rebuild-image:refs/remotes/origin/rebuild-image";
    start("git.exe", &["-c", "gc.auto=0", "-c", "credential.interactive=false", "fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "origin", what], repo);
}

/// Windows' word for a program started with no console.
const NONE: u32 = 0x0800_0000;

/// A program started with no window of words, and left to itself.
fn start(program: &str, args: &[&str], at: &Path) {
    use std::process::Stdio;
    let mut c = std::process::Command::new(program);
    // (Nothing of this program's own: see `apart`.)
    c.args(args).current_dir(at).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, NONE);
    c.spawn().ok();
}

/// A program started in a console of its own, and left to itself; `seen`, or its window hidden. By Windows' shell, which gives it nothing of this program's:
/// one renewed (`renew`) says its first word into a pipe that is closed once the old one is gone, and what `std` starts takes that pipe for its own
/// words. The turns' script fell at it, then the game ("The pipe is being closed", the owner, 2026-12-23).
pub fn apart(program: &str, args: &[&str], at: &Path, seen: bool) {
    shell(program, &args.iter().map(|a| quoted(a)).collect::<Vec<_>>().join(" "), at, seen);
}
fn shell(program: &str, parameters: &str, at: &Path, seen: bool) {
    let at = at.to_string_lossy().replace('/', "\\");
    winsafe::ShellExecuteEx(&winsafe::SHELLEXECUTEINFO {
        mask: co::SEE_MASK::NOASYNC | co::SEE_MASK::FLAG_NO_UI,
        file: program,
        parameters: Some(parameters),
        directory: Some(&at),
        show: if seen { co::SW::SHOWNORMAL } else { co::SW::HIDE },
        ..Default::default()
    })
    .ok();
}
/// An argument as Windows' programs read it back: between quotes if it holds a space or one, a quote after a backslash, those before a quote doubled.
pub fn quoted(a: &str) -> String {
    if !a.is_empty() && !a.contains([' ', '\t', '"']) {
        return a.into();
    }
    let (mut out, mut slashes) = (String::from('"'), 0);
    for c in a.chars() {
        if c == '"' {
            out.extend(std::iter::repeat_n('\\', slashes + 1));
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    out.extend(std::iter::repeat_n('\\', slashes));
    out.push('"');
    out
}

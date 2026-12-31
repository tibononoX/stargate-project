//! Where things are kept: the repository, the folder of builds beside it, the Claude app's.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub repo: PathBuf,
    /// The turns (scripts/turn.mjs).
    pub turns: PathBuf,
    /// What was told the overview: the plan, questions (scripts/tell.mjs).
    pub told: PathBuf,
    /// The tickets (scripts/issue.mjs), and the pictures pasted for one not written yet.
    pub issues: PathBuf,
    pub pasted: PathBuf,
    /// The game's runs that are over, a line each.
    pub runs: PathBuf,
    /// The friends' own runs of the game, brought from the site (scripts/players.mjs).
    pub players: PathBuf,
    /// The launcher's own folder on this computer, where the release's game is installed (`read/mine.rs`): asked for by the program alone, never by a trial.
    pub game: Option<PathBuf>,
    /// What friends see on the web (scripts/progress.mjs).
    pub web: PathBuf,
    /// The Claude app's folder of data, and that of its records.
    pub app: PathBuf,
    pub records: PathBuf,
    /// Both the turns and what was told are a trial's own, not the owner's.
    pub own: bool,
    /// It is the laptop's own (docs/workflow/16-the-laptop.md): there is nothing there but the jobs it does.
    pub small: bool,
}

impl Place {
    pub fn of(repo: &Path) -> Place {
        let builds = repo.parent().unwrap_or(repo).join("stargate-build");
        let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
        let told = var("STARGATE_OVERVIEW").unwrap_or_else(|| builds.join("overview"));
        Place {
            repo: repo.to_path_buf(),
            turns: var("STARGATE_TURNS").unwrap_or_else(|| builds.join("turns")),
            issues: told.join("issues"),
            pasted: told.join("pasted"),
            runs: told.join("runs.jsonl"),
            told,
            players: var("STARGATE_RELEASE").unwrap_or_else(|| builds.join("release")).join("players"),
            web: var("STARGATE_PROGRESS").unwrap_or_else(|| builds.join("progress")),
            app: var("LOCALAPPDATA").unwrap_or_default().join("Claude-Data"),
            records: var("USERPROFILE").unwrap_or_default().join(".claude").join("projects"),
            small: false,
            game: None,
            own: ["STARGATE_TURNS", "STARGATE_OVERVIEW"].iter().all(|k| var(k).is_some()),
        }
    }

    /// The laptop's, where its jobs are kept.
    pub fn small(home: &Path) -> Place {
        Place { repo: home.to_path_buf(), turns: home.join("turns"), told: home.join("overview"), small: true, ..Place::default() }
    }

    /// From where the program lies, or where it is run: a checkout of the repository, or the folder of builds beside it.
    pub fn found() -> Option<Place> {
        let from = [std::env::current_exe().ok(), std::env::current_dir().ok()];
        from.iter().flatten().find_map(|p| p.ancestors().find_map(repo_of)).map(|r| Place::of(&r))
    }
}

/// The main checkout `dir` belongs to: itself, that of a worktree, or the one beside the folder of builds.
fn repo_of(dir: &Path) -> Option<PathBuf> {
    let git = dir.join(".git");
    if git.is_dir() {
        return Some(dir.to_path_buf());
    }
    if git.is_file() {
        let told = std::fs::read_to_string(&git).ok()?;
        let into = told.strip_prefix("gitdir:")?.trim().replace('\\', "/");
        return Some(PathBuf::from(into.split("/.git/").next()?));
    }
    let beside = dir.parent()?.join("stargate-react");
    (dir.file_name()? == "stargate-build" && beside.join(".git").is_dir()).then_some(beside)
}

/// A folder's name to compare by: one kind of slash, small letters.
pub fn key(path: &str) -> String {
    path.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

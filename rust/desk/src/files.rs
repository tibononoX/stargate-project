use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct Folder(pub PathBuf);

impl draw::given::Files for Folder {
    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.0.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// A file of the player's, read: in a page, kept in the browser by its name.
pub fn text(file: &Path) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return crate::web::read(&file.file_name()?.to_string_lossy());
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::read_to_string(file).ok()
}
/// A file of the player's, written. False: it could not be.
pub fn keep(file: &Path, text: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    crate::web::write(&file.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(), text);
    #[cfg(target_arch = "wasm32")]
    return true;
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::write(file, text).is_ok()
}

/// The number of this run of the program among those open now. A page has none, and stops where it is asked for one: two of them are told apart by the clock.
pub fn run() -> u32 {
    if cfg!(target_arch = "wasm32") { 0 } else { std::process::id() }
}

/// When any file in it, or in a folder of it, last changed.
pub fn newest(dir: &Path) -> Option<SystemTime> {
    let each = |e: std::fs::DirEntry| {
        let of = e.metadata().ok()?;
        if of.is_dir() { newest(&e.path()) } else { of.modified().ok() }
    };
    std::fs::read_dir(dir).ok()?.flatten().filter_map(each).max()
}

/// rust/, wherever the program is started from; the player's own folder, in the game as a player has it (`away.rs`), wherever that is.
pub fn root() -> Result<PathBuf, String> {
    if crate::away::AWAY {
        return crate::away::own();
    }
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let built = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut all = here.ancestors().chain(built.ancestors()).flat_map(|d| [d.to_path_buf(), d.join("rust")]);
    all.find(|d| d.join("draw/shaders").is_dir()).ok_or("rust/ is not found from here".into())
}

/// Where what only makes it load faster is kept: beside the rest, but in a game the launcher brought (`away.rs`).
pub fn cache(root: &Path) -> PathBuf {
    crate::away::cache().unwrap_or_else(|| root.join("cache"))
}

/// The same folder in the repository's other checkouts (git's worktrees and the one they are of): none where this is no checkout.
pub fn elsewhere(folder: &Path) -> Vec<PathBuf> {
    let of = || {
        let top = folder.ancestors().find(|d| d.join(".git").exists())?;
        let (within, git) = (folder.strip_prefix(top).ok()?, top.join(".git"));
        // (A worktree's is a file that says where its own part of the repository is: `.git/worktrees/<its name>`.)
        let git = match std::fs::read_to_string(&git) {
            Ok(said) => Path::new(said.strip_prefix("gitdir:")?.trim()).ancestors().nth(2)?.to_path_buf(),
            Err(_) => git,
        };
        let trees = std::fs::read_dir(git.join("worktrees")).into_iter().flatten().flatten();
        let trees = trees.filter_map(|e| Some(PathBuf::from(std::fs::read_to_string(e.path().join("gitdir")).ok()?.trim()).parent()?.to_path_buf()));
        let same = |t: &PathBuf| t.canonicalize().ok() == top.canonicalize().ok();
        Some(git.parent().map(Path::to_path_buf).into_iter().chain(trees).filter(|t| !same(t)).map(|t| t.join(within)).filter(|f| f.is_dir()).collect())
    };
    of().unwrap_or_default()
}

/// DirectX's new shader compiler: the one that came with the game, else the newest of the Windows SDK.
pub fn dxc() -> Option<String> {
    // (First, whatever a player's computer says of its own.)
    if let Some(ours) = crate::away::beside("compiler/dxcompiler.dll") {
        return Some(ours.to_string_lossy().into_owned());
    }
    if let Ok(path) = std::env::var("DXC") {
        return Some(path);
    }
    let kits = PathBuf::from(std::env::var("ProgramFiles(x86)").ok()?).join("Windows Kits/10/bin");
    let mut all: Vec<PathBuf> = std::fs::read_dir(kits).ok()?.flatten().map(|d| d.path().join("x64/dxcompiler.dll")).filter(|p| p.exists()).collect();
    all.sort();
    all.pop().map(|p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_found_in_the_other_checkouts() {
        let all = std::env::temp_dir().join(format!("stargate-checkouts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&all);
        let made = |p: &str| std::fs::create_dir_all(all.join(p)).expect("a folder");
        ["main/rust/cache", "main/.git/worktrees/a", "main/.git/worktrees/b", "main/.git/worktrees/gone", "a/rust/cache", "b/rust/cache"].into_iter().for_each(made);
        for name in ["a", "b", "gone"] {
            std::fs::write(all.join(format!("main/.git/worktrees/{name}/gitdir")), format!("{}\n", all.join(name).join(".git").display())).expect("written");
        }
        std::fs::write(all.join("a/.git"), format!("gitdir: {}\n", all.join("main/.git/worktrees/a").display())).expect("written");
        let found = |from: &str| {
            let mut f: Vec<_> =
                elsewhere(&all.join(from).join("rust/cache")).iter().filter_map(|p| Some(p.strip_prefix(&all).ok()?.to_string_lossy().replace('\\', "/"))).collect();
            f.sort();
            f
        };
        assert_eq!(found("a"), ["b/rust/cache", "main/rust/cache"]);
        assert_eq!(found("main"), ["a/rust/cache", "b/rust/cache"]);
        std::fs::remove_dir_all(&all).expect("gone");
    }
}

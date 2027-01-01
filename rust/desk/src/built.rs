//! Which version this is; and which build, for whoever sees only a picture of it: the commit it was made from, whether files had been changed since, when. Found on a thread of
//! its own as the program starts, from the moment the linker wrote in the program and what git keeps of its commits: nothing is told to the compiler, so that
//! no commit makes a build longer.
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Default)]
pub struct Built(Arc<OnceLock<String>>);
impl Built {
    /// Looked for from `root` (`rust/`), once.
    pub fn found(root: &Path) -> Built {
        let built = Built::default();
        let (to, root) = (built.0.clone(), root.to_path_buf());
        let _ = std::thread::Builder::new().name("which build".into()).spawn(move || to.set(told(&root).unwrap_or_else(|| "not known".into())));
        built
    }
    pub fn told(&self) -> String {
        self.0.get().cloned().unwrap_or_default()
    }
}

/// The version: of a release, as it was written beside it (scripts/release.mjs `pack`); a build of ours, the number that comes and `-dev`, by the tags of those
/// that went out (scripts/version.mjs `next`).
pub fn version() -> String {
    #[cfg(target_arch = "wasm32")]
    let released = Some(crate::web::version()).filter(|v| !v.is_empty());
    #[cfg(not(target_arch = "wasm32"))]
    let released = crate::away::beside("version.txt").and_then(|f| std::fs::read_to_string(f).ok()).map(|v| v.trim().to_string());
    released.unwrap_or_else(|| {
        let git = if crate::away::AWAY || cfg!(target_arch = "wasm32") { None } else { crate::files::root().ok().and_then(|r| git_of(&r)) };
        format!("{}-dev", next(&git.map(|g| tags(&g)).unwrap_or_default()))
    })
}
/// The names of git's tags, read as it keeps them: a file each, or all in one.
fn tags(git: &Path) -> Vec<String> {
    // (A worktree's own folder says where the repository's is.)
    let all = std::fs::read_to_string(git.join("commondir")).map_or_else(|_| git.to_path_buf(), |to| git.join(to.trim()));
    let each = std::fs::read_dir(all.join("refs/tags")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let packed = std::fs::read_to_string(all.join("packed-refs")).unwrap_or_default();
    each.chain(packed.lines().filter_map(|l| Some(l.split_once(" refs/tags/")?.1.to_string()))).collect()
}
/// (Those before the game is finished begin with an `a`, and are below all others; the first ones went out without it.)
fn next(tags: &[String]) -> String {
    let of = |t: &String| {
        let v = t.strip_prefix("game-v")?;
        let finished = !v.starts_with('a') && !v.starts_with("0.");
        let mut n = v.trim_start_matches('a').split('.').map(|n| n.parse::<u32>().ok());
        Some((finished, n.next()??, n.next()??, n.next()??))
    };
    let (finished, a, b, _) = tags.iter().filter_map(of).max().unwrap_or_default();
    format!("{}{a}.{}.0", if finished { "" } else { "a" }, b + 1)
}

/// `cc77e10b+, 24 Dec 07:43`: the last commit of that folder before the program was linked; `+`, a source changed between the two.
fn told(root: &Path) -> Option<String> {
    let linked = linked(&read_start(&std::env::current_exe().ok()?)?)?;
    let day = day_of(linked);
    let Some((commit, at)) = std::fs::read_to_string(git_of(root)?.join("logs/HEAD")).ok().and_then(|log| commit_at(&log, linked)) else { return Some(day) };
    let changed = changed(root, at, linked);
    Some(format!("{commit}{}, {day}", if changed { "+" } else { "" }))
}
fn read_start(exe: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut start = vec![0; 4096];
    std::fs::File::open(exe).ok()?.read_exact(&mut start).ok()?;
    Some(start)
}
/// When a Windows program was linked, s since 1970, as its header has it.
fn linked(start: &[u8]) -> Option<u64> {
    let four = |at: usize| start.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let header = four(0x3c)? as usize;
    (start.get(header..header + 4)? == b"PE\0\0").then(|| four(header + 8)).flatten().map(u64::from)
}
/// This checkout's own folder of git's: `.git`, or where a worktree's file says it is.
fn git_of(root: &Path) -> Option<PathBuf> {
    let git = root.ancestors().map(|a| a.join(".git")).find(|g| g.exists())?;
    if git.is_dir() {
        return Some(git);
    }
    let said = std::fs::read_to_string(&git).ok()?;
    let to = PathBuf::from(said.trim().strip_prefix("gitdir:")?.trim());
    Some(if to.is_absolute() { to } else { git.parent()?.join(to) })
}
/// Of git's list of where a checkout stood, the last before that moment: its commit, eight letters of it, and since when.
fn commit_at(log: &str, moment: u64) -> Option<(String, u64)> {
    let each = |line: &str| -> Option<(String, u64)> {
        let (who, _) = line.split_once('\t').unwrap_or((line, ""));
        let mut last = who.rsplit(' ');
        let at = last.nth(1)?.parse().ok()?;
        Some((who.split(' ').nth(1)?.get(..8)?.to_string(), at))
    };
    log.lines().filter_map(each).rfind(|c| c.1 <= moment)
}
/// Whether a source was written between the two (a merge writes its files a moment before git notes it).
fn changed(root: &Path, from: u64, to: u64) -> bool {
    let when = |p: &Path| Some(p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs());
    let mut folders: Vec<PathBuf> = std::fs::read_dir(root).into_iter().flatten().flatten().flat_map(|e| ["src", "shaders", "rules"].map(|s| e.path().join(s))).filter(|p| p.is_dir()).collect();
    while let Some(folder) = folders.pop() {
        for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() {
                folders.push(path);
            } else if when(&path).is_some_and(|w| w > from && w <= to) {
                return true;
            }
        }
    }
    false
}
/// `24 Dec 07:43`, the world's hour (UTC), as the run's own name is.
fn day_of(s: u64) -> String {
    let days = (s / 86_400) as i64;
    // (Days to a date of the calendar, the years begun in March.)
    let z = days + 719_468;
    let of_era = z.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * of_year + 2) / 153;
    let month = ["Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan", "Feb"][m as usize];
    format!("{} {month} {:02}:{:02} UTC", of_year - (153 * m + 2) / 5 + 1, s / 3600 % 24, s / 60 % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_commit_before_it_was_linked_is_told() {
        let log = "0 366e921dae1c4f098906 A B <a@b> 1000 +0100\tcommit: one\n\
                   366e921dae1c4f098906 086d86f558991bb9757e A B <a@b> 2000 +0100\tcommit (merge): two words\n\
                   086d86f558991bb9757e cc77e10b8a23cf6c801b A B <a@b> 3000 +0100\tcommit: three\n";
        assert_eq!(commit_at(log, 2500), Some(("086d86f5".into(), 2000)));
        assert_eq!(commit_at(log, 3000), Some(("cc77e10b".into(), 3000)));
        assert_eq!(commit_at(log, 999), None);
    }

    #[test]
    fn a_build_of_ours_has_the_number_that_comes() {
        let dir = std::env::temp_dir().join(format!("stargate-built-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("refs/tags")).expect("a folder");
        std::fs::create_dir_all(dir.join("worktrees/a")).expect("a folder");
        assert_eq!(next(&tags(&dir)), "a0.1.0");
        std::fs::write(dir.join("packed-refs"), "# pack-refs\n12ab refs/heads/live\n34cd refs/tags/game-v0.9.2\n^56ef\n").expect("written");
        std::fs::write(dir.join("refs/tags/game-v0.10.1"), "").expect("written");
        std::fs::write(dir.join("refs/tags/alpha-dev-build-1.0"), "").expect("written");
        std::fs::write(dir.join("worktrees/a/commondir"), "../..\n").expect("written");
        assert_eq!((next(&tags(&dir)), next(&tags(&dir.join("worktrees/a")))), ("a0.11.0".into(), "a0.11.0".into()));
        let of = |more: &str| next(&["game-v0.10.1".into(), format!("game-v{more}")]);
        assert_eq!([of("a0.2.0"), of("a1.2.7"), of("1.0.0")], ["a0.11.0", "a1.3.0", "1.1.0"]);
        std::fs::remove_dir_all(&dir).expect("cleared");
    }
    #[test]
    fn a_program_s_moment_is_read_from_its_header() {
        let mut exe = vec![0u8; 4096];
        exe[0x3c] = 0x80;
        exe[0x80..0x84].copy_from_slice(b"PE\0\0");
        exe[0x88..0x8c].copy_from_slice(&1_798_094_635u32.to_le_bytes());
        assert_eq!(linked(&exe), Some(1_798_094_635));
        assert_eq!(linked(&[0; 4096]), None);
        assert_eq!(day_of(1_798_094_635), "24 Dec 06:43 UTC");
        assert_eq!(day_of(951_782_400), "29 Feb 00:00 UTC");
    }
}

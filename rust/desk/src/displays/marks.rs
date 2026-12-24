//! One's own marks kept from one run of the game to the next, by world, in a file beside the settings (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/
//! 16-flying-better/06-the-displays.md, step 4): read as the game opens, written as one is made. A line each: the world as `--world` names it, the mark's number, where it is from
//! its planet's middle, m, what is there. A line that cannot be read is left out; no file, none.
use std::path::{Path, PathBuf};

use world::other_world::Which;

use super::go::{MARKS, Mark};
use super::point::small;
use crate::resume::named;

/// In `rust/`, beside `settings.json`; out of git.
pub const FILE: &str = "marks.txt";
/// Its first line: a file of another making is not read.
const KIND: &str = "stargate marks 1";

pub struct Kept {
    file: PathBuf,
    all: Vec<(String, Mark)>,
}
impl Kept {
    pub fn new(root: &Path) -> Kept {
        let file = root.join(FILE);
        let all = std::fs::read_to_string(&file).map(|t| read(&t)).unwrap_or_default();
        Kept { file, all }
    }
    /// Those of a world, as they were made.
    pub fn of(&self, which: Which) -> impl Iterator<Item = Mark> {
        let world = named(which);
        self.all.iter().filter(move |(w, _)| *w == world).map(|(_, m)| *m).take(MARKS)
    }
    /// A world's marks as they are now: the file read again first (another copy of the game may have written its own), theirs put in it, written whole.
    pub fn put(&mut self, which: Which, marks: &[Mark]) {
        if let Ok(t) = std::fs::read_to_string(&self.file) {
            self.all = read(&t);
        }
        let world = named(which);
        self.all.retain(|(w, _)| *w != world);
        self.all.extend(marks.iter().map(|m| (world.clone(), *m)));
        let new = self.file.with_extension("txt.new");
        if let Err(e) = std::fs::write(&new, written(&self.all)).and_then(|()| std::fs::rename(&new, &self.file)) {
            eprintln!("{}: {e}", self.file.display());
        }
    }
}
fn written(all: &[(String, Mark)]) -> String {
    let mut t = format!("{KIND}\n");
    for (w, m) in all {
        let [x, y, z] = m.at;
        t += &format!("{w} {} {x} {y} {z} {}\n", m.n, m.fact.as_str());
    }
    t
}
fn read(t: &str) -> Vec<(String, Mark)> {
    let mut lines = t.lines();
    if lines.next() != Some(KIND) {
        return Vec::new();
    }
    let one = |l: &str| {
        let mut p = l.splitn(6, ' ');
        let (world, n) = (p.next()?, p.next()?.parse().ok()?);
        let mut far = || p.next()?.parse::<f64>().ok().filter(|v| v.is_finite());
        let at = [far()?, far()?, far()?];
        Some((world.to_string(), Mark { n, at, fact: small(p.next().unwrap_or("")) }))
    };
    lines.filter_map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Marks written are read the same, each world's its own; a file of another making, a line cut short: left out.
    #[test]
    fn marks_written_are_read_the_same() {
        let of = |n, x: f64, f: &str| Mark { n, at: [x, -0.1, 1.0 / 3.0], fact: small(f) };
        let all = vec![("3000".to_string(), of(1, 6.0e6, "bare rock")), ("3000,2".to_string(), of(1, 2.0, "")), ("3000".to_string(), of(2, 3.0, "sea"))];
        assert_eq!(read(&written(&all)), all);
        assert!(read("else\n3000 1 1 2 3 sea").is_empty());
        assert_eq!(read(&format!("{KIND}\n3000 1 1 2\n3000 x 1 2 3 a\n3000 4 1 2 NaN a\n3000 4 1 2 3 sea")).len(), 1);
        let folder = std::env::temp_dir().join(format!("stargate-marks-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let (home, away) = (Which::gate(3000), Which::gate(12));
        let mut k = Kept::new(&folder);
        assert_eq!(k.of(home).count(), 0);
        k.put(home, &[of(1, 1.0, "taiga")]);
        // (Another copy of the game, open meanwhile, marks a place of another world: both are kept.)
        Kept::new(&folder).put(away, &[of(1, 5.0, "sea")]);
        k.put(home, &[of(1, 1.0, "taiga"), of(2, 2.0, "sea")]);
        let again = Kept::new(&folder);
        assert_eq!((again.of(home).count(), again.of(away).next()), (2, Some(of(1, 5.0, "sea"))));
        std::fs::remove_dir_all(&folder).expect("its own folder");
    }
}

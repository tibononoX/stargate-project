use std::collections::BTreeMap;
use std::path::Path;

/// The files of `rust/`, by their path from it.
#[derive(Clone, Default)]
pub struct Tree {
    pub files: BTreeMap<String, String>,
}

/// Of the top folder alone: what is made, or kept, out of git.
const LEFT_OUT: [&str; 6] = ["target", "worlds", "out", "answers", "cache", ".cargo"];
const READ: [&str; 7] = ["rs", "wgsl", "mjs", "js", "ts", "toml", "md"];

impl Tree {
    pub fn read(root: &Path) -> Result<Tree, String> {
        let mut t = Tree::default();
        t.folder(root, "").map_err(|e| format!("{}: {e}", root.display()))?;
        Ok(t)
    }

    fn folder(&mut self, dir: &Path, at: &str) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let path = e?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let here = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
            if path.is_dir() {
                if !LEFT_OUT.contains(&here.as_str()) {
                    self.folder(&path, &here)?;
                }
            } else if path.extension().is_some_and(|x| READ.iter().any(|r| x == *r)) {
                self.files.insert(here, std::fs::read_to_string(&path)?.replace("\r\n", "\n"));
            }
        }
        Ok(())
    }

    /// Our own code: not what is made from something else (a folder `made`, but for the Rust in one, which is always written by hand).
    pub fn sources(&self) -> impl Iterator<Item = (&str, &str)> {
        self.files.iter().filter(|(p, _)| (!p.contains("/made/") || p.ends_with(".rs")) && [".rs", ".wgsl", ".mjs", ".js", ".ts"].iter().any(|e| p.ends_with(e))).map(|(p, t)| (p.as_str(), t.as_str()))
    }
    pub fn pages(&self) -> impl Iterator<Item = (&str, &str)> {
        self.files.iter().filter(|(p, _)| p.starts_with("docs/systems/")).map(|(p, t)| (p.as_str(), t.as_str()))
    }
}

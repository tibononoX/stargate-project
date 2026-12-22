//! The show's resources moved with their folder (the owner, 2026-12-22: "When changing the storage folder, already tagged and kept images
//! should transfer"): a folder chosen, every picture the index has and every one the tool kept (`pictures/`) go there with their tags,
//! the frames given their short names (`names::frame_name`) on the way; the tags joined to those already there, the index's lines too.
//! Nothing there is written over: a picture whose name is taken stays where it was, with its line, and is said. Pictures put in by hand
//! with no tag stay (they are the owner's). The same folder chosen again: its frames renamed in place.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::names::{frame_name, free};
use crate::resources::{Files, INDEX, PICTURES, README, TAGS, load, pictures_in, tags_of, write_array};
use crate::{Msg, Sent};

/// What a move did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    /// The pictures moved (none when the folder is the same).
    pub pictures: usize,
    /// The frames given their short names.
    pub renamed: usize,
    /// The tags joined to the new folder's.
    pub tags: usize,
    /// The pictures not moved: a file of their name is already there.
    pub refused: Vec<String>,
    /// The pictures put in by hand with no tag, left in the old folder.
    pub left: usize,
}

impl Moved {
    /// What it did, said.
    pub fn said(&self, to: &Path, same: bool) -> String {
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let mut out = if same {
            format!("Renamed {} frame{}", self.renamed, s(self.renamed))
        } else {
            format!(
                "Moved {} picture{} and {} tag{} to {}; {} frame{} renamed",
                self.pictures,
                s(self.pictures),
                self.tags,
                s(self.tags),
                to.display(),
                self.renamed,
                s(self.renamed)
            )
        };
        if !self.refused.is_empty() {
            out += &format!(". Not moved, a file of their name is there: {}", self.refused.join(", "));
        }
        if self.left > 0 {
            out += &format!(". {} picture{} put in by hand with no tag left in the old folder", self.left, s(self.left));
        }
        out
    }
}

/// Whether two folders are one (their paths as the disk has them, or written alike).
pub fn same_folder(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => {
            let w = |p: &Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
            w(a) == w(b)
        }
    }
}

/// The name a picture is given where it goes: a frame of a video its short name, in `pictures/`; anything else its own.
fn named(line: &Value, file: &str) -> String {
    match (line["video"].as_str(), line["seconds"].as_f64(), line["frame"].as_u64()) {
        (Some(video), Some(seconds), Some(_)) => format!("{PICTURES}/{}", frame_name(video, line["source"].as_str().unwrap_or(""), seconds, &tags_of(line))),
        _ => file.to_string(),
    }
}

/// A picture moved: renamed on one disk, else copied then taken away.
fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    let copied = std::fs::copy(from, to).map_err(|e| e.to_string())?;
    if std::fs::metadata(from).map(|m| m.len()).ok() != Some(copied) {
        std::fs::remove_file(to).ok();
        return Err("copied only in part".into());
    }
    std::fs::remove_file(from).map_err(|e| e.to_string())
}

/// The resources in `from` moved to `to` (or, the same folder, their frames renamed); what was done. Refused whole if a list there can't be
/// read; else what can't be moved stays, with its line.
pub fn transfer(from: &Files, to: &Path) -> Result<Moved, String> {
    let _one = from.hold()?;
    let same = same_folder(&from.root, to);
    let (tags, index) = load(&from.root).map_err(|e| format!("Not moved: {e}"))?;
    let (mut to_tags, mut to_index) = if same { (Vec::new(), Vec::new()) } else { load(to).map_err(|e| format!("Not moved: in the folder chosen, {e}"))? };
    std::fs::create_dir_all(to).map_err(|e| format!("Not moved: {e}"))?;
    let listed: BTreeSet<String> = index.iter().filter_map(|l| l["file"].as_str().map(String::from)).collect();
    let all = pictures_in(&from.root);
    let mut moved = Moved { left: all.iter().filter(|f| !f.starts_with(&format!("{PICTURES}/")) && !listed.contains(*f)).count(), ..Moved::default() };
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let (mut stays, mut goes) = (Vec::new(), Vec::new());
    for mut line in index {
        let Some(file) = line["file"].as_str().map(String::from).filter(|f| from.root.join(f).is_file()) else {
            stays.push(line);
            continue;
        };
        let name = free(&named(&line, &file), |n| taken.contains(n));
        let there = to.join(&name).exists() && !(same && name == file);
        if there {
            moved.refused.push(file);
            stays.push(line);
            continue;
        }
        if !(same && name == file)
            && let Err(e) = move_file(&from.root.join(&file), &to.join(&name))
        {
            moved.refused.push(format!("{file} ({e})"));
            stays.push(line);
            continue;
        }
        moved.pictures += usize::from(!same);
        moved.renamed += usize::from(name.rsplit('/').next() != file.rsplit('/').next());
        taken.insert(name.clone());
        line["file"] = name.into();
        if same { stays.push(line) } else { goes.push(line) }
    }
    // (The tool's pictures with no line, a frame whose list was lost: moved as they are.)
    for file in all.iter().filter(|f| !same && f.starts_with(&format!("{PICTURES}/")) && !listed.contains(*f)) {
        if to.join(file).exists() || taken.contains(file) || move_file(&from.root.join(file), &to.join(file)).is_err() {
            moved.refused.push(file.clone());
        } else {
            moved.pictures += 1;
        }
    }
    if same {
        write_array(&from.root.join(INDEX), &stays)?;
        return Ok(moved);
    }
    for t in &tags {
        let name = t["tag"].as_str().unwrap_or("");
        if !name.is_empty() && !to_tags.iter().any(|o| o["tag"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name))) {
            to_tags.push(t.clone());
            moved.tags += 1;
        }
    }
    to_index.extend(goes);
    std::fs::write(to.join("README.md"), README).map_err(|e| e.to_string())?;
    write_array(&to.join(TAGS), &to_tags)?;
    write_array(&to.join(INDEX), &to_index)?;
    if stays.is_empty() {
        for f in [TAGS, INDEX, "README.md"] {
            std::fs::remove_file(from.root.join(f)).ok();
        }
        std::fs::remove_dir(from.root.join(PICTURES)).ok();
    } else {
        write_array(&from.root.join(INDEX), &stays)?;
    }
    Ok(moved)
}

/// The resources moved to `to` in a thread; then `Msg::Moved` with what was done, said.
pub fn start(from: Files, to: PathBuf, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let same = same_folder(&from.root, &to);
        let done = transfer(&from, &to).map(|m| m.said(&to, same));
        sent(Msg::Moved(to, done));
    });
}

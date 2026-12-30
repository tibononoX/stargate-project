//! The pictures of what was made (the owner, 2026-12-26: "pictures (when available) would be great", "reuse final test pics IF they exist"): those a session showed the owner,
//! with what it said of them, by its record; those it handed over with a finished piece (`scripts/turn.mjs --picture`). A session clears its own away within hours: each is made
//! small and kept in the overview's own folder as it is seen, the oldest gone once they take too much.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use super::place::Place;
use super::{lines, mark, text, texts, whole, yes};
use crate::clock::stamp;

/// The most pixels one is kept in, across or down; how well, of 100; how much of the disk all of them may take.
const MOST: u32 = 1600;
const WELL: u8 = 82;
pub const ROOM: u64 = 400 << 20;
/// How many of one message are kept.
const EACH: usize = 6;
/// The file of those kept, a line for each message, and the call by which a session shows something.
const KEPT: &str = "kept.jsonl";
pub const SHOWS: &[u8] = b"\"name\":\"SendUserFile\"";

/// Pictures shown together: when, by whom, what was said of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent {
    pub at: i64,
    /// The name of its session's record, or the one the session has in the turns.
    pub who: String,
    pub words: String,
    /// What the note they were handed over with says: it names the commits.
    pub note: String,
    /// Each with its size, pixels, once it is kept.
    pub files: Vec<(PathBuf, [u32; 2])>,
}

fn picture(file: &str) -> bool {
    let low = file.to_lowercase();
    [".png", ".jpg", ".jpeg"].iter().any(|e| low.ends_with(e))
}
/// What a line of a record says was shown: none, if no picture was.
pub fn sent(line: &[u8], who: &str) -> Option<Sent> {
    let v: Value = serde_json::from_slice(line).ok()?;
    if yes(&v, "isSidechain") || text(&v, "type") != "assistant" {
        return None;
    }
    let calls = v.get("message")?.get("content")?.as_array()?;
    let input = calls.iter().find(|c| text(c, "type") == "tool_use" && text(c, "name") == "SendUserFile")?.get("input")?;
    let from = PathBuf::from(text(&v, "cwd"));
    let files: Vec<_> = texts(input, "files").into_iter().filter(|f| picture(f)).map(|f| (from.join(f), [0; 2])).collect();
    (!files.is_empty()).then_some(Sent { at: stamp(&text(&v, "timestamp"))?, who: who.into(), words: text(input, "caption"), note: String::new(), files })
}

/// Its name among those kept, the same each time it is met, in another record too: a conversation copied has its lines again (FNV-1a).
fn name(s: &Sent) -> String {
    let first = s.files.first().map_or(String::new(), |f| f.0.to_string_lossy().into_owned());
    let all = format!("{} {first}", s.at);
    format!("{:016x}", all.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
}
/// Made small, and its size then. None, if it is no picture we can read, or gone.
fn small(from: &Path) -> Option<(Vec<u8>, [u32; 2])> {
    let all = image::ImageReader::open(from).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let all = if all.width().max(all.height()) > MOST { all.resize(MOST, MOST, image::imageops::FilterType::Triangle) } else { all }.to_rgb8();
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, WELL).encode_image(&all).ok()?;
    Some((bytes, [all.width(), all.height()]))
}

fn line(id: &str, s: &Sent) -> Value {
    let files: Vec<Value> = s.files.iter().map(|(f, [w, h])| json!([f.file_name().unwrap_or_default().to_string_lossy(), w, h])).collect();
    json!({ "id": id, "at": s.at, "who": s.who, "words": s.words, "note": s.note, "files": files })
}
fn back(v: &Value, dir: &Path) -> Option<(String, Sent)> {
    let one = |f: &Value| Some((dir.join(Path::new(f.get(0)?.as_str()?).file_name()?), [u32::try_from(f.get(1)?.as_u64()?).ok()?, u32::try_from(f.get(2)?.as_u64()?).ok()?]));
    let files: Vec<_> = v.get("files")?.as_array()?.iter().filter_map(one).collect();
    Some((text(v, "id"), Sent { at: whole(v, "at")?, who: text(v, "who"), words: text(v, "words"), note: text(v, "note"), files }))
}

/// Those kept, the oldest first.
#[derive(Default)]
pub struct Reading {
    known: Vec<(String, Sent)>,
    kept: Arc<Vec<Sent>>,
    /// Its file as it was last read or written.
    was: Option<(i64, u64)>,
}
impl Reading {
    pub fn kept(&self) -> Arc<Vec<Sent>> {
        self.kept.clone()
    }
    /// Takes in what was `shown`, and what was handed over since the last look; where it only looks (a page made into a picture), what is kept alone.
    pub fn read(&mut self, place: &Place, shown: Vec<Sent>, room: u64, takes: bool) {
        let dir = place.told.join("pictures");
        let there = mark(&dir.join(KEPT));
        // (Again where another window wrote it: two are open for a moment as one is renewed.)
        let read = there != self.was;
        if read {
            self.known = lines(&dir.join(KEPT)).iter().filter_map(|v| back(v, &dir)).collect();
            self.was = there;
        }
        let added = takes && self.take(place, &dir, shown);
        if added {
            self.known.sort_by_key(|k| k.1.at);
            self.fit(&dir, room);
        }
        if added || read {
            self.kept = Arc::new(alike(self.known.iter().map(|k| k.1.clone()).collect()));
        }
    }
    /// Those not kept yet made small and kept; whether there was any.
    fn take(&mut self, place: &Place, dir: &Path, shown: Vec<Sent>) -> bool {
        let mut added = false;
        for (mut s, clears) in shown.into_iter().map(|s| (s, Vec::new())).chain(handed(&place.turns.join("pictures"))) {
            let id = name(&s);
            let known = self.known.iter().filter(|k| k.0 == id);
            if !known.clone().any(|k| k.1.who == s.who) {
                let files = known.map(|k| k.1.files.clone()).next().or_else(|| keep(dir, &id, &s.files));
                // (No room on the disk: what was handed over stays where it is, for the next look.)
                let Some(files) = files else { continue };
                if !files.is_empty() {
                    s.files = files;
                    self.known.push((id, s));
                    added = true;
                }
            }
            // (Those copied for it by the script; what a session showed is its own.)
            for f in clears {
                let _ = std::fs::remove_file(f);
            }
        }
        added
    }
    /// The oldest go until the others have room, the last never; then their file is written anew.
    fn fit(&mut self, dir: &Path, room: u64) {
        let (mut all, mut met) = (0, BTreeSet::new());
        let over = self.known.iter().rposition(|(_, s)| {
            all += s.files.iter().filter(|f| met.insert(f.0.clone())).filter_map(|f| std::fs::metadata(&f.0).ok()).map(|m| m.len()).sum::<u64>();
            all > room
        });
        let gone: Vec<_> = self.known.drain(..over.map_or(0, |k| (k + 1).min(self.known.len() - 1))).collect();
        // (Two records may have the same ones.)
        let stay: BTreeSet<&PathBuf> = self.known.iter().flat_map(|k| k.1.files.iter().map(|f| &f.0)).collect();
        for f in gone.iter().flat_map(|k| k.1.files.iter().map(|f| &f.0)).filter(|f| !stay.contains(f)) {
            let _ = std::fs::remove_file(f);
        }
        let page: String = self.known.iter().map(|(id, s)| format!("{}\n", line(id, s))).collect();
        let (new, file) = (dir.join("kept.new"), dir.join(KEPT));
        let _ = std::fs::write(&new, page).and_then(|()| std::fs::rename(&new, &file));
        self.was = mark(&file);
    }
}
/// Each picture by one file, the first that has it: one shown to the owner and handed over is kept twice. Only those as long are read.
fn alike(mut all: Vec<Sent>) -> Vec<Sent> {
    let mut met: BTreeMap<(u64, [u32; 2]), Vec<PathBuf>> = BTreeMap::new();
    for (file, size) in all.iter_mut().flat_map(|s| s.files.iter_mut()) {
        let Ok(there) = std::fs::metadata(&*file) else { continue };
        let of = met.entry((there.len(), *size)).or_default();
        let same = |o: &&PathBuf| *o == &*file || matches!((std::fs::read(o), std::fs::read(&*file)), (Ok(a), Ok(b)) if a == b);
        if let Some(first) = of.iter().find(same).cloned() {
            *file = first;
        } else {
            of.push(file.clone());
        }
    }
    all
}
/// The pictures of one message made small and written, those that can be read; none of them, if one cannot be written.
fn keep(dir: &Path, id: &str, files: &[(PathBuf, [u32; 2])]) -> Option<Vec<(PathBuf, [u32; 2])>> {
    let made: Vec<_> = files.iter().take(EACH).filter_map(|f| small(&f.0)).enumerate().map(|(k, (bytes, size))| (dir.join(format!("{id}-{}.jpg", k + 1)), bytes, size)).collect();
    if !made.is_empty() && std::fs::create_dir_all(dir).and_then(|()| made.iter().try_for_each(|(to, bytes, _)| std::fs::write(to, bytes))).is_err() {
        for (to, ..) in made {
            let _ = std::fs::remove_file(to);
        }
        return None;
    }
    Some(made.into_iter().map(|(to, _, size)| (to, size)).collect())
}
/// What the turns' script was handed: each told in a file of its own beside its pictures, written once they are there. With each, what is cleared away once it is kept.
fn handed(dir: &Path) -> Vec<(Sent, Vec<PathBuf>)> {
    let told = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json"));
    let one = |p: PathBuf| {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
        let files: Vec<PathBuf> = texts(&v, "files").iter().filter_map(|f| Some(dir.join(Path::new(f).file_name()?))).collect();
        let s = Sent { at: whole(&v, "at")?, who: text(&v, "who"), words: text(&v, "words"), note: text(&v, "note"), files: files.iter().map(|f| (f.clone(), [0; 2])).collect() };
        Some((s, files.into_iter().chain([p]).collect()))
    };
    told.filter_map(one).collect()
}

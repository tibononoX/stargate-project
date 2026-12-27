//! The show's resources (the owner, 2026-12-22: "select multiple frames and flag them [...], saving them in a documented
//! "show-resources" folder that you can go through later on for references"; "Let me paste screens manually inside [...] too, so I can
//! organize from external resources too that aren't videos"; "Labels should be more like TAGS, that I can assign a picture or frame
//! selection to, tags can be manually created or created by you for me to research later"; "keep a databse of these on
//! D:/Stargate/ShowRefs", since moved: `HOME`). Outside the repository, which is public: `pictures/` (the frames and pictures the tool
//! keeps), `clips/` (videos the sessions keep there by `scripts/showRef.mjs`: in the index, not shown), `tags.json` (the tags, the
//! owner's and those the sessions ask for), `index.json` (each picture's tags and where it came from), README.md
//! (docs/systems/frame-tiles.md, "The show's resources"). Every read and write in a thread, its answer a message: no frame waits on them.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::names::{frame_name, free, titled};
use crate::outside::pngs as pngs_made;
use crate::probe::{Tools, Video};
use crate::spacing::time_written;
use crate::{Msg, Sent};

/// The owner's database of them, where its drive is (the folder the owner chose in the tool: 2026-12-25).
pub const HOME: &str = r"F:\Stargate\shows-refs";
/// The folder's name, where the owner's drive isn't.
pub const NAME: &str = "show-resources";
/// The tags, a JSON array.
pub const TAGS: &str = "tags.json";
/// The pictures tagged, a JSON array.
pub const INDEX: &str = "index.json";
/// Where the tool keeps its pictures.
pub const PICTURES: &str = "pictures";
/// The files taken for pictures, by their extension.
pub const KINDS: [&str; 8] = ["png", "jpg", "jpeg", "webp", "bmp", "gif", "tif", "tiff"];

/// The folder's own page, written again each time the tool keeps something (so it says what the tool does now).
pub const README: &str = r#"# Show resources

Pictures of Stargate, and of what it is made after, that the owner tagged by subject (the gate, the DHD, the jumper, a set, a planet,
a light), for the sessions to come to work from. Kept with the frame tiles (`rust/frames` in the repository, its page
`rust/docs/systems/frame-tiles.md`).

**Never copy any of it into the repository: it is public.** Look, measure, describe; draw our own.

- `pictures/`: what the frame tiles kept: frames of the show's videos, as PNG at the video's full size as shown, named short with no
  space, `<show>-<episode>_<mm-ss.mmm>_<tags>.png` (`sg1-s01e02_12-34.000_gate-dhd.png`: Stargate SG-1, season 1 episode 2,
  12 min 34 s from its start, kept with the tags Gate and DHD; `sga`, `sgu` the others; a video with no episode in its name by its
  name's first words; the tags as many as fit in 40 letters), each once; pictures pasted from the clipboard
  (`pasted <YYYY-MM-DD hh-mm-ss>.png`, UTC) or picture files copied (their own names). Frames kept before these names were made are
  given them when the folder is chosen again (the same one, or another, where they all move).
- `clips/`: videos the owner sent to work from, kept whole by the sessions (`scripts/showRef.mjs` in the repository, which writes these
  lists as the frame tiles do): in the index, not shown by the tool.
- **Pictures the owner put in by hand**, of anything (other sources than the show's videos): anywhere in this folder, in folders of
  the owner's own. Look at every picture here, not only those of the index. Tagged in the frame tiles' resources, they join the index.
- `tags.json`: the tags, a JSON array: `{"tag": "DHD", "about": "what it is for, or what to look for", "by": "owner" or "claude",
  "day": "YYYY-MM-DD"}`. **A session that needs pictures of something adds a tag here**, `"by": "claude"`, its `about` saying what to
  find (and why): the frame tiles shows it to the owner as asked until a picture has it. Keep the file's JSON whole: if it can't be
  read, the frame tiles writes nothing until it is mended.
- `index.json`: the pictures tagged, a JSON array, oldest first:
  - `file`: the picture, from this folder (`/` between folders);
  - `tags`: its tags, as `tags.json` has them;
  - `note`: what to look at, if one was given;
  - `source`: the video's path on this computer, `clipboard` for a picture pasted, the path of a file copied, `by hand` for one put here;
  - for a frame of a video, `video`: its file name (its episode); `time`: from its start, `mm:ss.mmm`; `seconds`; `frame`: its number
    from 0; `size`: [width, height] in pixels;
  - `day`: when it was kept, `YYYY-MM-DD` (UTC);
  - `by`: which session kept it, if one did.

To go through a subject: the lines of `index.json` whose `tags` hold it, and the pictures put here by hand not yet tagged.
The frame tiles never writes over a picture. This page is written again by it: notes of your own go in `NOTES.md`.
"#;

/// The resources' folder, and the lock its tags and index are changed under, one writer at a time (the tool's threads; the sessions,
/// which write by hand, are read again before each change).
#[derive(Clone, Debug)]
pub struct Files {
    pub root: PathBuf,
    one: Arc<Mutex<()>>,
}

impl Files {
    pub fn new(root: PathBuf) -> Files {
        Files { root, one: Arc::new(Mutex::new(())) }
    }

    pub(crate) fn hold(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.one.lock().map_err(|_| "The files are held".to_string())
    }
}

/// A tag as shown: its name, what it is for, whether a session asked for it, how many pictures have it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub about: String,
    pub asked: bool,
    pub count: usize,
}

/// The frame of a video a picture is: the video's path, its name as shown, the frame's number, its time in seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Of {
    pub source: String,
    pub name: String,
    pub frame: u64,
    pub seconds: f64,
}

/// A picture of the index, as shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub file: String,
    pub tags: Vec<String>,
    pub note: String,
    /// None: of elsewhere (pasted, put in by hand).
    pub of: Option<Of>,
}

/// The tags and the index as read: each tag with its count, each picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub tags: Vec<Tag>,
    pub kept: Vec<Kept>,
}

/// Tags given to pictures, or taken from them, each its own.
pub type Change = Vec<(String, Vec<String>)>;

/// How many of the last sets of tags are told.
pub const SETS: usize = 4;

/// Where they are kept, the tags, those picked to tag with, and what is being typed.
pub struct Shelf {
    pub files: Files,
    pub tags: Vec<Tag>,
    /// The tags picked: given to the frames kept next.
    pub picked: BTreeSet<String>,
    /// What is typed to find a tag, or to add one.
    pub new_tag: String,
    pub about: String,
    pub note: String,
    /// Whether the rarer tags are shown too.
    pub rarer: bool,
    /// The pictures of the index, and where each is in it by its file; those of each video (`key`), by their frames.
    pub kept: Vec<Kept>,
    at: HashMap<String, usize>,
    frames: HashMap<String, BTreeMap<u64, usize>>,
    /// The last sets of tags pictures were given, the newest first.
    pub sets: Vec<Vec<String>>,
    /// Why the tags or the index can't be read (then nothing is written over them).
    pub problem: Option<String>,
    /// Being moved to another folder (`transfer`): nothing tagged meanwhile.
    pub moving: bool,
}

impl Shelf {
    /// The resources in this folder, their tags not read yet (`read`); none (an empty path): not known yet.
    pub fn new(folder: PathBuf) -> Shelf {
        Shelf {
            files: Files::new(folder),
            tags: Vec::new(),
            picked: BTreeSet::new(),
            new_tag: String::new(),
            about: String::new(),
            note: String::new(),
            rarer: false,
            kept: Vec::new(),
            at: HashMap::new(),
            frames: HashMap::new(),
            sets: Vec::new(),
            problem: None,
            moving: false,
        }
    }

    /// Whether its folder is known (it is, once the tool's settings are read).
    pub fn ready(&self) -> bool {
        !self.files.root.as_os_str().is_empty()
    }

    /// The tags and the index as read; the tags picked that are no more, let go.
    pub fn took(&mut self, read: Result<Read, String>) {
        match read {
            Ok(r) => {
                (self.tags, self.problem) = (r.tags, None);
                self.put(r.kept);
            }
            Err(e) => self.problem = Some(e),
        }
        let names: Vec<String> = self.tags.iter().map(|t| t.name.clone()).collect();
        self.picked.retain(|p| names.contains(p));
    }

    /// The pictures of the index, found by their file and by their video's frame from now on; their tags as the list writes them.
    pub fn put(&mut self, mut kept: Vec<Kept>) {
        let names: HashMap<String, &String> = self.tags.iter().map(|t| (t.name.to_ascii_lowercase(), &t.name)).collect();
        for t in kept.iter_mut().flat_map(|k| &mut k.tags) {
            if let Some(n) = names.get(&t.to_ascii_lowercase()) {
                t.clone_from(n);
            }
        }
        self.at = kept.iter().enumerate().map(|(i, k)| (k.file.clone(), i)).collect();
        self.frames.clear();
        for (i, k) in kept.iter().enumerate() {
            if let Some(o) = &k.of {
                self.frames.entry(key(&o.source)).or_default().insert(o.frame, i);
            }
        }
        self.sets.clear();
        for k in kept.iter().rev().filter(|k| !k.tags.is_empty()) {
            let mut set = k.tags.clone();
            set.sort_by_key(|t| t.to_lowercase());
            if !self.sets.contains(&set) {
                self.sets.push(set);
            }
            if self.sets.len() == SETS {
                break;
            }
        }
        self.kept = kept;
    }

    /// A picture of the index, by its file.
    pub fn of(&self, file: &str) -> Option<&Kept> {
        self.at.get(file).and_then(|i| self.kept.get(*i))
    }

    /// The frames of a video kept already, each with its place in `kept`.
    pub fn frames_of(&self, video: &Path) -> Option<&BTreeMap<u64, usize>> {
        self.frames.get(&key(&video.to_string_lossy()))
    }

    pub fn picked(&self) -> Vec<String> {
        self.picked.iter().cloned().collect()
    }

    /// A picture's tags, none if the index hasn't it.
    pub fn tags_of(&self, file: &str) -> &[String] {
        self.of(file).map_or(&[], |k| k.tags.as_slice())
    }
}

/// A video's path as it is looked up: Windows' are the same whatever their letters' case, and their slashes.
pub(crate) fn key(source: &str) -> String {
    source.to_lowercase().replace('\\', "/")
}

/// A picture as the index keeps it.
fn kept_of(p: &Value) -> Option<Kept> {
    let source = p["source"].as_str().unwrap_or("");
    let of = p["frame"].as_u64().map(|frame| Of { source: source.to_string(), name: titled(p["video"].as_str().unwrap_or(""), source), frame, seconds: p["seconds"].as_f64().unwrap_or(0.0) });
    Some(Kept { file: p["file"].as_str()?.to_string(), tags: tags_of(p), note: p["note"].as_str().unwrap_or("").to_string(), of })
}

/// The tags and the index of the resources in `root`, as shown.
pub fn read_shelf(root: &Path) -> Result<Read, String> {
    let (tags, index) = load(root)?;
    Ok(Read { tags: shown(&tags, &index), kept: index.iter().filter_map(kept_of).collect() })
}

/// The tags and the index read again, in a thread; then `Msg::Shelf`.
pub fn read(files: &Files, sent: &Sent) {
    let (root, sent) = (files.root.clone(), sent.clone());
    std::thread::spawn(move || {
        let read = read_shelf(&root);
        sent(Msg::Shelf(root, read));
    });
}

/// The pictures in the resources listed, in a thread; then `Msg::Listed`.
pub fn list(root: PathBuf, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let files = pictures_in(&root);
        sent(Msg::Listed(root, files));
    });
}

/// A tag added by the owner, in a thread: then `Msg::Added` with the name it is kept under (the one already there, in other letters'
/// case), and the tags read again.
pub fn add(files: Files, name: String, about: String, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        sent(Msg::Added(added(&files, &name, &about)));
        let read = read_shelf(&files.root);
        sent(Msg::Shelf(files.root, read));
    });
}

/// A tag written into `tags.json`; its name as kept.
pub fn added(files: &Files, name: &str, about: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type the tag's name".into());
    }
    let _one = files.hold()?;
    let (mut tags, _) = load(&files.root)?;
    let kept = add_tag(&mut tags, name, about, "owner", &today());
    std::fs::create_dir_all(&files.root).map_err(|e| e.to_string())?;
    write_array(&files.root.join(TAGS), &tags)?;
    Ok(kept)
}

/// Where they are kept at first: the folder the owner chose last in the tool ("Or just make it possible to choose the folder
/// manually", `chosen`); else the owner's database (`HOME`) where its drive is; else beside the main checkout of the repository the
/// program was built in (its `.git` a folder, not a worktree's file); else in the user's Documents. Asks the disk: in a thread.
pub fn first_folder(chosen: Option<PathBuf>) -> PathBuf {
    let exe = std::env::current_exe().ok();
    let beside = exe.as_deref().and_then(Path::parent).and_then(|d| beside_checkout(d, |p| p.is_dir()));
    let user = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map_or_else(|| PathBuf::from("."), PathBuf::from);
    first_of(chosen, Path::new(HOME), |d| d.is_dir(), beside, user.join("Documents").join(NAME))
}

/// The folder chosen, else `home` if its drive is there (`there` asked of the drive), else the folder beside the checkout, else
/// `documents`.
pub fn first_of(chosen: Option<PathBuf>, home: &Path, there: impl Fn(&Path) -> bool, beside: Option<PathBuf>, documents: PathBuf) -> PathBuf {
    let drive = home.ancestors().last().unwrap_or(home);
    chosen.unwrap_or_else(|| if there(drive) { home.to_path_buf() } else { beside.unwrap_or(documents) })
}

/// The resources beside the first folder up from `from` whose `.git` is a folder (`is_dir` asked of that `.git`).
pub fn beside_checkout(from: &Path, is_dir: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    from.ancestors().find(|d| is_dir(&d.join(".git"))).and_then(Path::parent).map(|p| p.join(NAME))
}

/// The tags and the index; a file not there is empty, one that can't be read an error (never written over).
pub fn load(root: &Path) -> Result<(Vec<Value>, Vec<Value>), String> {
    Ok((read_array(&root.join(TAGS))?, read_array(&root.join(INDEX))?))
}

fn read_array(path: &Path) -> Result<Vec<Value>, String> {
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    match std::fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(Vec::new()),
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Array(a)) => Ok(a),
            Ok(_) => Err(format!("{name} is not a JSON array")),
            Err(e) => Err(format!("{name} can't be read: {e}")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{name} can't be read: {e}")),
    }
}

/// Written whole, by a file beside it put in its place.
pub(crate) fn write_array(path: &Path, a: &[Value]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(a).map_err(|e| e.to_string())? + "\n";
    let near = path.with_extension("json.new");
    std::fs::write(&near, text).map_err(|e| e.to_string())?;
    std::fs::rename(&near, path).map_err(|e| e.to_string())
}

/// The tags as shown: those of `tags.json` in its order, then those only pictures have, by name; each with its pictures' count.
pub fn shown(tags: &[Value], index: &[Value]) -> Vec<Tag> {
    let mut out: Vec<Tag> = Vec::new();
    for t in tags {
        let Some(name) = t["tag"].as_str().map(str::trim).filter(|n| !n.is_empty()) else { continue };
        if !out.iter().any(|o| o.name.eq_ignore_ascii_case(name)) {
            let asked = t["by"].as_str().is_some_and(|b| b.eq_ignore_ascii_case("claude"));
            out.push(Tag { name: name.to_string(), about: t["about"].as_str().unwrap_or("").to_string(), asked, count: 0 });
        }
    }
    let mut only: Vec<Tag> = Vec::new();
    for name in index.iter().flat_map(tags_of) {
        match out.iter_mut().chain(only.iter_mut()).find(|o| o.name.eq_ignore_ascii_case(&name)) {
            Some(o) => o.count += 1,
            None => only.push(Tag { name, about: String::new(), asked: false, count: 1 }),
        }
    }
    only.sort_by_key(|t| t.name.to_lowercase());
    out.extend(only);
    out
}

/// A picture's tags.
pub fn tags_of(picture: &Value) -> Vec<String> {
    picture["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// A tag added to the list (the one already there in other letters' case, its `about` given if it had none); its name as kept.
pub fn add_tag(tags: &mut Vec<Value>, name: &str, about: &str, by: &str, day: &str) -> String {
    let name = name.trim();
    if let Some(t) = tags.iter_mut().find(|t| t["tag"].as_str().is_some_and(|n| n.trim().eq_ignore_ascii_case(name))) {
        if t["about"].as_str().is_none_or(str::is_empty) && !about.trim().is_empty() {
            t["about"] = about.trim().into();
        }
        return t["tag"].as_str().unwrap_or(name).trim().to_string();
    }
    let mut t = json!({ "tag": name, "by": by, "day": day });
    if !about.trim().is_empty() {
        t["about"] = about.trim().into();
    }
    tags.push(t);
    name.to_string()
}

/// A picture given tags (each added to the list if new) and a note if one is typed: its line made from `picture` if the index has none.
pub fn tag(tags: &mut Vec<Value>, index: &mut Vec<Value>, picture: Value, with: &[String], note: &str, day: &str) {
    let with: Vec<String> = with.iter().map(|w| add_tag(tags, w, "", "owner", day)).collect();
    let file = picture["file"].as_str().unwrap_or("").to_string();
    let at = match index.iter().position(|p| p["file"].as_str() == Some(file.as_str())) {
        Some(i) => i,
        None => {
            index.push(picture);
            index.len() - 1
        }
    };
    let p = &mut index[at];
    let mut has = tags_of(p);
    for w in with {
        if !has.iter().any(|h| h.eq_ignore_ascii_case(&w)) {
            has.push(w);
        }
    }
    p["tags"] = has.into();
    if !note.trim().is_empty() {
        p["note"] = note.trim().into();
    }
}

/// Tags taken from a picture (its line kept, where it came from).
pub fn untag(index: &mut [Value], file: &str, without: &[String]) {
    if let Some(p) = index.iter_mut().find(|p| p["file"].as_str() == Some(file)) {
        let left: Vec<String> = tags_of(p).into_iter().filter(|t| !without.iter().any(|w| w.eq_ignore_ascii_case(t))).collect();
        p["tags"] = left.into();
    }
}

/// A frame of a video, as the index keeps it; `file` from the resources' folder.
pub fn frame_line(file: &str, video: &Video, frame: u64, day: &str) -> Value {
    let t = video.rate.time_of(frame);
    json!({
        "file": file,
        "source": video.path.to_string_lossy(),
        "video": video.name(),
        "time": time_written(t, ':'),
        "seconds": (t * 1000.0).round() / 1000.0,
        "frame": frame,
        "size": video.size,
        "day": day,
    })
}

/// A picture of elsewhere (pasted, a file copied, one put in by hand), as the index keeps it.
pub fn kept_line(file: &str, source: &str, day: &str) -> Value {
    json!({ "file": file, "source": source, "day": day })
}

/// Every picture in the resources, from their folder, `/` between folders, by name; folders whose name starts with a dot left.
pub fn pictures_in(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(f) = folders.pop() {
        let Ok(d) = std::fs::read_dir(&f) else { continue };
        for e in d.flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if !name.starts_with('.') {
                    folders.push(path);
                }
            } else if path.extension().is_some_and(|x| KINDS.iter().any(|k| x.eq_ignore_ascii_case(k)))
                && let Ok(rel) = path.strip_prefix(root)
            {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort_by_key(|p| p.to_lowercase());
    out
}

/// A day since 1970-01-01 as `YYYY-MM-DD` (the proleptic Gregorian calendar, Howard Hinnant's days to civil).
pub fn day_written(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// A time since 1970 as `YYYY-MM-DD hh-mm-ss`, UTC: a picture pasted is named by it.
pub fn moment_written(secs: u64) -> String {
    let s = secs % 86_400;
    format!("{} {:02}-{:02}-{:02}", day_written(i64::try_from(secs / 86_400).unwrap_or(0)), s / 3600, s / 60 % 60, s % 60)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn today() -> String {
    day_written(i64::try_from(now() / 86_400).unwrap_or(0))
}

/// Pictures given tags (and the note): the tags and the index read again, changed, written whole; the folder's page written again.
pub fn tag_all(files: &Files, pictures: Vec<Value>, with: &[String], note: &str) -> Result<(), String> {
    let _one = files.hold()?;
    let root = &files.root;
    let (mut tags, mut index) = load(root)?;
    let day = today();
    for p in pictures {
        tag(&mut tags, &mut index, p, with, note, &day);
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    std::fs::write(root.join("README.md"), README).map_err(|e| e.to_string())?;
    write_array(&root.join(TAGS), &tags)?;
    write_array(&root.join(INDEX), &index)
}

/// Pictures given each its own tags, or rid of them (`take`): the tags and the index read again, changed, written whole.
pub fn change(files: &Files, what: &Change, take: bool) -> Result<(), String> {
    let _one = files.hold()?;
    let root = &files.root;
    let (mut tags, mut index) = load(root)?;
    let day = today();
    for (f, with) in what {
        if take {
            untag(&mut index, f, with);
        } else {
            tag(&mut tags, &mut index, kept_line(f, "by hand", &day), with, "", &day);
        }
    }
    if !take {
        write_array(&root.join(TAGS), &tags)?;
    }
    write_array(&root.join(INDEX), &index)
}

/// What was done, said: `Tagged 3 frames: DHD, night`.
fn said(n: usize, what: &str, with: &[String]) -> String {
    let s = if n == 1 { "" } else { "s" };
    if with.is_empty() { format!("Kept {n} {what}{s}, no tag") } else { format!("Tagged {n} {what}{s}: {}", with.join(", ")) }
}

/// Frames of a video tagged: each made by ffmpeg in `pictures/` unless already there, then given the tags (`with`) and the note; the job
/// `job` told of each (`Msg::Step`). Then `Msg::Kept`.
pub fn tag_frames(tools: &Tools, video: &Video, frames: Vec<u64>, (with, note): (Vec<String>, String), files: Files, job: u32, sent: &Sent) {
    let (tools, video, sent) = (tools.clone(), video.clone(), sent.clone());
    std::thread::spawn(move || {
        let n = frames.len();
        let kept = framed(&tools, &video, &frames, &with, &note, &files, &|i| sent(Msg::Step(job, i, n)));
        sent(Msg::Step(job, n, n));
        if kept.is_ok() {
            sent(Msg::Framed(frames));
        }
        sent(Msg::Kept(kept));
    });
}

/// (Those made by ffmpeg `WORKERS` at once, `outside::pngs`, their names given first: none taken twice.)
fn framed(tools: &Tools, video: &Video, frames: &[u64], with: &[String], note: &str, files: &Files, step: &(dyn Fn(usize) + Sync)) -> Result<String, String> {
    let folder = files.root.join(PICTURES);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Not kept: {e}"))?;
    let (_, index) = load(&files.root)?;
    let source = video.path.to_string_lossy().into_owned();
    let day = today();
    let (mut lines, mut todo, mut taken) = (Vec::new(), Vec::new(), BTreeSet::new());
    for f in frames {
        // (A frame kept before is that picture, whatever it is named: it is given the tags.)
        let kept = index.iter().find(|p| p["source"].as_str() == Some(source.as_str()) && p["frame"].as_u64() == Some(*f)).and_then(|p| p["file"].as_str());
        if let Some(file) = kept.filter(|k| files.root.join(k).is_file()) {
            lines.push(Some(frame_line(file, video, *f, &day)));
            continue;
        }
        let file = free(&frame_name(&video.name(), &source, video.rate.time_of(*f), with), |n| taken.contains(n) || folder.join(n).exists());
        taken.insert(file.clone());
        lines.push(None);
        todo.push((*f, folder.join(&file), lines.len() - 1, frame_line(&format!("{PICTURES}/{file}"), video, *f, &day)));
    }
    let kept_before = lines.len() - todo.len();
    let pngs: Vec<(u64, PathBuf)> = todo.iter().map(|(f, out, ..)| (*f, out.clone())).collect();
    let made_now = pngs_made(tools, video, &pngs, &|i| step(kept_before + i));
    for ((_, _, at, line), ok) in todo.into_iter().zip(made_now) {
        if ok {
            lines[at] = Some(line);
        }
    }
    let made: Vec<Value> = lines.into_iter().flatten().collect();
    let n = made.len();
    tag_all(files, made, with, note)?;
    if n == frames.len() { Ok(said(n, "frame", with)) } else { Err(format!("{} (of {})", said(n, "frame", with), frames.len())) }
}

/// Pictures of the resources given their tags, or rid of them (`take`), in a thread; then `Msg::Kept`.
pub fn retag(what: Change, take: bool, files: Files, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let n = what.len();
        let with: Vec<String> = what.iter().flat_map(|(_, w)| w.iter().cloned()).collect::<BTreeSet<_>>().into_iter().collect();
        let done = change(&files, &what, take);
        sent(Msg::Kept(done.map(|()| if take { format!("Took {} from {n} picture{}", with.join(", "), if n == 1 { "" } else { "s" }) } else { said(n, "picture", &with) })));
    });
}

/// Pictures of the resources given a note, in place of the one they had, in a thread; then `Msg::Kept`.
pub fn noted(pictures: Vec<String>, note: String, files: Files, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let (n, day) = (pictures.len(), today());
        let done = tag_all(&files, pictures.iter().map(|f| kept_line(f, "by hand", &day)).collect(), &[], &note);
        sent(Msg::Kept(done.map(|()| format!("Note given to {n} picture{}", if n == 1 { "" } else { "s" }))));
    });
}

/// The picture on the clipboard (a screen taken), or the picture files copied, kept in `pictures/` under a name not taken and given the
/// tags. Then `Msg::Kept`.
pub fn paste(with: Vec<String>, note: String, files: Files, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || sent(Msg::Kept(pasted(&with, &note, &files))));
}

/// (Windows' clipboard by PowerShell, in a thread of its own as it needs; each picture written, its name and its source on a line, a tab
/// between. No double quote: Windows PowerShell's command line would take it apart.)
const PASTE: &str = "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $to = $env:FRAMES_TO; $at = $env:FRAMES_AT; \
    $i = [Windows.Forms.Clipboard]::GetImage(); \
    if ($i) { $n = 'pasted ' + $at + '.png'; $k = 2; \
      while (Test-Path -LiteralPath (Join-Path $to $n)) { $n = 'pasted ' + $at + ' ' + $k + '.png'; $k++ }; \
      $i.Save((Join-Path $to $n), [Drawing.Imaging.ImageFormat]::Png); $n + [char]9 + 'clipboard' } \
    else { foreach ($f in [Windows.Forms.Clipboard]::GetFileDropList()) { if ($f -match '\\.(png|jpe?g|webp|bmp|gif|tiff?)$') { \
      $n = Split-Path $f -Leaf; $b = [IO.Path]::GetFileNameWithoutExtension($n); $e = [IO.Path]::GetExtension($n); $k = 2; \
      while (Test-Path -LiteralPath (Join-Path $to $n)) { $n = $b + ' ' + $k + $e; $k++ }; \
      Copy-Item -LiteralPath $f -Destination (Join-Path $to $n); $n + [char]9 + $f } } }";

fn pasted(with: &[String], note: &str, files: &Files) -> Result<String, String> {
    let folder = files.root.join(PICTURES);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Not pasted: {e}"))?;
    let at = now();
    let out = crate::outside::powershell()
        .args(["-STA", "-Command", &format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {PASTE}")])
        .env("FRAMES_TO", &folder)
        .env("FRAMES_AT", moment_written(at))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Not pasted: {e}"))?;
    let day = today();
    let kept: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.trim().split_once('\t'))
        .map(|(file, source)| kept_line(&format!("{PICTURES}/{file}"), source, &day))
        .collect();
    if kept.is_empty() {
        return Err("No picture on the clipboard: take a screen (Win+Shift+S) or copy picture files".into());
    }
    let n = kept.len();
    tag_all(files, kept, with, note)?;
    Ok(said(n, "picture", with))
}

/// A folder of the resources shown in Windows' Explorer, made if it isn't there, so pictures can be put in by hand; in a thread, then
/// `Msg::Note` if it can't be.
pub fn show(folder: PathBuf, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let shown = std::fs::create_dir_all(&folder).and_then(|()| std::process::Command::new("explorer").arg(&folder).spawn().map(drop));
        if let Err(e) = shown {
            sent(Msg::Note(format!("Not opened: {e}")));
        }
    });
}

//! What the tool keeps between runs (docs/ascended-editor-plan, part 03 §5, item 9), in `%APPDATA%\Stargate\frame-tiles.json`, out of
//! the repository: where ffmpeg is, the folder frames are saved in, the resources' folder chosen, the spacing, the tiles' size, the last
//! video and its frame. Shared by its runner and the editor, which keeps nothing of it. Read as the tool opens, in a thread with its
//! resources' tags (`start`); each change written by a thread of its own, the keys changed only, the others' kept (`writer`). A file that
//! can't be read is never written over.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};

use serde_json::{Map, Value, json};

use crate::app::{Choice, TILE};
use crate::resources::{self, Read};
use crate::spacing::THRESHOLD;
use crate::{Msg, Sent};

/// The settings, each none where the file hasn't it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// The folder of ffmpeg.exe and ffprobe.exe.
    pub ffmpeg: Option<PathBuf>,
    /// The folder frames are saved in; none: beside each video.
    pub frames: Option<PathBuf>,
    /// The show's resources' folder chosen ("Choose the folder"; never `--resources`, which is for one run).
    pub resources: Option<PathBuf>,
    pub spacing: Option<Choice>,
    pub every_frames: Option<u64>,
    pub every_seconds: Option<f64>,
    pub threshold: Option<f32>,
    pub tile: Option<f32>,
    pub video: Option<PathBuf>,
    /// The frame last seen of that video.
    pub frame: Option<u64>,
}

/// The spacings as the file writes them.
const SPACINGS: [(Choice, &str); 4] =
    [(Choice::EveryFrame, "every frame"), (Choice::EveryFrames, "every N frames"), (Choice::EverySeconds, "every N seconds"), (Choice::Shots, "each shot")];

/// Where they are kept: the user's own settings of Windows.
pub fn file() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Stargate").join("frame-tiles.json"))
}

impl Settings {
    /// As a JSON object, every key there (null where none).
    pub fn json(&self) -> Map<String, Value> {
        let path = |p: &Option<PathBuf>| p.as_ref().map_or(Value::Null, |p| p.to_string_lossy().into());
        let spacing = self.spacing.and_then(|c| SPACINGS.iter().find(|(s, _)| *s == c)).map_or(Value::Null, |(_, w)| (*w).into());
        let v = json!({
            "ffmpeg": path(&self.ffmpeg),
            "frames": path(&self.frames),
            "resources": path(&self.resources),
            "spacing": spacing,
            "every_frames": self.every_frames,
            "every_seconds": self.every_seconds,
            // (As shown: a 32-bit number written as 64 bits would say 0.30000001192092896.)
            "threshold": self.threshold.map(|t| (f64::from(t) * 1000.0).round() / 1000.0),
            "tile": self.tile.map(|t| f64::from(t).round()),
            "video": path(&self.video),
            "frame": self.frame,
        });
        if let Value::Object(m) = v { m } else { Map::new() }
    }

    /// Read from a JSON object: what isn't there, or is out of its range, none.
    pub fn of(v: &Value) -> Settings {
        let path = |k: &str| v[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from);
        let number = |k: &str, from: f64, to: f64| v[k].as_f64().filter(|n| (from..=to).contains(n));
        Settings {
            ffmpeg: path("ffmpeg"),
            frames: path("frames"),
            resources: path("resources"),
            spacing: v["spacing"].as_str().and_then(|w| SPACINGS.iter().find(|(_, s)| s.eq_ignore_ascii_case(w.trim()))).map(|(c, _)| *c),
            every_frames: v["every_frames"].as_u64().filter(|n| (2..=10_000).contains(n)),
            every_seconds: number("every_seconds", 0.1, 600.0),
            threshold: number("threshold", f64::from(THRESHOLD.0), f64::from(THRESHOLD.1)).map(|n| n as f32),
            tile: number("tile", f64::from(TILE.0), f64::from(TILE.1)).map(|n| n as f32),
            video: path("video"),
            frame: v["frame"].as_u64(),
        }
    }
}

/// The settings in a file; none if it isn't there or can't be read.
pub fn read(file: &Path) -> Settings {
    std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map_or_else(Settings::default, |v| Settings::of(&v))
}

/// The keys that changed from `was` to `now` (the resources' folder left: it is written alone, when chosen).
pub fn changes(was: &Settings, now: &Settings) -> Map<String, Value> {
    let (was, now) = (was.json(), now.json());
    now.into_iter().filter(|(k, v)| k != "resources" && was.get(k) != Some(v)).collect()
}

/// Keys written into the file, the others kept; a key null taken out. A file there that isn't a JSON object is left as it is.
pub fn write(file: &Path, keys: &Map<String, Value>) -> Result<(), String> {
    let name = "frame-tiles.json";
    let mut all = match std::fs::read_to_string(file) {
        Ok(t) if t.trim().is_empty() => Map::new(),
        Ok(t) => match serde_json::from_str::<Value>(&t) {
            Ok(Value::Object(m)) => m,
            _ => return Err(format!("{name} can't be read: the settings aren't kept")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Map::new(),
        Err(e) => return Err(format!("{name} can't be read: {e}")),
    };
    for (k, v) in keys {
        if v.is_null() {
            all.remove(k);
        } else {
            all.insert(k.clone(), v.clone());
        }
    }
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let near = file.with_extension("json.new");
    std::fs::write(&near, serde_json::to_string_pretty(&Value::Object(all)).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&near, file).map_err(|e| e.to_string())
}

/// The thread that writes the settings: the keys sent to it, those sent together written at once. None kept (no file): nothing written.
/// It ends as the tool is dropped (its sender with it).
pub fn writer(file: Option<PathBuf>, sent: &Sent) -> Sender<Map<String, Value>> {
    let (to, from) = mpsc::channel::<Map<String, Value>>();
    if let Some(file) = file {
        let sent = sent.clone();
        std::thread::spawn(move || {
            while let Ok(mut keys) = from.recv() {
                while let Ok(more) = from.try_recv() {
                    keys.extend(more);
                }
                if let Err(e) = write(&file, &keys) {
                    sent(Msg::Note(e));
                }
            }
        });
    }
    to
}

/// What the tool opens with: its settings, its resources' folder and their tags.
pub struct Started {
    pub settings: Settings,
    pub resources: PathBuf,
    pub shelf: Result<Read, String>,
}

/// The settings read, the resources' folder found and their tags read, in a thread; then `Msg::Started`. The last video left out if it is
/// no longer there.
pub fn start(file: Option<PathBuf>, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let mut settings = file.as_deref().map(read).unwrap_or_default();
        if settings.video.as_ref().is_some_and(|v| !v.is_file()) {
            (settings.video, settings.frame) = (None, None);
        }
        let resources = resources::first_folder(settings.resources.clone());
        let shelf = resources::read_shelf(&resources);
        sent(Msg::Started(Box::new(Started { settings, resources, shelf })));
    });
}

/// Keeps what the tool wrote last, and what waits for the settings to be read.
pub(crate) struct Keeping {
    /// The settings as read or written last; none until read (nothing written before).
    pub written: Option<Settings>,
    pub writer: Sender<Map<String, Value>>,
    /// The video given to open, once the settings say where ffmpeg is.
    pub first: Option<PathBuf>,
    /// A resources' folder given for this run (`set_resources`): the one remembered is left.
    pub given: bool,
    /// The frame to go back to once the video is read.
    pub resume: Option<u64>,
    /// Whether that frame is then seen large.
    pub large: bool,
}

impl Keeping {
    /// The keys changed since last written, sent to be written.
    pub fn keep(&mut self, now: Settings) {
        let Some(was) = &self.written else { return };
        let keys = changes(was, &now);
        if !keys.is_empty() {
            let resources = was.resources.clone();
            self.writer.send(keys).ok();
            self.written = Some(Settings { resources, ..now });
        }
    }

    /// The resources' folder chosen, remembered.
    pub fn chose(&mut self, folder: &Path) {
        let mut keys = Map::new();
        keys.insert("resources".into(), folder.to_string_lossy().into());
        self.writer.send(keys).ok();
        if let Some(w) = &mut self.written {
            w.resources = Some(folder.to_path_buf());
        }
    }
}

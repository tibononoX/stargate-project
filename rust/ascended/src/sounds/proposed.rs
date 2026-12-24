//! Propositions (docs/ascended-editor-plan/10-the-audio-tuner.md; rust/docs/recipes/a-sound-proposed.md): a layer's sounds by other numbers than the game's, or by
//! a recording in the place of a wide sound, or as it was before a family's voices; what hides a sound; the night's callers: from a file of the editor's own, `ascended/sounds/<layer>/<letter>.json`
//! (`hides` and `night` beside the layers). Heard again as it is saved; nothing of it
//! is in the game nor in a player's build.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use base::jobs::{Asked, Need, Pool, State};
use desk::saved::numbers_in;
use serde_json::Value;
use sound::clips::{Clips, decode};
use sound::own::{FAMILIES, HIDES, Own, SOUNDS, WIDE};

use super::look::Whose;

type Numbers = Vec<(String, Vec<f64>)>;
/// What a file proposes.
#[derive(Clone, Debug, Default)]
pub struct Read {
    /// What it is after, in a line.
    pub about: String,
    /// The families whose voices are left out: heard as before they had any.
    pub without: Vec<&'static str>,
    /// Each thing's numbers: its family, its name, they.
    pub laid: Vec<(&'static str, String, Numbers)>,
    /// A recording in the place of a wide sound (of `WIDE`), its one channel and its rate.
    pub recorded: Vec<(usize, Arc<(Vec<f32>, f32)>)>,
}
impl Read {
    /// Whether it says what hides a sound.
    pub fn hides(&self) -> bool {
        self.without.contains(&HIDES) || self.laid.iter().any(|l| l.0 == HIDES)
    }
    /// Whether all of it can be written for the game to be built with: numbers alone can.
    pub fn for_the_game(&self) -> bool {
        self.recorded.is_empty() && self.without.is_empty() && !self.laid.is_empty()
    }
    /// Laid over what a hearing is heard by; `clips`: the hearing's, its own recordings among them (`with`).
    pub fn over(&self, own: &mut Own, clips: &Clips, name: &str) {
        *own = self.without.iter().fold(*own, |o, family| o.without(family));
        for (family, thing, numbers) in &self.laid {
            let _ = own.lay(family, thing, numbers);
        }
        for (k, _) in &self.recorded {
            own.recorded[*k] = clips.find(&named(name, *k));
        }
    }
    /// The game's recordings and this one's own.
    pub fn with(&self, clips: &Clips, name: &str) -> Clips {
        let mut all = clips.clone();
        for (k, r) in &self.recorded {
            all.add(named(name, *k), r.0.clone(), r.1);
        }
        all
    }
}
/// Its recording among a hearing's clips.
fn named(name: &str, k: usize) -> String {
    format!("proposed {name}/{}", WIDE[k])
}

pub struct Proposed {
    /// `A`, as its file is named.
    pub letter: char,
    file: PathBuf,
    seen: Option<SystemTime>,
    reading: Option<Asked<Result<Read, String>>>,
    pub read: Option<Read>,
    /// What is wrong with its file as it was last saved: it is heard as it last was.
    pub wrong: Option<String>,
    /// How often it was read: what plays it takes it again.
    pub times: u32,
}

/// The propositions there are, by their files' letters.
pub fn of(root: &Path, whose: Whose) -> Vec<PathBuf> {
    let there = std::fs::read_dir(root.join("ascended/sounds").join(whose.folder())).into_iter().flatten().flatten().map(|e| e.path());
    let mut files: Vec<PathBuf> = there.filter(|p| p.extension().is_some_and(|x| x == "json") && letter(p).is_some()).collect();
    files.sort();
    files
}
pub fn letter(file: &Path) -> Option<char> {
    let mut all = file.file_stem()?.to_str()?.chars();
    all.next().filter(|c| c.is_ascii_alphabetic() && all.next().is_none()).map(|c| c.to_ascii_uppercase())
}

/// A file read: every number checked to be one the sound has.
pub fn read(file: &Path) -> Result<Read, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut out = Read::default();
    let mut tried = Own::default();
    for (key, v) in v.as_object().ok_or("not an object: \"about\", \"recorded\", a family's name (\"sounds\", \"wind-voices\")")? {
        if key == "about" {
            out.about = v.as_str().ok_or("about: not a text")?.into();
            continue;
        }
        if key == "without" {
            let voiced = || FAMILIES.into_iter().filter(|f| *f != SOUNDS);
            for v in v.as_array().ok_or("without: not a list of families")? {
                let family = voiced().find(|f| v == f).ok_or(format!("without: {v} is none of {}", voiced().collect::<Vec<_>>().join(", ")))?;
                out.without.push(family);
            }
            continue;
        }
        let things = v.as_object().ok_or(format!("{key}: not an object, a thing's name to what it is given"))?;
        if key == "recorded" {
            for (row, name) in things {
                let k = WIDE.iter().position(|w| w == row).ok_or(format!("recorded: {row} is none of {}", WIDE.join(", ")))?;
                let beside = file.with_file_name(name.as_str().ok_or(format!("recorded, {row}: not a file's name"))?);
                let sound = std::fs::read(&beside).map_err(|e| e.to_string()).and_then(|b| decode(&b));
                out.recorded.push((k, Arc::new(sound.map_err(|e| format!("{}: {e}", beside.display()))?)));
            }
            continue;
        }
        let family = FAMILIES.into_iter().find(|f| f == key).ok_or(format!("{key}: none of about, without, {}, recorded", FAMILIES.join(", ")))?;
        for (thing, v) in things {
            let numbers = numbers_in(v).map_err(|e| format!("{family}, {thing}: {e}"))?;
            if let Some(refused) = tried.lay(family, thing, &numbers).into_iter().next() {
                return Err(format!("{family}, {refused}"));
            }
            out.laid.push((family, thing.clone(), numbers));
        }
    }
    Ok(out)
}

impl Proposed {
    pub fn at(file: PathBuf) -> Option<Proposed> {
        Some(Proposed { letter: letter(&file)?, file, seen: None, reading: None, read: None, wrong: None, times: 0 })
    }
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn waits(&self) -> bool {
        self.reading.is_some() || (self.read.is_none() && self.wrong.is_none())
    }
    /// Its file looked at, read again if it was saved.
    pub fn beat(&mut self, pool: &Pool) {
        let saved = std::fs::metadata(&self.file).and_then(|m| m.modified()).ok();
        if saved != self.seen {
            self.seen = saved;
            let file = self.file.clone();
            self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| read(&file)));
        }
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => return,
            Some(State::Failed) => self.wrong = Some("it could not be read".into()),
            Some(State::Done(Err(e))) => self.wrong = Some(e),
            Some(State::Done(Ok(r))) => (self.read, self.wrong, self.times) = (Some(r), None, self.times + 1),
        }
        self.reading = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sound::blown::Through;
    use sound::layers::Layer;
    use sound::own::{NIGHT, VOICED, WATER};

    fn file(name: &str, text: &str) -> PathBuf {
        let to = std::env::temp_dir().join(format!("ascended sounds {} {name}.json", std::process::id()));
        std::fs::write(&to, text).unwrap_or_else(|e| panic!("{e}"));
        to
    }
    fn of_text(name: &str, text: &str) -> Result<Read, String> {
        let f = file(name, text);
        let r = read(&f);
        std::fs::remove_file(f).ok();
        r
    }

    #[test]
    fn a_file_is_laid_over_the_games_numbers_and_what_is_wrong_is_said() {
        let r = of_text("right", r#"{"about": "Lower", "wind-voices": {"needles": {"whirls": 5}}, "sounds": {"wind": {"level": -3}}}"#).unwrap_or_else(|e| panic!("{e}"));
        let mut own = Own::default();
        r.over(&mut own, &Clips::default(), "A");
        assert_eq!((r.about.as_str(), own.named("wind").spl), ("Lower", -3.0));
        assert_eq!(own.voice(Through::Needles).and_then(|n| n.sough).map(|s| s.share), Some(5.0));
        for (wrong, says) in [
            ("[]", "not an object"),
            ("{\n \"about\": \"a\"\n \"sounds\": {}}", "line 3"),
            (r#"{"sound": {}}"#, "none of about"),
            (r#"{"sounds": {"wind": {"loud": 3}}}"#, "loud"),
            (r#"{"wind-voices": {"bamboo": {}}}"#, "bamboo"),
            (r#"{"without": "wind-voices"}"#, "not a list"),
            (r#"{"without": ["sounds"]}"#, "none of wind-voices"),
            (r#"{"recorded": {"step": "a.mp3"}}"#, "none of wind"),
            (r#"{"recorded": {"river": "none.mp3"}}"#, "none.mp3"),
        ] {
            assert!(of_text("wrong", wrong).is_err_and(|e| e.contains(says)), "{wrong}");
        }
    }

    /// One that leaves a family out may still name a voice of it: that one alone is heard. It is not to be written for the game.
    #[test]
    fn a_family_left_out_is_heard_as_before_it_was_there() {
        let r = of_text("without", r#"{"about": "Needles alone", "wind-voices": {"needles": {}}, "without": ["wind-voices"]}"#).unwrap_or_else(|e| panic!("{e}"));
        let mut own = Own::game();
        r.over(&mut own, &Clips::default(), "A");
        assert_eq!((own.voices.iter().flatten().count(), own.voice(Through::Needles)), (1, Own::game().voice(Through::Needles)));
        assert_eq!(own.without(VOICED), Own::game().without(VOICED), "all else is the game's");
        assert!(!r.for_the_game() && !Read::default().for_the_game());
        assert!(of_text("numbers", r#"{"about": "Louder", "wind-voices": {"needles": {"level": 2}}}"#).is_ok_and(|r| r.for_the_game()));
    }

    /// The propositions there are in the repository are read whole; the first of each family is the game as it was before that family's voices.
    #[test]
    fn the_propositions_there_are_can_be_heard() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for whose in Whose::all() {
            for f in of(&root, whose) {
                let r = read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
                assert!(!r.about.is_empty(), "{}: what it is after is not said", f.display());
            }
        }
        for (whose, family) in [(Whose::Of(Layer::Leaves), VOICED), (Whose::Of(Layer::Water), WATER), (Whose::Hides, HIDES), (Whose::Night, NIGHT)] {
            let a = of(&root, whose).into_iter().find(|f| letter(f) == Some('A')).unwrap_or_else(|| panic!("{family} is there"));
            let r = read(&a).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(r.hides(), family == HIDES);
            let mut own = Own::game();
            r.over(&mut own, &Clips::default(), "A");
            assert!(own == Own::game().without(family) && own != Own::game(), "{family}");
        }
    }
}

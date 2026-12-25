//! What is heard written to files, by an order of an open copy or with no window at all: its sound, its picture (`pictured`), its figures in words. How a
//! session checks a sound it cannot hear, and how the owner is sent one.
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base::jobs::{Asked as Job, Pool, State};
use desk::aloud::recordings;
use desk::driven::written;
use sound::RATE;
use sound::clips::Clips;
use sound::meter::Meter;
use sound::own::Own;
use sound::render::write_wav;
use sound::spectrum::{columns, held};

use super::Sounds;
use super::asked::phrase;
use super::measured::{Checks, octaves_said, said};
use super::pictured::picture;
use super::there::{By, Kept};

/// How long it is when it is not said, s; the most.
pub const LONG: f32 = 60.0;
pub const MOST: f32 = 600.0;

/// A place kept, and what it is heard by.
pub struct Asked {
    pub kept: Kept,
    pub by: By,
    pub own: Own,
    pub clips: Arc<Clips>,
}
impl Asked {
    /// So many seconds of it heard and written: `woods.png`, `woods.wav` and `woods.txt`. What it says of it.
    pub fn write(self, to: &Path, seconds: f32) -> Result<String, String> {
        if let Some(folder) = to.parent() {
            std::fs::create_dir_all(folder).map_err(|e| failed(folder, &e))?;
        }
        let (ch, asked) = (self.by.ears.channels(), phrase(self.kept.look()));
        let pcm = self.kept.heard(&self.own, self.clips, self.by, seconds);
        let file = to.with_extension("wav");
        write_wav(&file, &pcm, ch, RATE).map_err(|e| failed(&file, &e))?;
        let mut m = Meter::new(self.by.ears, RATE);
        m.hear(&pcm);
        let c = columns(&pcm, ch, RATE, (seconds * 20.0) as usize);
        let mut told = format!("{asked}, {seconds:.0} s\n");
        let _ = writeln!(told, "{}\n  by octave, dBFS: {}\n  {}\n  {}", said(m.all()), octaves_said(&held(&c)), Checks::of(&pcm, ch, RATE).said(), file.display());
        told += &written(&picture(&asked, &pcm, ch, RATE), &to.with_extension("png"))?;
        std::fs::write(to.with_extension("txt"), &told).map_err(|e| failed(to, &e))?;
        Ok(told)
    }
}
fn failed(p: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", p.display())
}
/// The words of an order that are about the file: `30 s`, how long; the others are what is heard.
pub fn long(words: &[String]) -> Result<(f32, Vec<String>), String> {
    let (mut seconds, mut rest) = (LONG, Vec::new());
    for w in words {
        match w.trim().strip_suffix(" s").and_then(|n| n.trim().parse::<f32>().ok()) {
            Some(s) if (1.0..=MOST).contains(&s) => seconds = s,
            Some(s) => return Err(format!("{s} s: from 1 to {MOST:.0}")),
            None => rest.push(w.clone()),
        }
    }
    Ok((seconds, rest))
}

/// Written with no window and no world: one of the covers' own places, as an order's words say it (`--hear=<file> "Woods" Dawn "30 s"`).
pub fn alone(root: &Path, to: &Path, words: &[String]) -> Result<String, String> {
    let (seconds, words) = long(words)?;
    let mut s = Sounds::unplayed(recordings(root));
    s.ask(&words)?;
    if s.look.cover.is_none() {
        return Err("the world opened is heard in an open copy: name one of the covers".into());
    }
    s.tried.begins(root);
    s.kept(None)?.write(to, seconds)
}

/// Being written beside the window; what it said.
pub struct Writing(Job<Result<String, String>>);
impl Writing {
    pub fn of(asked: Asked, to: PathBuf, seconds: f32, pool: &Pool) -> Writing {
        Writing(pool.ask(base::jobs::Need::Ahead, move |_| asked.write(&to, seconds)))
    }
    pub fn done(&mut self) -> Option<Result<String, String>> {
        match self.0.take() {
            State::Waiting => None,
            State::Done(r) => Some(r),
            State::Failed => Some(Err("it could not be written".into())),
        }
    }
}

//! What is heard written to files, by an order of an open copy or with no window at all: each way's sound, one picture of them (`pictured`), their figures in
//! words. How a session checks a sound it cannot hear, and how the owner is sent one.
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
use super::ways::Matched;

/// How long it is when it is not said, s; the most.
pub const LONG: f32 = 60.0;
pub const MOST: f32 = 600.0;

/// A place kept, to be heard by these ways, each by its name.
pub struct Asked {
    pub kept: Kept,
    pub by: By,
    pub ways: Vec<(String, (Own, Arc<Clips>))>,
    pub matched: Option<Matched>,
}
impl Asked {
    /// So many seconds of it heard and written: `woods.png` and `woods.txt`, and each way's sound beside, `woods, A.wav`. What it says of it.
    pub fn write(self, to: &Path, seconds: f32) -> Result<String, String> {
        if let Some(folder) = to.parent() {
            std::fs::create_dir_all(folder).map_err(|e| failed(folder, &e))?;
        }
        let (names, ways): (Vec<String>, Vec<_>) = self.ways.into_iter().unzip();
        let all = self.kept.heard(&ways, self.by, seconds);
        let (ch, stem) = (self.by.ears.channels(), to.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
        let mut told = format!("{}, {seconds:.0} s\n", phrase(self.kept.look()));
        if let Some(m) = self.matched {
            told += &brought(&names[1], m);
            told.push('\n');
        }
        for (name, pcm) in names.iter().zip(&all) {
            let file = to.with_file_name(if names.len() == 1 { format!("{stem}.wav") } else { format!("{stem}, {name}.wav") });
            write_wav(&file, pcm, ch, RATE).map_err(|e| failed(&file, &e))?;
            let mut m = Meter::new(self.by.ears, RATE);
            m.hear(pcm);
            let c = columns(pcm, ch, RATE, (seconds * 20.0) as usize);
            let _ = writeln!(told, "{name}: {}\n  by octave, dBFS: {}\n  {}\n  {}", said(m.all()), octaves_said(&held(&c)), Checks::of(pcm, ch, RATE).said(), file.display());
        }
        let shown: Vec<(String, Vec<f32>)> = names.iter().map(|n| format!("{}: {n}", phrase(self.kept.look()))).zip(all).collect();
        told += &written(&picture(&shown, ch, RATE), &to.with_extension("png"))?;
        std::fs::write(to.with_extension("txt"), &told).map_err(|e| failed(to, &e))?;
        Ok(told)
    }
}
fn failed(p: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", p.display())
}
/// How the two were brought to one loudness, in words.
pub fn brought(name: &str, m: Matched) -> String {
    let [a, b] = m.lufs;
    match m.by() {
        Some(_) if (a - b).abs() < 0.05 => format!("{name} is as loud as today's by itself, {a:.1} LUFS"),
        Some(_) => format!("{name} is {:.1} dB {} than today's by itself; both brought to {:.1} LUFS", (b - a).abs(), if b > a { "louder" } else { "softer" }, a.max(b)),
        None => format!("{name} is not brought to today's loudness: {} is not to be heard here", if b > a { "today's" } else { name }),
    }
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

/// Written with no window and no world: one of the covers' own places, as an order's words say it (`--hear=<file> "Woods" Dawn A "30 s"`).
pub fn alone(root: &Path, to: &Path, words: &[String]) -> Result<String, String> {
    let (seconds, words) = long(words)?;
    let mut s = Sounds::unplayed(recordings(root));
    s.ask(&words)?;
    if s.look.cover.is_none() {
        return Err("the world opened is heard in an open copy: name one of the covers".into());
    }
    let pool = Pool::for_this_computer();
    s.ways.files(&s.look, (&pool, root));
    let since = std::time::Instant::now();
    while !s.settled() {
        s.ways.files(&s.look, (&pool, root));
        s.lent(true);
        s.beat(None, 0.05);
        s.matches(None, &pool);
        if since.elapsed().as_secs() > 120 {
            return Err("its two ways were never measured".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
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

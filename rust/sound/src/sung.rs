//! The day's and the night's birds, and a few far beasts, by real notes (docs/systems/real-sounds.md): a singer recorded alone, cut into its notes, put together anew.
//! A species is one singer, its pitch and its pace moved a little for good, and the few tunes its seed makes of that singer's notes; each time it sings one of them,
//! never quite alike. What has a rhythm of its own that all know (a dove's, an owl's) keeps it.
use crate::calls::SongKind;
use crate::clips::Clips;
use crate::life::song;
use crate::songs::Of;
use crate::takes::Cut;

const NOTES: usize = 28;
/// So many sound at once: a pack's, or a note that dies away as the next begins.
const VOICES: usize = 3;

/// How a singer's notes are put together. A take is told by its number in the recording.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Short runs of its notes as they followed one another, from here and there in what it sang: so many runs, so many notes in one, how often a run is said twice.
    Runs { runs: [u32; 2], notes: [u32; 2], twice: f32 },
    /// Parts in their order.
    Parts(&'static [Part]),
    /// One howls, up to so many come in on it, each at a pitch of its own, so long after the last, s.
    Pack(u32, [f32; 2]),
    /// One of its own phrases, as it was sung: takes, each with the silence after it, s; so many times over, so long between.
    Said { phrases: &'static [&'static [(u8, f32)]], times: [u32; 2], between: f32 },
}
/// Which takes, from one to another; how many times one is heard; s from one to the next.
#[derive(Clone, Copy, Debug)]
enum Part {
    /// One of them, always the same in a tune.
    Same([u8; 2], [u32; 2], f32),
    /// Any of them each time.
    Any([u8; 2], [u32; 2], f32),
}
/// One who sang: its recording, how its notes go together, dB that bring it to its kind's level (`tests/sung.rs`).
#[derive(Clone, Copy, Debug)]
struct Singer(&'static str, Way, f32);
const BLACKBIRD: &str = "takes/songs/blackbird";
const THRUSH: &str = "takes/songs/thrush";
const NIGHTINGALE: &str = "takes/songs/nightingale";
const SPARROW: &str = "takes/songs/sparrow";

/// Who sings for a kind; nobody: made by rule (`songs.rs`, `beasts.rs`, `nights.rs`).
fn singers(kind: SongKind) -> &'static [Singer] {
    use Part::*;
    use Way::*;
    match kind {
        SongKind::Whistle => &[
            Singer(BLACKBIRD, Runs { runs: [2, 3], notes: [1, 3], twice: 0.0 }, 12.6),
            // (One long clear note, then its flourish.)
            Singer(THRUSH, Parts(&[Same([0, 0], [1, 1], 0.05), Same([1, 1], [1, 1], 0.0)]), 11.4),
            Singer(THRUSH, Parts(&[Same([2, 2], [1, 1], 0.04), Same([3, 3], [1, 1], 0.05), Same([4, 4], [0, 1], 0.0)]), 11.4),
            // (Two thin whistles, then buzzes, then a run of short ones.)
            Singer(SPARROW, Parts(&[Any([1, 2], [1, 2], 0.08), Same([3, 6], [2, 4], 0.07), Same([7, 9], [1, 3], 0.05), Same([10, 13], [0, 5], 0.05)]), 12.1),
            Singer(NIGHTINGALE, Runs { runs: [2, 3], notes: [1, 2], twice: 0.6 }, 13.1),
        ],
        SongKind::Trill => &[
            Singer(SPARROW, Parts(&[Any([1, 2], [0, 1], 0.06), Same([3, 6], [7, 13], 0.045)]), 11.2),
            Singer(SPARROW, Parts(&[Same([7, 9], [1, 2], 0.05), Same([10, 13], [8, 14], 0.04)]), 11.2),
            Singer("takes/songs/warbler", Parts(&[Same([0, 1], [1, 2], 0.04), Same([2, 4], [4, 7], 0.045), Same([5, 6], [1, 3], 0.05)]), 10.5),
            Singer(NIGHTINGALE, Parts(&[Same([11, 11], [0, 1], 0.08), Same([40, 43], [5, 9], 0.05)]), 12.7),
        ],
        SongKind::Warble => &[
            Singer("takes/songs/robin", Runs { runs: [3, 5], notes: [2, 4], twice: 0.2 }, 11.4),
            Singer(BLACKBIRD, Runs { runs: [3, 4], notes: [2, 3], twice: 0.0 }, 11.3),
            Singer(NIGHTINGALE, Runs { runs: [3, 5], notes: [1, 3], twice: 0.5 }, 12.0),
        ],
        SongKind::Chirps => &[
            // (Two notes, high and low, again and again.)
            Singer("takes/songs/tit", Runs { runs: [2, 4], notes: [2, 3], twice: 1.0 }, 7.7),
            Singer(SPARROW, Parts(&[Any([7, 9], [2, 5], 0.14)]), 9.9),
            Singer("takes/songs/robin", Parts(&[Any([0, 10], [2, 5], 0.16)]), 11.3),
        ],
        SongKind::Coo => &[Singer(
            "takes/songs/pigeon",
            Said {
                phrases: &[
                    &[(0, 0.14), (1, 0.36), (2, 0.09), (3, 0.24), (4, 0.22)],
                    &[(5, 0.13), (6, 0.42), (7, 0.12), (8, 0.27), (9, 0.17)],
                    &[(10, 0.14), (11, 0.39), (12, 0.1), (13, 0.27), (14, 0.18)],
                    &[(15, 0.15), (16, 0.4), (17, 0.06), (18, 0.3)],
                ],
                times: [1, 3],
                between: 0.05,
            },
            9.3,
        )],
        SongKind::Caw => &[Singer("takes/songs/raven", Parts(&[Any([0, 3], [1, 4], 0.45)]), 8.6), Singer("takes/songs/crow", Parts(&[Any([0, 1], [1, 4], 0.22)]), 7.3)],
        SongKind::Cry => &[
            Singer("takes/songs/gull", Runs { runs: [1, 1], notes: [3, 8], twice: 0.0 }, 13.6),
            Singer("takes/songs/osprey", Runs { runs: [1, 2], notes: [1, 3], twice: 0.0 }, 13.6),
        ],
        SongKind::Pipe => &[
            Singer("takes/songs/killdeer", Parts(&[Any([0, 1], [0, 1], 0.07), Same([2, 6], [2, 5], 0.05), Any([7, 10], [1, 3], 0.4)]), 11.5),
            Singer(
                "takes/songs/flycatcher",
                Said { phrases: &[&[(2, 0.19), (0, 0.12), (1, 0.4)], &[(3, 0.2), (6, 0.13), (7, 0.4)], &[(4, 0.2), (5, 0.4)]], times: [1, 2], between: 0.7 },
                10.7,
            ),
        ],
        SongKind::Hoot => &[
            Singer(
                "takes/songs/tawny owl",
                Said {
                    phrases: &[&[(0, 0.8), (1, 0.95), (2, 0.0)], &[(3, 0.17), (4, 0.11), (5, 0.15), (6, 0.0)], &[(7, 0.2), (8, 0.3), (9, 1.0), (10, 0.0)]],
                    times: [1, 1],
                    between: 0.0,
                },
                15.5,
            ),
            Singer("takes/songs/spotted owl", Said { phrases: &[&[(0, 1.0), (1, 0.9), (2, 0.0)], &[(0, 0.9), (2, 0.0)]], times: [1, 1], between: 0.0 }, 12.7),
        ],
        SongKind::Churr => &[Singer("takes/songs/poorwill", Parts(&[Any([0, 3], [3, 8], 0.95)]), 8.4)],
        SongKind::Howl => &[Singer("takes/songs/wolves", Pack(VOICES as u32, [0.7, 2.4]), 11.3)],
        SongKind::Bugle => &[Singer("takes/songs/elk", Parts(&[Any([0, 2], [1, 1], 0.0)]), 15.1)],
        SongKind::Bellow => &[Singer("takes/songs/bison", Parts(&[Any([0, 2], [1, 3], 0.7)]), 10.8)],
        _ => &[],
    }
}

/// Each recording that sings, the highest of its notes that is asked for. For the tests.
pub fn asked() -> impl Iterator<Item = (&'static str, u8)> {
    use SongKind::*;
    let all = [Whistle, Trill, Warble, Chirps, Coo, Caw, Cry, Pipe, Hoot, Churr, Howl, Bugle, Bellow];
    all.into_iter().flat_map(singers).map(|s| {
        let most = match s.1 {
            Way::Runs { notes, .. } => notes[1] as u8 - 1,
            Way::Pack(..) => 1,
            Way::Parts(parts) => parts.iter().map(|(Part::Same(of, ..) | Part::Any(of, ..))| of[1]).max().unwrap_or(0),
            Way::Said { phrases, .. } => phrases.iter().flat_map(|p| p.iter()).map(|n| n.0).max().unwrap_or(0),
        };
        (s.0, most)
    })
}

/// A note of a song: which take, when, s; how much higher, how loud.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Note {
    pub take: u16,
    pub at: f32,
    pub pitch: f32,
    pub gain: f32,
}
/// A song of real notes, sung once.
#[derive(Clone, Copy, Debug)]
pub struct Sung {
    clip: usize,
    notes: [Note; NOTES],
    n: usize,
    i: usize,
    t: f32,
    long: f32,
    /// Those that sound now.
    on: [Option<Cut>; VOICES],
}
struct Sheet<'a> {
    clips: &'a Clips,
    clip: usize,
    of: Of,
    pace: f32,
    /// This one's pitch against its kind's.
    stray: f32,
    notes: [Note; NOTES],
    n: usize,
    at: f32,
}
impl Sheet<'_> {
    fn many(&self) -> u32 {
        self.clips.takes[self.clip].parts.len() as u32
    }
    /// A take, the silence after it, s.
    fn put(&mut self, take: u32, gain: f32, then: f32) {
        let (n, take) = (self.n as u32, take.min(self.many() - 1));
        if self.n == NOTES {
            return;
        }
        let pitch = self.of.p * self.stray * self.of.now(100 + n, 0.99, 1.01);
        let Some(cut) = Cut::new(self.clips, self.clip, take as usize, pitch) else { return };
        self.notes[self.n] = Note { take: take as u16, at: self.at, pitch, gain: gain * self.of.now(200 + n, 0.8, 1.0) };
        self.n += 1;
        self.at += cut.length() + then * self.pace * self.of.now(300 + n, 0.92, 1.1);
    }
    fn runs(&mut self, tune: u32, (runs, notes, twice): ([u32; 2], [u32; 2], f32)) {
        for j in 0..self.of.some(tune, runs[0], runs[1]) {
            let what = tune + 10 * (j + 1);
            let long = self.of.some(what, notes[0], notes[1]).min(self.many());
            let from = self.of.some(what + 1, 0, self.many() - long);
            let gap = self.of.it(what + 2, 0.02, 0.09);
            let said = if self.of.it(what + 3, 0.0, 1.0) < twice { 2 + u32::from(self.of.now(j, 0.0, 1.0) < 0.4) } else { 1 };
            for _ in 0..said {
                for k in 0..long {
                    self.put(from + k, 1.0, if k + 1 == long { gap } else { 0.004 + 0.3 * gap });
                }
            }
        }
    }
    fn parts(&mut self, tune: u32, parts: &[Part]) {
        for (j, p) in (0u32..).zip(parts) {
            let what = tune + 10 * (j + 1);
            let (([from, to], [few, most], gap), any) = match *p {
                Part::Same(of, many, gap) => ((of.map(u32::from), many, gap), false),
                Part::Any(of, many, gap) => ((of.map(u32::from), many, gap), true),
            };
            // (How often, its species' own, one more this time.)
            let many = self.of.some(what, few, most) + u32::from(self.of.now(j, 0.0, 1.0) < 0.35);
            let mut last = self.of.some(what + 1, from, to);
            for k in 0..many.min(most) {
                if any && to > from {
                    // (Any but the last one.)
                    let on = 1 + (self.of.now(400 + 20 * j + k, 0.0, 0.999) * (to - from) as f32) as u32;
                    last = from + (last - from + on) % (to - from + 1);
                }
                self.put(last, 1.0, gap);
            }
        }
    }
}
impl Sung {
    /// `pitch`, Hz: what its species' seed gave it in its kind's range; `bird`: what it always is; `take`: this song's own. None: nobody was recorded for its kind.
    pub fn new(clips: &Clips, kind: SongKind, pitch: f32, (bird, take): (u32, u32)) -> Option<Sung> {
        let all = singers(kind);
        let who = Of { bird, take, p: 1.0 };
        let its = all.get(who.some(7001, 0, (all.len() as u32).checked_sub(1)?) as usize)?;
        let clip = clips.find(its.0)?;
        if clips.takes.get(clip)?.parts.is_empty() {
            return None;
        }
        // (No further from what it was than a bird of its kind might be.)
        let (lo, hi) = song(kind).0;
        let p = (pitch / (lo * hi).sqrt()).powf(0.5).clamp(0.8, 1.25) * who.now(7002, 0.985, 1.015);
        let mut s = Sheet {
            clips,
            clip,
            pace: who.it(7003, 0.85, 1.25),
            stray: if song(kind).2 { who.now(7007, 0.92, 1.08) } else { 1.0 },
            of: Of { p, ..who },
            notes: [Note::default(); NOTES],
            n: 0,
            at: 0.0,
        };
        // (Which of its few tunes.)
        let tune = 1000 * (1 + (who.now(7004, 0.0, 0.999) * who.some(7005, 3, 5) as f32) as u32);
        match its.1 {
            Way::Runs { runs, notes, twice } => s.runs(tune, (runs, notes, twice)),
            Way::Parts(parts) => s.parts(tune, parts),
            Way::Pack(most, [soon, late]) => {
                for j in 0..1 + (who.now(7008, 0.0, 0.999) * most as f32) as u32 {
                    let from = s.at;
                    s.stray = who.now(7020 + j, 0.86, 1.18);
                    // (The first one longest and loudest: the others come in on it.)
                    s.put(u32::from(j > 0), 1.0 - 0.25 * j as f32, 0.0);
                    s.at = from + who.now(7030 + j, soon, late);
                }
            }
            Way::Said { phrases, times, between } => {
                for j in 0..times[0] + (who.now(7006, 0.0, 0.999) * (times[1] - times[0] + 1) as f32) as u32 {
                    let which = (who.now(7010 + j, 0.0, 0.999) * phrases.len() as f32) as usize;
                    phrases[which].iter().for_each(|(k, then)| s.put(u32::from(*k), 1.0, *then));
                    s.at += between;
                }
            }
        }
        let gain = crate::dsp::gain(its.2);
        s.notes.iter_mut().for_each(|n| n.gain *= gain);
        let mut song = Sung { clip, notes: s.notes, n: s.n, i: 0, t: 0.0, long: 0.0, on: [None; VOICES] };
        song.long = song.notes().iter().filter_map(|n| Some(n.at + Cut::new(clips, clip, usize::from(n.take), n.pitch)?.length())).fold(0.0, f32::max);
        if song.n == 0 {
            return None;
        }
        Some(song)
    }
    pub fn notes(&self) -> &[Note] {
        &self.notes[..self.n]
    }
    /// The recording it is by, among the clips.
    pub fn by(&self) -> usize {
        self.clip
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.long
    }
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        out.fill(0.0);
        let mut part = [0.0; 128];
        for o in out.chunks_mut(128) {
            let ends = self.t + o.len() as f32 / rate;
            while self.i < self.n && self.notes[self.i].at < ends {
                let note = self.notes[self.i];
                let slot = self.on.iter().position(Option::is_none).unwrap_or(self.i % VOICES);
                self.on[slot] = Cut::new(clips, self.clip, usize::from(note.take), note.pitch).map(|c| c.heard(note.gain, 20_000.0, (note.at - self.t).max(0.0)));
                self.i += 1;
            }
            for slot in &mut self.on {
                let Some(cut) = slot.as_mut() else { continue };
                let part = &mut part[..o.len()];
                let live = cut.fill(part, clips, rate);
                o.iter_mut().zip(part).for_each(|(o, x)| *o += *x);
                if !live {
                    *slot = None;
                }
            }
            self.t = ends;
        }
        self.i < self.n || self.on.iter().any(Option::is_some)
    }
}

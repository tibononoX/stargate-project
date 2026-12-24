//! The two ways a place is heard, in step: today's, as the game has it, what was saved laid over the code's; and the other, with a layer's proposition and the
//! figures tried. Which is let out is `Look::other`. Their loudness brought to one first, or the louder would win by being louder: each is heard by itself
//! with no device, that layer alone, and measured in LUFS; the softer is brought up to the louder.
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, Pool, State};
use desk::flown::Flown;
use sound::clips::Clips;
use sound::layers::{Layer, Layers};
use sound::meter::{Meter, SILENT};
use sound::own::{Figures, Own};

use super::look::{Look, Whose};
use super::proposed::{self, Proposed, Read};
use super::there::{By, Kept};

/// s each is heard to be measured: what lasts, and what calls now and then.
const LASTS: f32 = 16.0;
const CALLS: f32 = 60.0;
/// m one goes before it is measured again.
const STEP: f32 = 5.0;
/// How long what is asked has to stay so before it is measured (a bar being dragged); how often its files are listed again.
const RESTS: Duration = Duration::from_millis(300);
const LISTED: Duration = Duration::from_millis(500);

/// How loud each way's layer is by itself, LUFS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matched {
    pub lufs: [f32; 2],
}
impl Matched {
    /// dB each is brought up by; none where one of them has nothing to be heard.
    pub fn by(&self) -> Option<[f32; 2]> {
        let most = self.lufs[0].max(self.lufs[1]);
        self.lufs.iter().all(|l| *l > SILENT).then(|| self.lufs.map(|l| most - l))
    }
}
/// What a measure is of: where, when, which proposition as it was last read, over which of the game's numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Of(Look, u32, char, u32, u32);

#[derive(Default)]
pub struct Ways {
    pub game: Own,
    /// What of the game's was saved could not be laid, in words; how often it was read.
    pub refused: Vec<String>,
    read: u32,
    /// The figures tried, by their rows of the table.
    pub tried: Vec<(usize, Figures)>,
    pub proposed: Vec<Proposed>,
    /// Every family's letters, in the order of `Whose::all`.
    pub letters: Vec<String>,
    listed: Option<(Whose, Instant)>,
    known: Option<(Of, Matched)>,
    asked: Option<(Of, Asked<Matched>)>,
    wanted: Option<(Of, Instant)>,
    now: Option<Of>,
}

/// Each way's layers alone, heard with no device and measured.
pub fn matched(kept: &Kept, layers: Layers, ways: &[(Own, Arc<Clips>); 2], by: By) -> Matched {
    let lasts = [Layer::Wind, Layer::Leaves, Layer::Water].into_iter().any(|l| layers.has(l));
    let all = kept.heard(ways, By { layers, one_ear: true, ..by }, if lasts { LASTS } else { CALLS });
    let loud = |k: usize| {
        let mut m = Meter::new(by.ears, sound::RATE);
        m.hear(&all[k]);
        m.all().whole
    };
    Matched { lufs: [loud(0), loud(1)] }
}

impl Ways {
    /// What the game would be heard by, read from its files.
    pub fn saved(&mut self, root: &Path) {
        (self.game, self.refused) = desk::saved::heard_on_disk(root);
        self.read += 1;
    }
    /// The layer's propositions, listed and read again as they are saved.
    pub fn files(&mut self, l: &Look, (pool, root): (&Pool, &Path)) {
        if self.read == 0 {
            self.saved(root);
        }
        if self.listed.is_none_or(|(of, at)| of != l.family || at.elapsed() > LISTED) {
            let files = proposed::of(root, l.family);
            if self.listed.is_none_or(|(of, _)| of != l.family) {
                self.proposed.clear();
            }
            self.proposed.retain(|p| files.iter().any(|f| f == p.file()));
            for f in files {
                if !self.proposed.iter().any(|p| p.file() == f) {
                    self.proposed.extend(Proposed::at(f));
                }
            }
            self.proposed.sort_by_key(|p| p.letter);
            self.letters = Whose::all().map(|w| proposed::of(root, w).iter().filter_map(|f| proposed::letter(f)).map(String::from).collect::<Vec<_>>().join(", ")).collect();
            self.listed = Some((l.family, Instant::now()));
        }
        self.proposed.iter_mut().for_each(|p| p.beat(pool));
    }
    /// The proposition asked for, once it is read.
    pub fn picked(&self, l: &Look) -> Option<(&Proposed, &Read)> {
        let p = self.proposed.iter().find(|p| Some(p.letter) == l.proposed)?;
        p.read.as_ref().map(|r| (p, r))
    }
    /// The layers of the two that are brought to one loudness; none: it is not asked, or the proposition is of what hides, which matched would undo itself.
    pub fn brings(&self, l: &Look) -> Option<Layers> {
        let (_, r) = self.picked(l).filter(|_| l.matched)?;
        l.family.layers().filter(|_| !r.hides())
    }
    /// What each way is heard by; the figures tried are the other's.
    pub fn owns(&self, l: &Look, clips: &Clips) -> [Own; 2] {
        let [mut a, mut b] = self.plain(l, clips);
        for (k, f) in &self.tried {
            b.rows[*k] = *f;
        }
        if let Some((layers, [up, other])) = self.brings(l).zip(self.matched(l).and_then(|m| m.by())) {
            (a.brought, b.brought) = (Some((layers, up)), Some((layers, other)));
        }
        [a, b]
    }
    fn plain(&self, l: &Look, clips: &Clips) -> [Own; 2] {
        let (a, mut b) = (self.game, self.game);
        if let Some((p, r)) = self.picked(l) {
            r.over(&mut b, clips, &p.letter.to_string());
        }
        [a, b]
    }
    /// How loud the two are, as they were last measured, while a proposition is heard and is to be brought to today's loudness.
    pub fn matched(&self, l: &Look) -> Option<Matched> {
        self.brings(l)?;
        self.known.as_ref().filter(|k| k.0.2 == l.proposed.unwrap_or(' ') && k.0.0.family == l.family).map(|k| k.1)
    }
    /// Whether something is still read or measured of what is asked.
    pub fn waits(&self, l: &Look) -> bool {
        let Some(letter) = l.proposed else { return false };
        let Some(p) = self.proposed.iter().find(|p| p.letter == letter) else { return self.listed.is_none_or(|(of, _)| of != l.family) };
        p.waits() || (self.brings(l).is_some() && self.now != self.known.as_ref().map(|k| k.0))
    }
    /// The other way let out: asked for, there, its loudness known where it is to be matched.
    pub fn other(&self, l: &Look) -> bool {
        l.other && (l.proposed.is_none() || (self.picked(l).is_some() && (self.brings(l).is_none() || self.matched(l).is_some())))
    }
    /// The two measured again once what is asked has been so for a moment; `seed` the world opened's.
    pub fn measures(&mut self, l: &Look, pool: &Pool, (clips, by): (&Arc<Clips>, By), world: Option<(&Flown, bool)>, seed: u32) {
        if let Some((of, asked)) = &mut self.asked {
            match asked.take() {
                State::Waiting => {}
                State::Failed => self.asked = None,
                State::Done(m) => (self.known, self.asked) = (Some((*of, m)), None),
            }
        }
        self.now = self.picked(l).map(|(p, _)| Of(placed(l), seed, p.letter, p.times, self.read));
        let Some((now, layers)) = self.now.zip(self.brings(l)).filter(|_| self.asked.is_none()) else { return };
        if self.known.as_ref().is_some_and(|k| k.0 == now) {
            return;
        }
        if self.wanted.is_none_or(|w| w.0 != now) {
            self.wanted = Some((now, Instant::now()));
        }
        if self.wanted.is_some_and(|w| w.1.elapsed() < RESTS) {
            return;
        }
        let Some(kept) = Kept::of(&now.0, world, seed) else { return };
        let ways = self.plain(l, clips).map(|o| (o, clips.clone()));
        self.asked = Some((now, pool.ask(Need::UnderTheFeet, move |_| matched(&kept, layers, &ways, by))));
    }
}
/// What of it changes how loud a layer is: not how one looks at it, nor which way is let out. Where one stands to some metres (a brook is louder nearer it), but
/// while the ear walks by itself: then its place's middle, once for all of the walk.
fn placed(l: &Look) -> Look {
    let own = Look::default();
    let stands = l.stands.map(|v| if l.walks { 0.0 } else { (v / STEP).round() * STEP });
    Look { alone: None, layers: Layers::ALL, stands, walks: false, turned: 0.0, reach: own.reach, other: false, measured: true, held: own.held, on: true, ..*l }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_softer_is_brought_up_to_the_louder_and_nothing_to_silence() {
        assert_eq!(Matched { lufs: [-50.0, -42.0] }.by(), Some([8.0, 0.0]));
        assert_eq!(Matched { lufs: [-42.0, -50.0] }.by(), Some([0.0, 8.0]));
        assert_eq!(Matched { lufs: [f32::NEG_INFINITY, -42.0] }.by(), None);
        assert_eq!(Matched { lufs: [-42.0, SILENT] }.by(), None);
    }

    /// One's head turned, a bar of the map moved: nothing is measured again; another wind, another hour: it is.
    #[test]
    fn only_what_changes_its_loudness_has_it_measured_again() {
        let l = Look::default();
        assert_eq!(placed(&Look { turned: 90.0, reach: 300.0, other: true, stands: [2.0, 0.0], alone: Some(Layer::Birds), ..l }), placed(&l));
        assert_eq!(placed(&Look { walks: true, stands: [40.0, 0.0], ..l }), placed(&l));
        assert_ne!(placed(&Look { stands: [0.0, 19.0], ..l }), placed(&l), "nearer the brook");
        assert_ne!(placed(&Look { wind: 11.0, ..l }), placed(&l));
        assert_ne!(placed(&Look { whole: 0.3, ..l }), placed(&l));
    }
}

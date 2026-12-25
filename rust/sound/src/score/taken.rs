//! Real sounds dealt out, take by take, none twice running; and whose step is under way: a real one is whole, its heel, its ball and its toes in it.
use super::Hearing;
use crate::boots;
use crate::foley::Ground;
use crate::takes::Cut;
use crate::treads::Act;

/// A step's ball that comes so soon after its heel, s, is in the heel's own recording.
const ROLLS: f64 = 0.45;

#[derive(Clone, Debug, Default)]
pub(super) struct Dealt {
    /// Each recording's last take.
    last: Vec<u16>,
    /// When a walk's heel last came down, by a real step.
    heel: Option<f64>,
}
impl Hearing {
    /// One of a recording's takes, about its pitch; none: there is no such recording.
    pub fn dealt(&mut self, name: &str, pitch: f32, seed: u32) -> Option<Cut> {
        let clip = self.clips.find(name)?;
        let n = self.clips.takes.get(clip)?.parts.len();
        let mut chance = crate::dsp::Noise::new(seed ^ 0x9e37_79b9);
        self.dealt.last.resize(self.clips.names.len().max(self.dealt.last.len()), u16::MAX);
        let last = self.dealt.last[clip];
        // (Any but the last one.)
        let k = if usize::from(last) >= n { (chance.share() * n as f32) as usize } else { (usize::from(last) + 1 + (chance.share() * (n.max(2) - 1) as f32) as usize) % n };
        let k = k.min(n.checked_sub(1)?);
        self.dealt.last[clip] = k as u16;
        Cut::new(&self.clips, clip, k, pitch * (0.955 + 0.09 * chance.share()))
    }
    /// A real boot's act on a ground; none: made. Whole: nothing is left of a step whose heel was heard.
    pub fn trod(&mut self, on: Ground, act: Act, seed: u32) -> Trod {
        let Some((name, pitch)) = boots::recorded(on, act).filter(|(name, _)| self.clips.find(name).is_some()) else { return Trod::Made };
        let rolls = self.dealt.heel.is_some_and(|at| (0.0..ROLLS).contains(&(self.now - at)));
        match act {
            Act::Heel => self.dealt.heel = Some(self.now),
            Act::Ball if rolls => {
                self.dealt.heel = None;
                return Trod::Heard;
            }
            Act::Push => return Trod::Heard,
            _ => {}
        }
        self.dealt(name, pitch, seed).map_or(Trod::Made, Trod::Real)
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Trod {
    /// By rule, no recording of it.
    Made,
    Real(Cut),
    /// Heard already, in a step begun.
    Heard,
}

//! The year of a world's creeping plant (docs/rust-plan/22-how-plants-look/08): green all year where its climber is; where that sheds its leaves, as the
//! host it climbs does, and like the Virginia creeper an ivy turns crimson, a twiner gold. The same on the ground, at the gate and
//! on the trees (draw/shaders/climbers.wgsl `climbYear_`).
use base::stream::Stream;

use super::COLOURS;
use crate::age::look_of;
use crate::climbers::{Climber, Form};
use crate::grow::V3;
use crate::pigment::{Colours, Tones, crept, crept_year};
use crate::species::Whole;
use crate::year::{Habit, LeafYear};

/// Its tones, its young shoots', and its leaves' year.
#[derive(Clone, Debug, PartialEq)]
pub struct Season {
    pub cols: Tones,
    pub shoot: V3,
    colours: Option<Colours>,
    year: LeafYear,
    habit: Habit,
}
impl Season {
    /// A world's: its climber's (`its`), on the host that carries it.
    pub fn of(seed: u32, its: &Climber, host: Option<&Whole>) -> Season {
        let r = &mut Stream::new(seed, COLOURS);
        let (cols, shoot) = crept(its.cols, r);
        match host.filter(|h| its.falls && h.habit != Habit::Keeps) {
            Some(h) => Season { cols, shoot, colours: Some(crept_year(&cols, &h.colours, h.habit, its.form == Form::Ivy)), year: h.year.clone(), habit: h.habit },
            None => Season { cols, shoot, colours: None, year: LeafYear { leaves: Vec::new(), fresh: Vec::new(), turned: Vec::new() }, habit: Habit::Keeps },
        }
    }
    /// Whether its leaves fall.
    pub fn falls(&self) -> bool {
        self.colours.is_some()
    }
    /// At `phase` of its year (0 its spring's equinox): what its two tones are multiplied by, how many of its leaves are on it.
    pub fn at(&self, phase: f64) -> ([V3; 2], f64) {
        self.colours.as_ref().map_or(([[1.0; 3]; 2], 1.0), |c| {
            let l = look_of(c, &self.year, self.habit, phase);
            (l.tone, l.leaves)
        })
    }
}

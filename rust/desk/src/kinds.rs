//! The programs of both sorts of world, with air and without: each kept as it comes, for every scene opened after (`opens.rs`); those of the sort one
//! is not on made while one plays, a few at a time. Till 2026-12-30 the first world without air was flown to before its
//! programs were asked for: they took every thread there was, a minute and more, and its moon's land waited behind them.
use std::sync::{Arc, Mutex, PoisonError};

use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use draw::programs::{Lent, Programs, Trust};
use world::moment::Over;

use crate::card::Card;

/// So many of them made at a time: a quarter of the threads there are, with sixteen.
#[cfg(not(target_arch = "wasm32"))]
const AT_ONCE: usize = 4;
pub(crate) const KINDS: [&str; 2] = ["living", "airless"];
fn at(kind: &str) -> usize {
    usize::from(kind == KINDS[1])
}
/// Which sort of world it is, as the programs are named after it.
pub(crate) fn kind_of(over: &Over) -> &'static str {
    KINDS[usize::from(over.light.sky.airless())]
}

/// The other sort's begun; none in a page, whose browser makes each when a frame asks for it.
#[cfg(not(target_arch = "wasm32"))]
fn begun((card, trust): (&Card, &Trust), (k, screen): (usize, wgpu::TextureFormat), pool: &Pool, lent: &Arc<Mutex<Option<Lent>>>) -> Option<Asked<()>> {
    let (device, trust, lent, hands) = (card.device.clone(), trust.clone(), lent.clone(), pool.asker_for(Need::Idle));
    Some(pool.ask(Need::Idle, move |wanted| Programs::few_by_few((&device, &trust), (KINDS[k], screen), (&hands, AT_ONCE), &lent, || wanted.still())))
}
#[cfg(target_arch = "wasm32")]
fn begun(_: (&Card, &Trust), _: (usize, wgpu::TextureFormat), _: &Pool, _: &Arc<Mutex<Option<Lent>>>) -> Option<Asked<()>> {
    None
}

#[derive(Default)]
pub struct Kinds {
    /// What is made of each sort's; how many a scene last gave; whether that is all of them.
    lent: [Arc<Mutex<Option<Lent>>>; 2],
    given: [usize; 2],
    whole: [bool; 2],
    making: Option<(usize, Instant, Asked<()>)>,
    /// Whether the other sort's are made ahead: only where the game is played, not for a picture nor a test.
    pub(crate) ahead: bool,
}
impl Kinds {
    pub(crate) fn lent(&self, kind: &str) -> Option<Lent> {
        self.lent[at(kind)].lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
    /// A scene of that sort is there, with all it asked for: kept, where it is more than was given.
    pub(crate) fn have(&mut self, kind: &str, programs: &Programs) {
        let (k, [there, of]) = (at(kind), programs.there());
        if self.whole[k] || there <= self.given[k] || programs.waiting() {
            return;
        }
        *self.lent[k].lock().unwrap_or_else(PoisonError::into_inner) = Some(programs.lent());
        // (Those another draws for meanwhile may be left: made here then, after these.)
        (self.given[k], self.whole[k]) = (there, there == of);
        self.making.take_if(|m| m.0 == k);
    }
    /// A frame, the scene drawn all there (`drawn`: its sort, its screen's colours). `waited`: a scene beside waits for its own programs now, all threads on
    /// them; none is made here meanwhile.
    pub(crate) fn beat(&mut self, card: &Card, pool: &Pool, (drawn, screen): (&str, wgpu::TextureFormat), trust: &Trust, waited: bool) {
        let k = 1 - at(drawn);
        if let Some((k, from, made)) = &mut self.making
            && !matches!(made.take(), State::Waiting)
        {
            println!("ahead: the shaders of worlds {} there after {:.1} s", ["with air", "without air"][*k], from.elapsed().as_secs_f64());
            self.whole[*k] = true;
            self.making = None;
        }
        if waited || self.whole[k] || self.making.as_ref().is_some_and(|m| m.0 != k) {
            self.making = None;
        } else if self.ahead && self.making.is_none() {
            self.making = begun((card, trust), (k, screen), pool, &self.lent[k]).map(|made| (k, Instant::now(), made));
        }
    }
    /// The card lost: all of them were on it.
    pub(crate) fn lost(&mut self) {
        *self = Kinds { ahead: self.ahead, ..Kinds::default() };
    }
}

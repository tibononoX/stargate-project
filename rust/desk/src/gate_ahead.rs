//! A world's gate made ahead: worked out and put on the card, with its DHD, on a job's thread. No frame waits for it: 30 ms of the one that went over to
//! that world, through a gate or by ship (2026-12-25).
use std::path::Path;

use base::jobs::{Asked, Need, Pool, State};
use world::other_world::Body;

use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;
use crate::shipped::Shipped;

/// That of a seed's world; `with`: its dialling too, as it is so long ago, in the book of a player who began on that world.
pub(crate) fn made(card: &Card, pool: &Pool, seed: u32, with: Option<(Option<f64>, Option<u32>)>) -> Asked<Option<Gated>> {
    let (device, queue) = (card.device.clone(), card.queue.clone());
    crate::laying::beside(pool, Need::Ahead, move || {
        let mut g = Gated::of_seed(seed)?;
        g.dialled = with.map(|(ago, own)| crate::dialled::Dialled::of(crate::dialling::Dialling::with(seed, own), ago));
        g.kept_on((&device, &queue));
        Some(g)
    })
}

/// What a world being opened has its first frame find made: its gate with its DHD, its near ground's room; its ships' shade, which goes on past it. 0.3 s of that frame, made in it (2026-12-31).
pub(crate) struct Beside(Option<Asked<Option<Gated>>>);
impl Beside {
    /// Asked for while its programs are waited for.
    pub fn begun((card, pool): (&Card, &Pool), flown: &mut Flown, cache: Option<&Path>) -> Beside {
        let which = flown.which();
        let high = flown.high();
        flown.ringed.ahead(card, pool, high);
        if which.body == Body::Gate {
            flown.shipped = sim::craft::ALL.into_iter().map(|craft| Shipped::ahead(craft, pool, cache.map(Path::to_path_buf))).collect();
        }
        Beside((which.body == Body::Gate).then(|| made(card, pool, which.seed, None)))
    }
    /// Given to it once all are there: no frame is drawn before. (One that failed is made as the first frame asks for it.)
    pub fn taken(mut self, flown: &mut Flown) {
        // (A page's are there at once, or made by its first frame: its one thread never waits.)
        while !cfg!(target_arch = "wasm32") && (flown.ringed.waits() || self.0.as_ref().is_some_and(|g| !g.is_there())) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        if let Some(State::Done(made)) = self.0.as_mut().map(Asked::take) {
            flown.gated = made;
        }
    }
}

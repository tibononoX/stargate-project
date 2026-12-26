use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::sky::Sky;
use world::worlds::{Body, Facts, Mapped, Placed, Stand, Which};

/// A world with its gate placed where today's stood, and its sky.
#[allow(dead_code)]
pub fn world(which: Which, pool: &Pool) -> (Placed, Sky) {
    world_at(which, pool, today::gate(which.seed))
}

/// A world with its gate placed where it is said to stand (where today's stood, when the answers are at hand; else as drawn), and its sky.
#[allow(dead_code)]
pub fn world_at(which: Which, pool: &Pool, gate: Option<([f64; 3], f64)>) -> (Placed, Sky) {
    let p = Placed::new(
        Arc::new(Mapped::new(Arc::new(Facts::new(which).unwrap().with_today_s_orbits()), Crew(Some(pool)))),
        if which.body == Body::Gate { Stand::said(gate) } else { Stand::Drawn },
        Crew(Some(pool)),
    );
    let mut sky = Sky::new(&p).unwrap();
    // (Today's look from high up, against which these hold, not the game's own since 2026-12-21.)
    sky.look_from_high(false);
    (p, sky)
}

/// A gate's world's sky as the game has it.
#[allow(dead_code)]
pub fn sky_of(seed: u32) -> Sky {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    Sky::new(&p).unwrap()
}

/// A world of these facts with its gate placed as drawn, and its sky.
#[allow(dead_code)]
pub fn drawn_with(facts: Facts, pool: &Pool) -> (Placed, Sky) {
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(pool)))), Stand::Drawn, Crew(Some(pool)));
    let sky = Sky::new(&p).unwrap();
    (p, sky)
}

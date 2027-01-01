//! A world opened in place (the Ascended Editor's Worlds) is the one made anew from its seed.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::moment::gate_foot::GateFoot;
use world::worlds::Which;

/// World 3000 left for the world of seed 114, opened in place: it is that world, flying at its start; its land as high as that world's made anew
/// from its seed, at the gate and round it, counted as a switch of scenes; and its night sky that system's own, not the first's (BUGS.md, "the night sky stays the first world's").
#[test]
fn a_world_opened_in_place_is_one_made_anew() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(10.0), now: Some(1.797e12), ..From::default() };
    let trust = || open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust()).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    // (The weather's switch goes with one: worlds opened so, or gone to through a gate, had no clouds.)
    f.clouded.on = true;
    // (Nor were its woods and its ground drawn as far as the player's settings have them, ticket 263.)
    f.over.under.reach.trees = 8000.0;
    let reach = f.over.under.reach;
    let to = Which::gate(114);
    assert!(f.open(to, None, &pool), "room for it");
    let (mut beats, from_here) = (0, Instant::now());
    while f.opening().is_some() {
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        beats += 1;
        assert!(from_here.elapsed() < Duration::from_secs(120), "opened within two minutes");
    }
    println!("opened in {beats} beats");
    assert_eq!(f.which(), to, "the world asked for");
    assert!(!f.walks && !f.seated, "flying");
    assert!(f.clouded.on, "the weather's switch as it was");
    assert_eq!(f.over.under.reach, reach, "what is near drawn as far as it was");
    assert_eq!(f.switches(), 1, "its scene another one: whoever shows its picture lends it again");
    // (Its land round the gate there, then its stars: a job's, waited for by time, for a card with little to draw is through any count of frames before a busy
    // computer comes to it, ticket 208. One who plays sees none of it: a world is shown once its stars are there too, `Flown::waited`.)
    let (mut there, mut sky) = (false, false);
    let ours = rules::galaxy::galaxy_sky(&rules::galaxy::Galaxy::new(), 114).expect("its sky").turn;
    let from_here = Instant::now();
    while from_here.elapsed() < Duration::from_secs(90) {
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        there |= f.squares().is_some();
        sky = f.over.light.galaxy.as_ref().is_some_and(|g| g.turn == ours);
        if there && sky {
            break;
        }
    }
    assert!(sky, "its own system's stars");
    let (mut g, mut its) = Flown::new(&card, &pool, to, &from, ([320, 180], common::PLAIN), trust()).expect("that world made anew");
    assert!(g.gated.is_some() && g.rings_made(), "its gate and its near ground's room made before its first frame");
    g.settled(&card, &pool, &mut its).expect("settled");
    // (Its shadow has all it is drawn from: at this gate it lacked some pieces for ever, counted twice. Ticket 130.)
    assert!(!g.over.shade.owes && g.over.land.all_there(), "its land's shadow still owed: {}", g.over.land.told());
    let (mut a, mut b) = (GateFoot::new(f.over.place()), GateFoot::new(g.over.place()));
    for at in [[0.0, 0.0], [20.0, 30.0], [-40.0, 10.0], [5.0, -25.0]] {
        let opened = a.high_at(f.over.place(), f.squares().unwrap(), at);
        let anew = b.high_at(g.over.place(), g.squares().unwrap(), at);
        assert!(opened.is_some() && opened == anew, "its land at {at:?}: {opened:?} opened, {anew:?} made anew");
    }
}

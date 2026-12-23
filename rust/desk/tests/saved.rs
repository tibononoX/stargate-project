//! What the Ascended Editor saved, read again by a running copy (docs/ascended-editor-plan/03-tabs.md §4, phase A5; `Flown::saved_anew`, `Watch`):
//! the world's grass made again from it and on the card, and again on another card once one is lost.
mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use desk::flown::{Flown, Hands};
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use forms::grass::{HIGH, PER_KIND, WIDE, card_sizes, seen_of};
use world::numbers::grass::{FORMS, NAMES, grass_with};
use world::saved::Saved;
use world::worlds::Which;

/// The block's grass as the card is given it: how many kinds; their rows, the covers' slots, the kinds under trees.
fn grass_of(scene: &Scene) -> (f32, Vec<[f32; 4]>) {
    let w = scene.world_block();
    (w.grassMany_, w.grassKinds_.iter().chain(&w.grassSlots_).chain(&w.grassShade_).map(|v| [v.x, v.y, v.z, v.w]).collect())
}

/// Beats till the block's grass is `want`, or a minute has gone.
fn waited(flown: &mut Flown, (card, pool, scene): (&desk::card::Card, &Pool, &mut Scene), want: &(f32, Vec<[f32; 4]>)) -> bool {
    let from = Instant::now();
    while from.elapsed() < Duration::from_secs(60) {
        flown.settled(card, pool, scene).expect("settled");
        if grass_of(scene) == *want {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// A form saved half again as tall, read again by a running copy: the world's grass on the card is the game's made from it, its kinds seen as
/// measured on their pictures; a card lost and another had, made again on it the same.
#[test]
fn the_saved_reach_the_card() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust.clone()).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let before = grass_of(&scene);
    let k = NAMES.iter().position(|n| *n == "tall bunches").expect("a form");
    let mut saved = Saved::default();
    let [lo, hi] = FORMS[k].tall;
    assert!(saved.lay("grass", NAMES[k], &[("tall".into(), vec![1.5 * lo, 1.5 * hi])]).is_empty());
    let p = flown.over.place().clone();
    let (f, map) = (&p.mapped.facts, &p.mapped.map);
    let world = forms::place::TreeWorld::of(&f.env, &f.system, &f.body);
    let mut want = grass_with(map, &world::numbers::covers::covers_of(map), f.seed, &world, &saved.grass).expect("its grass");
    let sizes = card_sizes(&want.kinds);
    let each = WIDE * HIGH * 4 * PER_KIND;
    want.seen = want.kinds.iter().enumerate().map(|(k, g)| seen_of(g, &sizes[0][k * each..(k + 1) * each])).collect();
    let (many, kinds, slots, shade) = want.rows();
    let want = (many, kinds.iter().chain(&slots).chain(&shade).copied().collect::<Vec<_>>());
    assert_ne!(before, want, "a change to see");
    flown.saved_anew(Arc::new(saved));
    assert!(waited(&mut flown, (&card, &pool, &mut scene), &want), "the saved on the card");
    card.lose();
    let again = common::card(false).expect("the card again");
    let mut scene = flown.again(&again, &pool, ([320, 180], common::PLAIN), trust).expect("all made again");
    open::waited(&mut scene, &pool).expect("its programs");
    assert!(waited(&mut flown, (&again, &pool, &mut scene), &want), "the saved on the other card");
}

/// A bush of the world one is on saved half as high again: the world is made again from it aside, the old one drawn meanwhile, then is the one one
/// is on: its own bush so high, one still on foot where one stood, looking the same way, its hour gone on, its jumper where it was parked. One it
/// has none of saved after it: nothing is made again.
#[test]
fn what_else_grows_is_made_again_where_one_stands() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.walk();
    f.go(&Hands { go: [0.0, 0.0, 1.0], fast: 2.0 }, 0.0, 1.0 / 60.0);
    let bushes = |f: &Flown| f.over.place().mapped.bushes();
    let form = bushes(&f)[0].form;
    let [its, other] = [true, false].map(|own| {
        let has = |form: &forms::flora::shrubs::Form| bushes(&f).iter().any(|b| b.form == *form);
        forms::flora::shrubs::FORMS.iter().position(|(_, g)| if own { *g == form } else { !has(g) }).expect("a bush")
    });
    let mut saved = Saved::default();
    let mut higher = |k: usize| {
        let name = world::numbers::family_rows::BUSH_NAMES[k];
        let tall = saved.shrubs[k].tall.map(|v| 1.5 * v);
        assert!(saved.lay("bushes", name, &[("tall".into(), tall.to_vec())]).is_empty());
        Arc::new(saved.clone())
    };
    let was = (f.at, f.now(), f.ship.as_ref().map(|s| s.flying.ship.at), bushes(&f)[0].clone());
    f.saved_anew(higher(its));
    let from = Instant::now();
    // (Played till it is gone over to and its loading screen is over, as in the game.)
    while f.remade.made == 0 || f.loading().is_some() {
        assert!(f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame") || f.remade.made > 0, "a frame drawn meanwhile");
        assert!(from.elapsed() < Duration::from_secs(60), "made again within a minute");
    }
    println!("made again, all of it in, in {:.1} s", from.elapsed().as_secs_f64());
    assert_ne!(bushes(&f)[0], was.3, "its bush as saved");
    let r = f.over.radius();
    let off = (0..3).map(|k| (r * (f.at.up[k] - was.0.up[k])).powi(2)).sum::<f64>().sqrt();
    assert!(f.walks && off < 0.05 && (f.at.y - was.0.y).abs() < 0.05 && (f.at.yaw, f.at.pitch) == (was.0.yaw, was.0.pitch), "{off} m off: {:?}, {:?}", f.at, was.0);
    assert!(f.now() >= was.1 && f.which() == Which::gate(3000));
    let ship = f.ship.as_ref().map(|s| s.flying.ship.at);
    assert!(was.2.zip(ship).is_some_and(|(a, b)| (0..3).all(|k| (a[k] - b[k]).abs() < 0.05)), "its jumper: {:?}, then {ship:?}", was.2);
    f.saved_anew(higher(other));
    for _ in 0..60 {
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!((f.remade.made, f.switches()), (1, 1), "nothing of it to make again");
}

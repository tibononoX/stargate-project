//! What lies and grows among the trees near an eye, from a world's seed alone.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::numbers::{bushes, cacti, creeping, fungi, remains, sown, stones};
use world::patch::trees::{What, tile_at};
use world::strewn::Strewn;
use world::tiles::{Lists, TileNumbers};
use world::worlds::{Facts, Ground, Mapped, Placed, Stand, Which};

#[test]
fn the_things_near_a_gate_lie_on_its_ground() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (up, chart) = ([0.0, 1.0, 0.0], world::moment::Chart::default());
    let (mut ground, mut keys) = (Ground::new(p.mapped.map.size), Vec::new());
    for (what, reach) in [(What::Big, 150.0), (What::Small, 40.0)] {
        let mut strewn = Strewn::new(p.mapped.map.size, what);
        assert!(strewn.hold(&p, up, reach, 99));
        let all: Vec<_> = strewn.lying().copied().collect();
        // (Made elsewhere, a tile at a time, as a beat has them made: the same things.)
        let (mut beat, mut maker, mut room) = (Strewn::new(p.mapped.map.size, what), Strewn::new(p.mapped.map.size, what), Vec::new());
        while let Some(t) = beat.wants(&p, up, reach) {
            maker.tile_into(&p, t, &mut room);
            room = beat.put(t, room);
        }
        assert_eq!(beat.lying().count(), all.len(), "{what:?}: made a tile at a time, the same things");
        assert!(beat.lying().zip(&all).all(|(a, b)| a == b), "{what:?}");
        let near: Vec<_> = all.iter().filter(|t| t.on(&p, &chart).0.iter().fold(0.0, |s, v| s + v * v) < reach * reach).collect();
        assert!(near.len() > 20, "{what:?}: things lie round the gate of world 3000 ({})", near.len());
        let (mut worst, mut kinds, mut nearest) = (0f64, std::collections::BTreeMap::new(), f64::INFINITY);
        // (The squares they stand on, each made once, side by side: made for each thing anew, they were nearly all of this test's time.)
        let mut asked = Vec::new();
        for t in &near {
            p.lattice.reads(tile_at(p.lattice, p.globe.to_map(t.way(&p))).0, &mut keys);
            asked.extend(keys.iter().copied().filter(|k| !asked.contains(k)).collect::<Vec<_>>());
        }
        let made = Crew(Some(&pool)).few(asked.len(), |n| {
            let mut square = TileNumbers::default();
            p.mapped.tile(asked[n], &mut Lists::default(), &mut square);
            Some(square)
        });
        let squares: Vec<_> = asked.iter().zip(&made).filter_map(|(k, s)| Some((*k, s.as_ref()?))).collect();
        for t in &near {
            let way = t.way(&p);
            assert!(ground.hold(&p, way, |k| squares.iter().find(|s| s.0 == k).map(|s| s.1)));
            worst = worst.max((ground.bed(&p, way) - t.foot).abs());
            *kinds.entry(cacti::low(&p.numbers, t.kind).map_or(forms::things::name(t.kind), |l| l.form.name())).or_insert(0) += 1;
            // (Its world's own low cacti, mushrooms, bushes and stones by its block, today's others by their tables: `numbers::sown`.)
            let [least, most] = [0, 127].map(|w| sown::size_of(&p.numbers, t.kind, w));
            let stone = stones::which(&p.numbers, t.kind).is_some();
            assert!(t.kind < 64 && (least - 1e-9..=most + 1e-9).contains(&t.size), "{t:?}");
            assert!(t.kind < forms::things::MANY || cacti::low(&p.numbers, t.kind).is_some() || fungi::sized(&p.numbers, t.kind).is_some() || bushes::sized(&p.numbers, t.kind).is_some() || remains::sized(t.kind).is_some() || creeping::sized(t.kind).is_some() || stone, "{t:?}: a kind its world has");
            // (A big thing in the big ones' tiles, a small one in theirs; a stone in either, by its size.)
            assert!(if stone { if what == What::Big { t.size > 0.98 * stones::BIG } else { t.size < 1.02 * stones::BIG } } else { sown::room_of(&p.numbers, t.kind).is_some() == (what == What::Big) }, "{t:?}");
            let [x, z] = t.on(&p, &chart).0;
            nearest = nearest.min((x * x + z * z).sqrt());
        }
        println!("{what:?}: {} within {reach} m of the gate, {} in its tiles; their feet {worst:.3} m from their ground at most; the nearest {nearest:.1} m from the gate; {kinds:?}", near.len(), all.len());
        assert!(worst < 0.6, "{worst}");
        // (The gate's own room: its ring's, 3.6 m, and none small in it.)
        assert!(nearest > 3.6, "{nearest}");
    }
}

/// A world's flowers' colours are those a world may have, by its seed: the same seed the same, not every world alike.
#[test]
fn a_worlds_flowers_colours_are_by_its_seed() {
    use forms::flora::year::BLOOMS;
    use world::numbers::own_forms::blooms_of;
    let all: Vec<_> = (0..200).map(blooms_of).collect();
    for (seed, of) in all.iter().enumerate() {
        assert_eq!(*of, blooms_of(seed as u32), "world {seed}");
        assert!(of.iter().zip(&BLOOMS).all(|(c, may)| may.contains(c)), "world {seed}: {of:?}");
    }
    // (Each colour a world may have is some world's.)
    for (k, may) in BLOOMS.iter().enumerate() {
        assert!(may.iter().all(|c| all.iter().any(|of| of[k] == *c)), "flower {k}: a colour no world has");
    }
}

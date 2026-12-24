//! Warm nights (the sound's plan, S6): a meadow's crickets, a pond's frogs, a jungle's bush crickets, an owl, a nightjar.
use rules::environment::Biome;
use rules::system::Life;
use sound::beds::{BARE, Of, Patch, Water};
use sound::calls::{ChorusKind, Phrase, SongKind};
use sound::covers::{COVERS, lot_of};
use sound::life::Moment;
use sound::made::Gen;
use sound::nights::{Bird, Voice, nature};
use sound::score::{Hearing, World};

use crate::Scene;

fn number(name: &str) -> usize {
    COVERS.iter().position(|c| c.name == name).unwrap_or(0)
}
fn patch(name: &str) -> Patch {
    let k = number(name);
    Patch { trees: COVERS[k].trees, grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE }
}
/// The first world whose cover has that kind of chorus and no other of the night's.
fn world(cover: &str, kind: ChorusKind) -> World {
    let night = |k: ChorusKind| matches!(k, ChorusKind::Crickets | ChorusKind::Katydids | ChorusKind::Frogs);
    let of = |seed| World { biome: Biome::Forest, variant: None, lives: Life::Complex, habitability: 0.9, seed };
    let only = |w: &World| {
        let its: Vec<ChorusKind> = lot_of(number(cover), w).crowds.iter().flatten().map(|c| c.0.kind).filter(|k| night(*k)).collect();
        !its.is_empty() && its.iter().all(|k| *k == kind)
    };
    (1..4000).map(of).find(only).unwrap_or_else(|| of(1))
}
/// A night bird's phrase each nine seconds: today's, or as proposed; the same bird, another take each time.
fn sings(h: &mut Hearing, t: f64, kind: SongKind, pitch: f32) {
    if t % 9.0 < 0.05 && h.told().iter().all(|x| x.row.name != "song") {
        let take = 1 + (t / 9.0) as u32;
        let bird = h.proposed.night.zip(Voice::bird(kind));
        let source = bird.map_or_else(|| Gen::Phrase(Phrase::new(kind, pitch, take)), |(_, v)| Gen::Bird(Bird::new((v, nature(v)), pitch, (4, take))));
        h.play("song", Some([18.0, 8.0, -30.0]), 3.0, source, false);
    }
}
pub fn scenes() -> Vec<Scene> {
    let night = |celsius| Moment { sun: -20.0, rising: Some(false), season: None, celsius, wind: 1.0 };
    let scene = |name, land: crate::Ground, world: World, celsius| Scene { lasts: 24.0, breeze: 1.5, world, moment: night(celsius), ..Scene::new("night", name, land) };
    let all = |name: &'static str| -> crate::Ground { Box::new(move |_, _| patch(name)) };
    let pond = || -> crate::Ground {
        Box::new(|e, n| {
            let edge = 9.0 + 1.5 * (n / 9.0).sin();
            let wet = e > edge && e < 60.0;
            Patch { water: if wet { Water::Lake } else { Water::Dry }, over: 0.08 * (edge - e), ..patch("meadows") }
        })
    };
    let nobody = Scene::new("night", "", all("woods")).world;
    vec![
        scene("a meadow's crickets", all("meadows"), world("meadows", ChorusKind::Crickets), 22.0),
        scene("the same in the cool", all("meadows"), world("meadows", ChorusKind::Crickets), 13.0),
        Scene { walks: |t| [0.0, 1.2 * t], ..scene("a walk through them", all("meadows"), world("meadows", ChorusKind::Crickets), 22.0) },
        Scene { lasts: 40.0, ..scene("a pond's frogs", pond(), world("meadows", ChorusKind::Frogs), 20.0) },
        scene("a jungle's bush crickets", all("jungle"), world("jungle", ChorusKind::Katydids), 26.0),
        Scene { lasts: 27.0, also: |h, t| sings(h, t, SongKind::Hoot, 420.0), ..scene("an owl", all("woods"), nobody, 12.0) },
        Scene { lasts: 27.0, also: |h, t| sings(h, t, SongKind::Churr, 1050.0), ..scene("a nightjar", all("heath and moor"), nobody, 16.0) },
    ]
}

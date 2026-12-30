//! Every sound that lasts, bare, each from one place and as it is made (no way to the ear, no place round it), and each act of a boot on each ground: what the figures of
//! a sound's grain are taken from, to be held against the real thing's. `cargo run --profile live -p sound --example textures -- <folder>`.
use base::stream::Stream;
use sound::RATE;
use sound::blown::{Blown, Through, nature};
use sound::calls::{ChorusKind, call_of};
use sound::clips::Clips;
use sound::flowing::{Flowing, Voice, nature as water};
use sound::foley::GROUNDS;
use sound::made::{Drive, Gen, Wind};
use sound::nights::{self, Caller};
use sound::render::write_wav;
use sound::shore::{Open, Shore};
use sound::swarm::Swarm;
use sound::treads::{ACTS, tread};
use sound::wings::Wings;

const LONG: f32 = 24.0;

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/textures".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Clips::default();
    // (Two of it, by two seeds, one to each ear: what is made for two sides.)
    let write = |name: String, seconds: f32, drive: Option<Drive>, of: &dyn Fn(u32) -> Gen| {
        let n = (seconds * RATE) as usize / 128 * 128;
        let mut both = vec![0.0f32; 2 * n];
        for side in 0..2 {
            let (mut g, mut out) = (of(7919 * side as u32 + 3), [0.0; 128]);
            if let Some(d) = drive {
                g.drive(d);
            }
            for to in both.chunks_mut(256) {
                g.fill(&mut out, &clips, RATE);
                to.iter_mut().skip(side).step_by(2).zip(out).for_each(|(t, o)| *t = o);
            }
        }
        write_wav(&folder.join(format!("{name}.wav")), &both, 2, RATE).unwrap_or_else(|e| panic!("{e}"));
    };
    for v in [3.0, 7.0, 14.0] {
        write(format!("wind {v}"), LONG, None, &|s| Gen::Wind(Wind::new(s, v)));
    }
    for t in sound::blown::ALL {
        let v = if matches!(t, Through::Sand | Through::Edges | Through::Gully | Through::BareTwigs) { 10.0 } else { 5.0 };
        write(format!("blown {} {v}", t.name()), LONG, None, &|s| Gen::Blown(Blown::new(nature(t), s, v, RATE)));
    }
    for (name, much, white) in [("brook", 0.1, 0.35), ("stream", 0.4, 0.35), ("rapid", 0.5, 0.9), ("still river", 0.6, 0.05)] {
        write(format!("water {name}"), LONG, None, &|s| Gen::Flowing(Flowing::new((Voice::Brook, water(Voice::Brook)), s, much, 1.0, RATE).white(white)));
    }
    write("water lapping".into(), LONG, None, &|s| Gen::Flowing(Flowing::new((Voice::Lap, water(Voice::Lap)), s, 0.4, 1.6, RATE)));
    for v in [Voice::Sand, Voice::Shingle, Voice::Rocks] {
        write(format!("beach {v:?}"), 2.0 * LONG, None, &|s| Gen::Flowing(Flowing::beach((v, water(v)), (s, 5), 0.6, 9.0, 100.0, RATE)));
    }
    write("shore afar".into(), 2.0 * LONG, None, &|s| Gen::Shore(Shore::new((s, 5), 0.6, 9.0, 100.0, RATE)));
    write("open water".into(), LONG, None, &|s| Gen::Open(Open::new(s, 8.0, 9.0, RATE)));
    for kind in [ChorusKind::Crickets, ChorusKind::Katydids, ChorusKind::Cicadas, ChorusKind::Grasshoppers, ChorusKind::Frogs] {
        let call = call_of(kind, &mut Stream::new(3, 1));
        write(format!("crowd {kind:?}"), LONG, None, &|s| Gen::Swarm(Swarm::new(kind, call, s, RATE)));
        for v in nights::ALL.into_iter().filter(|v| nights::Voice::of(kind) == Some(*v)) {
            write(format!("near {v:?}"), LONG, None, &|s| Gen::Caller(Caller::new((v, nights::nature(v)), call_of(kind, &mut Stream::new(s, 1)), (s, 0), 0.0, 1.0)));
        }
    }
    for (name, hz) in [("bees", 230.0), ("flies", 180.0), ("midges", 560.0)] {
        write(format!("wings {name}"), LONG, None, &|s| Gen::Wings(Wings::new(hz, 5, s)));
    }
    // (A ground a file: each act four times, half a second and more apart.)
    for on in GROUNDS {
        let mut x = vec![0.0f32; (0.8 * 4.0 * ACTS.len() as f32 * RATE) as usize];
        for (k, act) in ACTS.iter().flat_map(|a| [*a; 4]).enumerate() {
            let (mut t, from) = (tread(on, act, 31 * k as u32 + 7, RATE), (0.8 * k as f32 * RATE) as usize);
            for to in x[from..].chunks_mut(128).take((0.8 * RATE) as usize / 128) {
                let mut out = [0.0; 128];
                let on = t.fill(&mut out, RATE);
                to.iter_mut().zip(out).for_each(|(t, o)| *t += o);
                if !on {
                    break;
                }
            }
        }
        let both: Vec<f32> = x.iter().flat_map(|v| [*v, *v]).collect();
        write_wav(&folder.join(format!("boot {on:?}.wav")), &both, 2, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
}

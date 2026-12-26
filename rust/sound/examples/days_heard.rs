//! The day's insects written as recordings, half a minute each: the crowds afar beside the plain choruses, then a few of each kind near:
//! `cargo run --profile live -p sound --example days_heard -- <folder>`.
use base::stream::Stream;
use sound::RATE;
use sound::calls::{Chorus, ChorusKind, call_of};
use sound::clips::Clips;
use sound::made::Gen;
use sound::nights::{Caller, Voice, nature};
use sound::render::write_wav;
use sound::swarm::Swarm;

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/days".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Clips::default();
    let write = |name: String, gens: Vec<Gen>| {
        let mut x = vec![0.0f32; (30.0 * RATE) as usize / 128 * 128];
        let share = 1.0 / (gens.len() as f32).sqrt();
        for mut g in gens {
            let mut out = [0.0; 128];
            for to in x.chunks_mut(128) {
                g.fill(&mut out, &clips, RATE);
                to.iter_mut().zip(out).for_each(|(t, o)| *t += o * share);
            }
        }
        write_wav(&folder.join(format!("{name}.wav")), &x, 1, RATE).unwrap_or_else(|e| panic!("{e}"));
    };
    for kind in [ChorusKind::Crickets, ChorusKind::Katydids, ChorusKind::Cicadas, ChorusKind::Grasshoppers] {
        let call = call_of(kind, &mut Stream::new(3, 1));
        write(format!("{kind:?} plain"), (0..4).map(|k| Gen::Chorus(Chorus::new(call, 2, k * 7919 + 3, RATE))).collect());
        write(format!("{kind:?} crowd"), (0..4).map(|k| Gen::Swarm(Swarm::new(kind, call, k * 7919 + 3, RATE))).collect());
    }
    for (v, kind) in [(Voice::Cicada, ChorusKind::Cicadas), (Voice::Grasshopper, ChorusKind::Grasshoppers)] {
        for seed in 1..5 {
            write(format!("{v:?} {seed}"), vec![Gen::Caller(Caller::new((v, nature(v)), call_of(kind, &mut Stream::new(seed, 1)), (seed, 0), 0.0, 1.0))]);
        }
    }
}

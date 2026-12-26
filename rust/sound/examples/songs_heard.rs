//! The birds' songs and the far beasts' calls by real notes, written as recordings, one a kind of five species, each twice; `made`: the day birds' made ones, as where a
//! recording is missing: `cargo run --profile live -p sound --example songs_heard -- <folder> [made]`.
use std::path::Path;

use sound::RATE;
use sound::calls::SongKind::{self, *};
use sound::clips::Clips;
use sound::life::song;
use sound::made::Gen;
use sound::render::write_wav;
use sound::songs::Song;
use sound::sung::Sung;

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/songs".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let made = std::env::args().nth(2).is_some();
    let clips = if made { Clips::default() } else { Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recordings")).0 };
    let of = |k: SongKind, pitch: f32, which: (u32, u32)| Sung::new(&clips, k, pitch, which).map(Gen::Sung).or_else(|| Song::is(k).then(|| Gen::Song(Song::new(k, pitch, which))));
    for k in [Whistle, Trill, Warble, Chirps, Coo, Caw, Cry, Pipe, Hoot, Churr, Howl, Bugle, Bellow] {
        let (lo, hi) = song(k).0;
        let mut all = Vec::new();
        for bird in 1..6u32 {
            for take in 0..2u32 {
                let Some(mut g) = of(k, lo + (hi - lo) * bird as f32 / 6.0, (bird, 50 + take)) else { continue };
                let mut out = [0.0; 128];
                while g.fill(&mut out, &clips, RATE) {
                    all.extend(out);
                }
                all.extend(vec![0.0; (0.35 * RATE) as usize]);
            }
        }
        if !all.is_empty() {
            write_wav(&folder.join(format!("{k:?}.wav")), &all, 1, RATE).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

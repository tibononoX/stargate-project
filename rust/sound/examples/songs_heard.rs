//! The day's birds' songs written as recordings, one a kind of three birds, each twice: `cargo run --profile live -p sound --example songs_heard -- <folder>`.
use sound::RATE;
use sound::calls::SongKind;
use sound::clips::Clips;
use sound::life::song;
use sound::made::Gen;
use sound::render::write_wav;
use sound::songs::Song;

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/songs".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Clips::default();
    for k in [SongKind::Whistle, SongKind::Trill, SongKind::Warble, SongKind::Chirps, SongKind::Coo, SongKind::Caw, SongKind::Cry, SongKind::Pipe] {
        let (lo, hi) = song(k).0;
        let mut all = Vec::new();
        for bird in 1..4u32 {
            for take in 0..2u32 {
                let mut g = Gen::Song(Song::new(k, lo + (hi - lo) * bird as f32 / 4.0, (bird, 50 + take)));
                let mut out = [0.0; 128];
                while g.fill(&mut out, &clips, RATE) {
                    all.extend(out);
                }
                all.extend(vec![0.0; (0.35 * RATE) as usize]);
            }
        }
        write_wav(&folder.join(format!("{k:?}.wav")), &all, 1, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
}

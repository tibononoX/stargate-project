//! The land's rare sounds written as recordings, one a kind, each three times: `cargo run --profile live -p sound --example rare_heard -- <folder>`.
use sound::RATE;
use sound::rare::{ALL, Rare};
use sound::render::write_wav;

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/rare".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    for e in ALL {
        let mut all = Vec::new();
        for take in 1..4 {
            let (mut g, mut out) = (Rare::new(e, take), [0.0; 128]);
            while g.fill(&mut out, RATE) {
                all.extend(out);
            }
            all.extend(vec![0.0; (0.6 * RATE) as usize]);
        }
        write_wav(&folder.join(format!("{e:?}.wav")), &all, 1, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
}

//! The sea from afar written as recordings, a minute and a half of each side by side with the plain one: `cargo run --profile live -p sound --example shore_heard -- <folder>`.
use sound::RATE;
use sound::clips::Clips;
use sound::made::{Gen, Sea, Surf};
use sound::render::write_wav;
use sound::shore::{Open, Shore};

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/shore".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Clips::default();
    let all = [
        ("shore plain", Gen::Surf(Surf::new(7, 9.0, 0.6))),
        ("shore", Gen::Shore(Shore::new((7, 11), 0.6, 9.0, 0.0, RATE))),
        ("open plain", Gen::Sea(Sea::new(7, 9.0, RATE))),
        ("open", Gen::Open(Open::new(7, 6.0, 9.0, RATE))),
    ];
    for (name, mut g) in all {
        let (mut x, mut out) = (Vec::new(), [0.0; 128]);
        while (x.len() as f32) < 90.0 * RATE {
            g.fill(&mut out, &clips, RATE);
            x.extend(out);
        }
        write_wav(&folder.join(format!("{name}.wav")), &x, 1, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
}

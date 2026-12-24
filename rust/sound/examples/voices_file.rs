//! The wind's voices as the code has them, written as a proposition's file has them (rust/docs/recipes/a-sound-proposed.md): to begin another from.
//! `cargo run --profile live -p sound --example voices_file > ascended/sounds/leaves/b.json`
use sound::blown::{ALL, VOICES};

fn main() {
    let said = |v: &[f64]| if let [one] = v { one.to_string() } else { format!("[{}]", v.iter().map(f64::to_string).collect::<Vec<_>>().join(", ")) };
    let voice = |k: usize| VOICES[k].numbers().iter().map(|(n, v)| format!("\"{n}\": {}", said(v))).collect::<Vec<_>>().join(", ");
    let all: Vec<String> = ALL.iter().enumerate().map(|(k, t)| format!("    \"{}\": {{{}}}", t.name(), voice(k))).collect();
    println!("{{\n  \"about\": \"Each cover's own voice of the wind, eleven of them, in place of the one hiss there is for all\",\n  \"wind-voices\": {{\n{}\n  }}\n}}", all.join(",\n"));
}

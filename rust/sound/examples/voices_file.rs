//! A family's voices as the code has them, written as a proposition's file has them (rust/docs/recipes/a-sound-proposed.md): to begin another from. The wind's,
//! or the family named: `water-voices`, `what-hides`, `night-callers`.
//! `cargo run --profile live -p sound --example voices_file water-voices > ascended/sounds/water/b.json`
use sound::own::{HIDES, NIGHT, Own, VOICED, WATER, things};

fn main() {
    let asked = std::env::args().nth(1);
    let families = [
        (VOICED, "Each cover's own voice of the wind, eleven of them, in place of the one hiss there is for all"),
        (WATER, "Water heard from places along its banks: a brook, a lake's edge, a beach by what it is of"),
        (HIDES, "Woods, and what stands near, hide what is behind them"),
        (NIGHT, "The night's callers near, one by one, each in its own place"),
    ];
    let Some((family, about)) = families.into_iter().find(|f| asked.as_ref().is_none_or(|a| a == f.0)) else {
        eprintln!("one of {}", families.map(|f| f.0).join(", "));
        std::process::exit(1);
    };
    let own = Own::whole(family);
    let said = |v: &[f64]| if let [one] = v { one.to_string() } else { format!("[{}]", v.iter().map(f64::to_string).collect::<Vec<_>>().join(", ")) };
    let voice = |thing: &str| own.numbers_of(family, thing).unwrap_or_default().iter().map(|(n, v)| format!("\"{n}\": {}", said(v))).collect::<Vec<_>>().join(", ");
    let all: Vec<String> = things(family).into_iter().map(|t| format!("    \"{t}\": {{{}}}", voice(t))).collect();
    println!("{{\n  \"about\": \"{about}\",\n  \"{family}\": {{\n{}\n  }}\n}}", all.join(",\n"));
}

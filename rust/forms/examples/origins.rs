//! Points of origin on a sheet, as they are cut on the ring, after the 38 signs they lie among: an SVG told out.
//! `origins [how many worlds] [how many across] [the first one's seed, or `hand`: those picked by hand, or `places`: worlds whose sign tells of them]`.
use std::fmt::Write as _;

use forms::gate::signs::{Edge, origin_sign, sign_of};
use rules::address::seeded_address;
use rules::canon::CANON;
use rules::origin::{by_hand, origin_of, tells_of_its_world};

/// A cell of the sheet, units: a sign is up to 117 across.
const CELL: f64 = 132.0;

fn drawn(out: &mut String, pieces: &[Vec<Edge>], n: usize, across: usize, ink: &str) {
    let (x, y) = ((n % across) as f64 * CELL + CELL / 2.0, (n / across) as f64 * CELL + CELL / 2.0);
    for piece in pieces {
        let mut path = String::new();
        for e in piece {
            for (i, [u, v]) in e.at.iter().enumerate() {
                let _ = write!(path, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, x + u, y + v);
            }
            path.push('Z');
        }
        let _ = writeln!(out, "<path fill='{ink}' fill-rule='evenodd' d='{path}'/>");
    }
}

fn main() {
    let mut given = std::env::args().skip(1);
    let many: usize = given.next().and_then(|n| n.parse().ok()).unwrap_or(120);
    let across: usize = given.next().and_then(|n| n.parse().ok()).unwrap_or(16);
    let which = given.next().unwrap_or_default();
    let from: u32 = which.parse().unwrap_or(1);
    let seeded = |n: u32| (seeded_address(n, |_| false).unwrap_or_default().0, n);
    let gates: Vec<(String, u32)> = match which.as_str() {
        "hand" => by_hand().filter_map(|a| CANON.iter().find(|c| c.address == a)).map(|c| (c.address.to_string(), c.seed)).collect(),
        "places" => (1..).map(seeded).filter(|(a, n)| tells_of_its_world(a, *n)).take(many).collect(),
        _ => (from..).map(seeded).take(many).collect(),
    };
    let mut out = String::new();
    let signs: Vec<_> = ('A'..='Z').chain('a'..='n').map(sign_of).filter(|s| !s.is_empty()).collect();
    for (n, sign) in signs.iter().enumerate() {
        drawn(&mut out, sign, n, across, "#8fb7d8");
    }
    let first = signs.len().div_ceil(across) * across;
    for (n, (address, world)) in gates.iter().enumerate() {
        drawn(&mut out, &origin_sign(&origin_of(address, *world)), first + n, across, "#f0e6d2");
    }
    eprintln!("{}", gates.iter().map(|(address, world)| format!("{address} {world}")).collect::<Vec<_>>().join(", "));
    let (wide, tall) = (across as f64 * CELL, (first + gates.len()).div_ceil(across) as f64 * CELL);
    println!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {wide} {tall}' width='{wide}' height='{tall}'><rect width='100%' height='100%' fill='#1b1e22'/>{out}</svg>");
}

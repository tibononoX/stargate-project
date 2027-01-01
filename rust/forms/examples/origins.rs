//! Points of origin on a sheet, as they are cut on the ring, after the 38 signs they lie among: an SVG told out.
//! `origins [how many] [how many across] [what each address begins with]`.
use std::fmt::Write as _;

use forms::gate::signs::{Edge, origin_sign, sign_of};
use rules::origin::origin_of;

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
    let begins = given.next().unwrap_or_else(|| "sheet".into());
    let mut out = String::new();
    let signs: Vec<_> = ('A'..='Z').chain('a'..='n').map(sign_of).filter(|s| !s.is_empty()).collect();
    for (n, sign) in signs.iter().enumerate() {
        drawn(&mut out, sign, n, across, "#8fb7d8");
    }
    let first = signs.len().div_ceil(across) * across;
    for n in 0..many {
        drawn(&mut out, &origin_sign(&origin_of(&format!("{begins}{n}"))), first + n, across, "#f0e6d2");
    }
    let (wide, tall) = (across as f64 * CELL, (first + many).div_ceil(across) as f64 * CELL);
    println!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {wide} {tall}' width='{wide}' height='{tall}'><rect width='100%' height='100%' fill='#1b1e22'/>{out}</svg>");
}

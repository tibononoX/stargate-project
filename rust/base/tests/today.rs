//! Streams and sums against today's JavaScript (tools/today/answers/facts.ts `sums`).
#![allow(clippy::unwrap_used)]

use base::stream::Stream;
use base::sums;

fn given(name: &str) -> Vec<f64> {
    let bytes = std::fs::read(format!("{}/tests/given/{name}.f64", env!("CARGO_MANIFEST_DIR"))).unwrap();
    bytes.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect()
}

#[test]
fn a_stream_is_today_s() {
    for row in given("streams").chunks_exact(18) {
        let mut s = Stream::new(row[0] as u32, row[1] as u32);
        for v in &row[2..] {
            assert_eq!(s.share().to_bits(), v.to_bits(), "seed {}, salt {}", row[0], row[1]);
        }
    }
}

/// How many units in the last place two numbers are apart.
fn apart(a: f64, b: f64) -> u64 {
    if a == b || a.is_nan() && b.is_nan() { 0 } else { (a.to_bits() as i64).wrapping_sub(b.to_bits() as i64).unsigned_abs() }
}

#[test]
fn the_sums_are_today_s_to_the_last_place() {
    let x = given("sums/x");
    let y = |k: usize| x[(k + 1) % x.len()];
    type One = fn(f64) -> f64;
    let ones: [(&str, One); 13] = [
        ("sin", sums::sin),
        ("cos", sums::cos),
        ("tan", sums::tan),
        ("exp", sums::exp),
        ("cbrt", sums::cbrt),
        ("atan", sums::atan),
        ("tanh", sums::tanh),
        ("sinh", sums::sinh),
        ("cosh", sums::cosh),
        ("log", |x| sums::log(x.abs())),
        ("log2", |x| sums::log2(x.abs())),
        ("log10", |x| sums::log10(x.abs())),
        ("sqrt", |x| x.abs().sqrt()),
    ];
    let told = |name: &str, f: &dyn Fn(usize) -> f64, most: u64| {
        let all: Vec<u64> = given(&format!("sums/{name}")).iter().enumerate().map(|(k, v)| apart(f(k), *v)).collect();
        let (other, worst) = (all.iter().filter(|a| **a > 0).count(), *all.iter().max().unwrap());
        println!("{name}: {other} of {} others, {worst} units at most", all.len());
        assert!(worst <= most, "{name}: {worst} units apart");
    };
    for (name, f) in ones {
        told(name, &|k| f(x[k]), 2);
    }
    // (Of today's own sines.)
    let sines = given("sums/sin");
    told("asin", &|k| sums::asin(sines[k]), 2);
    told("acos", &|k| sums::acos(sines[k]), 2);
    told("atan2", &|k| sums::atan2(x[k], y(k)), 2);
    told("hypot", &|k| sums::hypot(x[k], y(k)), 2);
    told("pow", &|k| sums::pow(x[k].abs(), y(k)), 2);
}

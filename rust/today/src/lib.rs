use std::path::{Path, PathBuf};

use base::bytemuck::{self, Pod};
use serde::Serialize;
pub use serde_json::Value;

mod kept;
pub use kept::{Kept, keeping};

/// Where today's answers are: `rust/answers/`, or the folder `STARGATE_ANSWERS` names. None where they were not written out.
pub fn folder() -> Option<PathBuf> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../answers");
    let at = std::env::var_os("STARGATE_ANSWERS").map_or(here, PathBuf::from);
    at.join("from.txt").exists().then_some(at)
}

pub fn text(name: &str) -> Option<String> {
    std::fs::read_to_string(folder()?.join(name)).ok()
}
/// A file of answers, one a line.
pub fn lines(name: &str) -> Option<Vec<Value>> {
    text(name)?.lines().map(|l| serde_json::from_str(l).ok()).collect()
}
pub fn value(name: &str) -> Option<Value> {
    serde_json::from_str(&text(name)?).ok()
}
/// A long list, as the machine holds it.
pub fn list<T: Pod>(name: &str) -> Option<Vec<T>> {
    let bytes = std::fs::read(folder()?.join(name)).ok()?;
    Some(bytes.chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned).collect())
}

/// Where today's game has a seed's gate, of the eight worlds its answers are of: the way to it from its planet's middle, and how it faces, radians.
pub fn gate(seed: u32) -> Option<([f64; 3], f64)> {
    let lines = lines(&format!("places/{seed}.jsonl"))?;
    let place = &lines.first()?["place"];
    Some((serde_json::from_value(place["up"].clone()).ok()?, place["facing"].as_f64()?))
}

/// How far two answers may be apart: a share of them, or so much, whichever lets more.
#[derive(Clone, Copy, Debug)]
pub struct Within {
    pub share: f64,
    pub much: f64,
}
/// The last places alone: what sums that differ by a unit or two leave after a few steps.
pub const LAST_PLACES: Within = Within { share: 1e-11, much: 1e-12 };

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        // (What text has no number for, out.ts `plain`.)
        Value::String(s) => match s.as_str() {
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            "-0" => Some(-0.0),
            _ => None,
        },
        _ => None,
    }
}

fn near(a: f64, b: f64, w: Within) -> bool {
    a == b || a.is_nan() && b.is_nan() || (a - b).abs() <= w.much.max(w.share * a.abs().max(b.abs()))
}

/// Ours against today's, name by name: what differs, with the way to it. What today's does not tell (a name left out, or null) must be null in ours.
pub fn apart(today: &Value, ours: &Value, w: Within) -> Vec<String> {
    let mut out = Vec::new();
    walk(today, ours, w, &mut String::new(), &mut out);
    out
}

fn walk(today: &Value, ours: &Value, w: Within, at: &mut String, out: &mut Vec<String>) {
    if let (Some(a), Some(b)) = (number(today), number(ours)) {
        if !near(a, b, w) {
            out.push(format!("{at}: {a} today, {b} here"));
        }
        return;
    }
    let long = at.len();
    match (today, ours) {
        (Value::Object(a), Value::Object(b)) => {
            let names: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for k in names {
                at.push('.');
                at.push_str(k);
                walk(a.get(k).unwrap_or(&Value::Null), b.get(k).unwrap_or(&Value::Null), w, at, out);
                at.truncate(long);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                out.push(format!("{at}: {} of them today, {} here", a.len(), b.len()));
            }
            for (k, (a, b)) in a.iter().zip(b).enumerate() {
                at.push_str(&format!("[{k}]"));
                walk(a, b, w, at, out);
                at.truncate(long);
            }
        }
        _ if today == ours => {}
        _ => {
            let short = |v: &Value| v.to_string().chars().take(80).collect::<String>();
            out.push(format!("{at}: {} today, {} here", short(today), short(ours)));
        }
    }
}

/// The same for anything of ours that can be told.
pub fn differs(today: &Value, ours: &impl Serialize, w: Within) -> Vec<String> {
    match serde_json::to_value(ours) {
        Ok(v) => apart(today, &v, w),
        Err(e) => vec![e.to_string()],
    }
}

/// Two long lists: how many are further apart than they may be, the most and where.
#[derive(Debug, Default, PartialEq)]
pub struct Told {
    pub over: usize,
    pub most: f64,
    pub at: usize,
    pub mean: f64,
}
pub fn lists<T: Copy + Into<f64>>(today: &[T], ours: &[T], w: Within) -> Result<Told, String> {
    if today.len() != ours.len() {
        return Err(format!("{} numbers today, {} here", today.len(), ours.len()));
    }
    let mut t = Told::default();
    for (k, (a, b)) in today.iter().zip(ours).enumerate() {
        let (a, b): (f64, f64) = ((*a).into(), (*b).into());
        let d = if a == b { 0.0 } else { (a - b).abs() };
        t.over += usize::from(!near(a, b, w));
        t.mean += d / today.len() as f64;
        if d > t.most || d.is_nan() {
            (t.most, t.at) = (d, k);
        }
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Value {
        serde_json::from_str(s).expect("json")
    }

    #[test]
    fn what_differs_is_told_with_its_way() {
        let (a, b) = (json(r#"{"a":[1,{"b":2.0}],"c":null,"d":"NaN"}"#), json(r#"{"a":[1,{"b":2.5}],"d":"NaN"}"#));
        assert_eq!(apart(&a, &b, LAST_PLACES), [".a[1].b: 2 today, 2.5 here"]);
        assert_eq!(apart(&a, &b, Within { share: 0.5, much: 0.0 }), Vec::<String>::new());
        assert_eq!(apart(&json("[1]"), &json("[1,2]"), LAST_PLACES).len(), 1);
    }

    #[test]
    fn a_number_that_is_none_is_told() {
        let t = lists(&[1.0f64, 2.0], &[1.0, f64::NAN], LAST_PLACES).expect("as many");
        assert_eq!((t.over, t.at), (1, 1));
    }
}

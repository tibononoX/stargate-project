//! What was held, and what is not today's: how many numbers, which, the worst.
use serde_json::Value;

#[derive(Default)]
pub struct Tally {
    pub numbers: usize,
    pub wrong: Vec<String>,
    pub worst: f64,
    pub off: usize,
}
/// A number as today's answers write it (text has no word for -0, nor for what is no number).
pub fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| match v.as_str().unwrap() {
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        other => other.parse().unwrap(),
    })
}
/// Every number in a value, in its order.
pub fn flat(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(all) => all.iter().flat_map(flat).collect(),
        Value::Object(all) => all.values().flat_map(flat).collect(),
        Value::Bool(b) => vec![f64::from(u8::from(*b))],
        Value::Null => Vec::new(),
        other => vec![num(other)],
    }
}
impl Tally {
    /// 64-bit numbers, to the bit.
    pub fn held(&mut self, what: &str, ours: &[f64], theirs: &[f64]) {
        if ours.len() != theirs.len() {
            self.wrong.push(format!("{what}: {} numbers, today's {}", ours.len(), theirs.len()));
        }
        self.numbers += ours.len();
        let mut first = true;
        for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max((a - b).abs());
                self.off += 1;
                if self.wrong.len() < 40 && first {
                    self.wrong.push(format!("{what}[{k}]: {a:e}, today's {b:e}"));
                    first = false;
                }
            }
        }
    }
    /// The card's numbers (32 bits), to the bit.
    pub fn floats(&mut self, what: &str, ours: &[f32], theirs: &[f32]) {
        if ours.len() != theirs.len() {
            self.wrong.push(format!("{what}: {} floats, today's {}", ours.len(), theirs.len()));
        }
        self.numbers += ours.len();
        let mut first = true;
        for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max(f64::from((a - b).abs()));
                self.off += 1;
                if self.wrong.len() < 40 && first {
                    self.wrong.push(format!("{what}, number {k} (corner {} float {}): {a:e}, today's {b:e}", k / 16, k % 16));
                    first = false;
                }
            }
        }
    }
    /// The card's numbers, none further off than so much.
    pub fn close(&mut self, what: &str, ours: &[f32], theirs: &[f32], within: f32) {
        self.numbers += ours.len();
        let off = ours.iter().zip(theirs).filter(|(a, b)| a.to_bits() != b.to_bits()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        if ours.len() != theirs.len() || off > within {
            self.wrong.push(format!("{what}: {} floats, today's {}, {off:e} off", ours.len(), theirs.len()));
        }
    }
    pub fn same<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, ours: &T, theirs: &T) {
        self.numbers += 1;
        if ours != theirs {
            self.wrong.push(format!("{what}: {ours:?}, today's {theirs:?}"));
        }
    }
    pub fn done(self, what: &str) {
        println!("{what}: {} numbers held; not today's to the bit: {}, the worst {:e} off", self.numbers, self.off, self.worst);
        assert!(
            self.wrong.is_empty(),
            "{what}: {} are not today's, the worst {:e} off:\n{}",
            self.wrong.len(),
            self.worst,
            self.wrong.iter().take(24).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

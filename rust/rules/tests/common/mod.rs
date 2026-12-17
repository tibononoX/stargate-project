use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use today::{LAST_PLACES, Value, Within, differs};

/// All of today's answers of a name; the few kept here where they were not written out.
pub fn answers(name: &str) -> Vec<Value> {
    if let Some(all) = today::lines(&format!("{name}.jsonl")) {
        return all;
    }
    let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given").join(format!("{name}.jsonl"));
    let text = std::fs::read_to_string(kept).expect("kept answers");
    text.lines().map(|l| l.parse().expect("json")).collect()
}
/// What differs, by name: how many seeds, and the first few of them with their ways.
#[derive(Default)]
pub struct Apart(BTreeMap<String, (usize, Vec<String>)>);
impl Apart {
    pub fn look(&mut self, seed: u32, name: &str, today: &Value, ours: &impl Serialize, within: Within) {
        let found = differs(today, ours, within);
        if found.is_empty() {
            return;
        }
        let at = self.0.entry(name.into()).or_default();
        at.0 += 1;
        if at.1.len() < 4 {
            at.1.push(format!("{seed}: {}", found.into_iter().take(3).collect::<Vec<_>>().join("; ")));
        }
    }
    pub fn none(self) {
        let told: Vec<String> = self.0.into_iter().map(|(name, (many, first))| format!("{name}: {many} seeds\n  {}", first.join("\n  "))).collect();
        assert!(told.is_empty(), "\n{}", told.join("\n"));
    }
}

/// Anything that can be told, by one name.
pub trait Tell {
    fn tell(&self, apart: &mut Apart, seed: u32, name: &str, today: &Value);
}
impl<T: Serialize> Tell for T {
    fn tell(&self, apart: &mut Apart, seed: u32, name: &str, today: &Value) {
        apart.look(seed, name, today, self, LAST_PLACES);
    }
}

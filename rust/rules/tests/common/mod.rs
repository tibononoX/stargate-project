use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use today::{LAST_PLACES, Value, Within, differs};

/// The files of answers read (a test's own: they live as long as it), whose lines what differs is found of.
static READ: std::sync::Mutex<Vec<&'static today::Kept>> = std::sync::Mutex::new(Vec::new());
fn read() -> std::sync::MutexGuard<'static, Vec<&'static today::Kept>> {
    READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// All of today's answers of a name, or the few kept here where they were not written out; the Rust's own where a rule left today's game on
/// purpose (`given/ours`, `today::Kept`).
pub fn answers(name: &str) -> &'static [Value] {
    let kept: &'static today::Kept = Box::leak(Box::new(today::Kept::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given"), &format!("{name}.jsonl"))));
    read().push(kept);
    kept.lines()
}
/// While keeping (`STARGATE_KEEP`): `ours` is what the Rust says where a line read says `today`.
pub fn found(today: &Value, ours: &impl Serialize) {
    if today::keeping()
        && let Ok(ours) = serde_json::to_value(ours)
    {
        read().iter().for_each(|k| k.found(today, &ours));
    }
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
        self::found(today, ours);
        let at = self.0.entry(name.into()).or_default();
        at.0 += 1;
        if at.1.len() < 4 {
            at.1.push(format!("{seed}: {}", found.into_iter().take(3).collect::<Vec<_>>().join("; ")));
        }
    }
    /// Nothing differs; while keeping, what differs is kept as the Rust's own instead.
    pub fn none(self) {
        if today::keeping() {
            return read().iter().for_each(|k| _ = k.keep());
        }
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

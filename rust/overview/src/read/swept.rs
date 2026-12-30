//! What the turns' script cleared by itself of what fills the disks (scripts/turnSweep.mjs; the owner, 2026-12-30: "so I don't have to manually tell you to deleted them"): a line in `swept.jsonl`, beside
//! the turns, for each time something went.
use std::path::Path;

use super::{lines, whole};

/// GB cleared since `from`, whole, of all kinds together.
pub fn since(turns: &Path, from: i64) -> u64 {
    let bytes = |l: &serde_json::Value| l["freed"].as_object().map_or(0, |kinds| kinds.values().filter_map(serde_json::Value::as_u64).sum::<u64>());
    let all: u64 = lines(&turns.join("swept.jsonl")).iter().filter(|l| whole(l, "at").is_some_and(|at| at >= from)).map(bytes).sum();
    all >> 30
}
/// Told with the disks; none, under a GB: it changes nothing one sees there.
pub fn told(gb: u64) -> Option<String> {
    (gb > 0).then(|| format!("Cleared by itself today: {gb} GB"))
}

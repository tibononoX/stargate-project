//! A run's smaller file, `logs/sent/<ms>.jsonl`, of the same name as its whole one: what a player's launcher may send of it, if they said yes (docs/systems/profiler.md). What
//! happened, line by line, as it comes; what the frames took, summed over ten seconds, what is nothing in it left out.
use serde_json::{Value, json};

/// Its frames are told over so long, and where one is so often, s.
const EACH: f64 = 10.0;
/// So many late frames a minute, the others counted.
const LATES: u32 = 10;
/// The least of a frame that is told, ms: one of the card's passes; one of the processor's stretches.
const LEAST: [f64; 2] = [0.05, 0.1];

/// Frames told together: how long they lasted, s; how many; their sums, by what a line of the whole file calls them.
#[derive(Default)]
struct Summed {
    time: f64,
    frames: f64,
    longest: f64,
    /// Up to when.
    t: Value,
    times: Vec<(i64, u64)>,
    seen: Vec<u64>,
    /// The card's passes and the processor's stretches, each summed over the frames, ms.
    parts: [Vec<(String, f64)>; 2],
    /// What it worked and waited.
    of: [f64; 2],
    /// What was made of the land (`land.rs`): each kind, summed over the frames, the most in one.
    land: Vec<(String, f64, f64)>,
    /// What is told as it last was: the world, how high, on foot, the memory.
    last: Vec<(&'static str, Value)>,
}
#[derive(Default)]
pub struct Sent {
    summed: Summed,
    /// The minute, its late frames told; all those that were not, since the last summed line.
    lates: (u64, u32, u64),
    /// When one's place was last told; the one since, kept back.
    here: Option<f64>,
    held: Option<Value>,
}

fn number(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_array).into_iter().flatten()
}
fn rounded(v: f64, by: f64) -> f64 {
    (v * by).round() / by
}
impl Summed {
    fn world(&self) -> Option<&Value> {
        self.last.iter().find(|l| l.0 == "world").map(|l| &l.1)
    }
    fn add(&mut self, v: &Value) {
        let frames = number(v, "frames");
        self.time += number(v, "for");
        self.frames += frames;
        self.longest = self.longest.max(number(v, "longest"));
        self.t = v["t"].clone();
        for pair in list(v, "times") {
            let (ms, n) = (pair[0].as_f64().unwrap_or(0.0).round() as i64, pair[1].as_u64().unwrap_or(0));
            match self.times.iter_mut().find(|t| t.0 == ms) {
                Some(t) => t.1 += n,
                None => self.times.push((ms, n)),
            }
        }
        for (k, n) in list(v, "seen").enumerate() {
            if self.seen.len() <= k {
                self.seen.push(0);
            }
            self.seen[k] += n.as_u64().unwrap_or(0);
        }
        for (to, key) in self.parts.iter_mut().zip(["card", "cpu"]) {
            for part in list(v, key) {
                let (name, ms) = (part[0].as_str().unwrap_or_default(), part[1].as_f64().unwrap_or(0.0) * frames);
                match to.iter_mut().find(|p| p.0 == name) {
                    Some(p) => p.1 += ms,
                    None => to.push((name.into(), ms)),
                }
            }
        }
        for (to, key) in self.of.iter_mut().zip(["work", "wait"]) {
            *to += number(v, key) * frames;
        }
        for part in list(v, "land") {
            let (name, sum, most) = (part[0].as_str().unwrap_or_default(), part[1].as_f64().unwrap_or(0.0) * frames, part[2].as_f64().unwrap_or(0.0));
            match self.land.iter_mut().find(|p| p.0 == name) {
                Some(p) => (p.1, p.2) = (p.1 + sum, p.2.max(most)),
                None => self.land.push((name.into(), sum, most)),
            }
        }
        self.last = ["world", "high", "foot", "ram", "vram"].into_iter().filter_map(|key| Some((key, v.get(key)?.clone()))).collect();
    }
    fn told(mut self, more: u64) -> Option<Value> {
        if self.frames < 1.0 {
            return None;
        }
        let mean = |sum: f64| rounded(sum / self.frames, 100.0);
        let parts = |k: usize| self.parts[k].iter().map(|(name, sum)| (name, mean(*sum))).filter(|p| p.1 >= LEAST[k]).map(|(name, ms)| json!([name, ms])).collect::<Value>();
        self.times.sort_unstable();
        let mut line = json!({
            "t": self.t, "for": rounded(self.time, 100.0), "frames": self.frames as u64, "longest": rounded(self.longest, 10.0), "times": self.times, "seen": self.seen,
            "card": parts(0), "cpu": parts(1), "work": mean(self.of[0]), "wait": mean(self.of[1]),
        });
        if !self.land.is_empty() {
            line["land"] = self.land.iter().map(|(name, sum, most)| json!([name, mean(*sum), most])).collect();
        }
        if more > 0 {
            line["lates"] = more.into();
        }
        for (key, is) in self.last {
            line[key] = if key == "high" { rounded(is.as_f64().unwrap_or(0.0), 10.0).into() } else { is };
        }
        Some(line)
    }
}
impl Sent {
    /// What a line of the whole file gives this one: itself, what was waiting before it, or nothing yet.
    pub fn line(&mut self, v: &Value) -> Vec<Value> {
        let t = number(v, "t");
        if v.get("frames").is_some() {
            // (Frames of two worlds are never summed.)
            let mut out: Vec<Value> = if self.summed.world().is_some_and(|w| *w != v["world"]) { self.summed().into_iter().collect() } else { Vec::new() };
            self.summed.add(v);
            if self.summed.time >= EACH {
                out.extend(self.summed());
            }
            return out;
        }
        if v.get("late").is_some() {
            let minute = (t / 60.0) as u64;
            if self.lates.0 != minute {
                (self.lates.0, self.lates.1) = (minute, 0);
            }
            if self.lates.1 >= LATES {
                self.lates.2 += 1;
                return Vec::new();
            }
            self.lates.1 += 1;
            let of: Value = list(v, "of").map(|p| (&p[0], rounded(p[1].as_f64().unwrap_or(0.0), 10.0))).filter(|p| p.1 >= LEAST[1]).map(|p| json!([p.0, p.1])).collect();
            return vec![json!({ "t": v["t"], "late": rounded(number(v, "late"), 10.0), "of": of })];
        }
        if v.get("here").is_some() {
            if v.get("mark").is_none() && self.here.is_some_and(|last| t - last < EACH) {
                self.held = Some(v.clone());
                return Vec::new();
            }
            (self.here, self.held) = (Some(t), None);
        }
        let mut out = Vec::new();
        // (Nor are frames of two sizes of the window: `Telemetry::sized`.)
        if v.get("size").is_some() {
            out.extend(self.summed());
        }
        if v.get("fault").is_some() || v.get("end").is_some() {
            out.extend(self.held.take().filter(|_| v.get("fault").is_some()));
            out.extend(self.summed());
        }
        out.push(v.clone());
        out
    }
    fn summed(&mut self) -> Option<Value> {
        if self.summed.frames < 1.0 {
            return None;
        }
        std::mem::take(&mut self.summed).told(std::mem::take(&mut self.lates.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(t: f64, world: &str) -> Value {
        json!({
            "t": t, "for": 2.0, "frames": 100, "longest": t, "times": [[16.0, 60], [16.3, 30], [30.1, 10]], "seen": [90, 10], "world": world, "high": 1.72, "foot": true,
            "card": [["sky", 0.04], ["the land", 2.0]], "work": 4.0, "wait": 1.0, "cpu": [["drawn", 5.0, 0.3], ["shown", 0.05, 0.0]], "ram": [1, 2], "vram": [3, 4],
            "land": [["pieces", 1.5, t]],
        })
    }

    #[test]
    fn the_smaller_file_sums_its_frames_and_leaves_out_what_is_nothing() {
        let mut s = Sent::default();
        assert!((1..5).all(|k| s.line(&frames(f64::from(k) * 2.0, "3000")).is_empty()));
        let line = s.line(&frames(10.0, "3000")).remove(0);
        assert_eq!((&line["for"], &line["frames"], &line["longest"], &line["t"]), (&json!(10.0), &json!(500), &json!(10.0), &json!(10.0)));
        assert_eq!((&line["times"], &line["seen"]), (&json!([[16, 450], [30, 50]]), &json!([450, 50])));
        assert_eq!((&line["card"], &line["cpu"]), (&json!([["the land", 2.0]]), &json!([["drawn", 5.0]])));
        assert_eq!((&line["work"], &line["high"], &line["foot"], &line["vram"]), (&json!(4.0), &json!(1.7), &json!(true), &json!([3, 4])));
        assert_eq!(line["land"], json!([["pieces", 1.5, 10.0]]));
        // Another world's are apart; what ends the run tells what was waiting first.
        assert!(s.line(&frames(12.0, "3000")).is_empty());
        assert_eq!(s.line(&frames(14.0, "12")).iter().map(|l| l["world"].clone()).collect::<Vec<_>>(), ["3000"]);
        let last = s.line(&json!({ "t": 15.0, "end": true }));
        assert_eq!((last.len(), &last[0]["world"], &last[1]["end"]), (2, &json!("12"), &json!(true)));
    }

    #[test]
    fn late_frames_and_places_come_in_measure() {
        let mut s = Sent::default();
        let late = |t: f64| json!({ "t": t, "late": 120.04, "of": [["drawn", 100.0], ["shown", 0.01]] });
        let told = (0..30).flat_map(|k| s.line(&late(f64::from(k)))).collect::<Vec<_>>();
        assert_eq!((told.len(), &told[0]), (10, &json!({ "t": 0.0, "late": 120.0, "of": [["drawn", 100.0]] })));
        assert_eq!(s.line(&late(61.0)).len(), 1, "another minute's");
        s.line(&frames(62.0, "3000"));
        let here = |t: f64| json!({ "t": t, "here": format!("at {t}") });
        let told = (0..50).flat_map(|k| s.line(&here(62.0 + f64::from(k) / 2.0))).map(|l| l["t"].clone()).collect::<Vec<_>>();
        assert_eq!(told, [62.0, 72.0, 82.0]);
        // At a fault: where one was just before it, the frames up to it, then the fault.
        let last = s.line(&json!({ "t": 90.0, "fault": "it broke" }));
        assert_eq!((&last[0]["here"], &last[1]["lates"], &last[2]["fault"]), (&json!("at 86.5"), &json!(20), &json!("it broke")));
    }
}

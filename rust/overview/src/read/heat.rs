//! The processor's heat and its watts, as Core Temp shares them with other programs while it runs (the owner, 2026-12-29): Windows tells neither.
use winsafe::prelude::*;
use winsafe::{HFILE, co};

/// Where it writes them, for any program to read; so much of it is looked at.
const SHARED: &str = "CoreTempMappingObjectEx";
const LONG: usize = 4096;
/// Not there, it is looked for again after so long only, ms.
const AGAIN: i64 = 20_000;

/// Of the hottest of its cores, °C; its watts, where they are told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heat {
    pub heat: f32,
    pub watts: Option<f32>,
}

/// What Core Temp's memory says, by the places its makers give (alcpu.com/CoreTemp/developers.html); none, it is empty or says what cannot be.
pub fn heat(shared: &[u8]) -> Option<Heat> {
    let four = |at: usize| shared.get(at..at + 4).map(|b| [b[0], b[1], b[2], b[3]]);
    let whole = |at| four(at).map(u32::from_le_bytes);
    let part = |at| four(at).map(f32::from_le_bytes);
    let flag = |at: usize| shared.get(at).is_some_and(|b| *b != 0);
    let cores = (whole(1536)? * whole(1540)?.max(1)).min(256) as usize;
    let most = whole(1024)? as f32;
    // (In Fahrenheit, or counted down from the most it bears, where its user asked for it.)
    let core = |k: usize| {
        let t = part(1544 + 4 * k)?;
        let t = if flag(2685) { most - t } else { t };
        Some(if flag(2684) && !flag(2685) { (t - 32.0) / 1.8 } else { t })
    };
    let heat = (0..cores).filter_map(core).filter(|t| (1.0..150.0).contains(t)).reduce(f32::max)?;
    let watts = (flag(2687) && whole(2688)? >= 2).then(|| part(3204)).flatten().filter(|w| (0.1..2000.0).contains(w));
    Some(Heat { heat, watts })
}

/// Read again at each look, from Core Temp.
#[derive(Default)]
pub struct Told {
    missed: i64,
}
impl Told {
    pub fn look(&mut self, now: i64) -> Option<Heat> {
        if now - self.missed < AGAIN {
            return None;
        }
        let told = read();
        if told.is_none() {
            self.missed = now;
        }
        told
    }
}
fn read() -> Option<Heat> {
    // (The one call that opens it: with Core Temp away it makes an empty one, gone again as this returns.)
    let shared = HFILE::INVALID.CreateFileMapping(None, co::PAGE::READONLY, None, Some(LONG as u64), Some(SHARED)).ok()?;
    let view = shared.MapViewOfFile(co::FILE_MAP::READ, 0, Some(LONG)).ok()?;
    heat(view.as_slice(LONG))
}

//! Today's recordings tidied as they are read (docs/systems/the-recordings.md), what is heard in them let be, as loud, as harsh and as full as they were made: what is
//! under hearing and off the middle taken out; no silence before them, no end cut short; those that go round, round with no seam. Their files are left as they are.
use crate::dsp::{Biquad, Kind};

/// How a recording is heard: once, or round and round, so many s of its end laid over its beginning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    Once,
    /// Cut into takes already, clean (`takes.rs`): let be.
    Takes,
    Round(f32),
}
/// Those the game lets go round.
pub fn heard(name: &str) -> Heard {
    match name {
        "stargate/wormholeLoop" => Heard::Round(1.5),
        "alarms/sgc_alarm" | "alarms/sgc_offworld-alarm" => Heard::Round(0.012),
        _ if name.starts_with(crate::takes::TAKES) => Heard::Takes,
        _ => Heard::Once,
    }
}
/// What was found wrong with one: how far off the middle it was, s of silence taken from before it, s its end was made to fade.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Found {
    pub off: f32,
    pub silent: f32,
    pub fades: f32,
}
/// Under so many Hz nothing is meant to be heard.
const UNDER: f32 = 20.0;
/// It begins where it first is so far under its loudest, dB, and is over where it last is so far under.
const BEGINS: f32 = -52.0;
const OVER: f32 = -66.0;

/// One channel of all of them, made good.
pub fn mended(channels: Vec<Vec<f32>>, rate: f32, heard: Heard) -> (Vec<f32>, Found) {
    let mut found = Found::default();
    let many = channels.len().max(1) as f32;
    let n = channels.iter().map(Vec::len).min().unwrap_or(0);
    let mut x: Vec<f32> = (0..n).map(|k| channels.iter().map(|c| c[k]).sum::<f32>() / many).collect();
    if n < 64 || heard == Heard::Takes {
        return (x, found);
    }
    found.off = x.iter().sum::<f32>() / n as f32;
    // (There and back over it: once alone, it holds the lows back against the rest, and it is not the recording any more.)
    for _ in 0..2 {
        let mut low = Biquad::new(Kind::High, UNDER, 0.71, rate);
        if heard != Heard::Once {
            // (What goes round has its end before its beginning.)
            x[n.saturating_sub(rate as usize)..].iter().for_each(|v| {
                low.run(*v);
            });
        }
        low.block(&mut x);
        x.reverse();
    }
    match heard {
        Heard::Once => once(&mut x, rate, &mut found),
        Heard::Takes => {}
        Heard::Round(s) => round(&mut x, rate, s, &mut found),
    }
    (x, found)
}

/// Its loudness by hundredths of a second, dB under its loudest.
fn levels(x: &[f32], w: usize) -> Vec<f32> {
    let e: Vec<f32> = x.chunks(w).map(|c| crate::dsp::db((c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt().max(1e-9))).collect();
    let most = e.iter().fold(-200.0f32, |a, b| a.max(*b));
    e.into_iter().map(|l| l - most).collect()
}
fn once(x: &mut Vec<f32>, rate: f32, found: &mut Found) {
    let w = (rate * 0.01) as usize;
    let e = levels(x, w);
    let (Some(first), Some(last)) = (e.iter().position(|l| *l > BEGINS), e.iter().rposition(|l| *l > OVER)) else { return };
    let from = (first * w).saturating_sub((rate * 0.003) as usize);
    x.truncate(((last + 1) * w).min(x.len()));
    x.drain(..from);
    found.silent = from as f32 / rate;
    let n = x.len();
    // Its end: the louder it was as it was cut, the longer it fades.
    let ends = e[last.saturating_sub(4)..=last].iter().sum::<f32>() / 5.0f32.min(last as f32 + 1.0);
    found.fades = (0.02 + 0.33 * crate::dsp::smooth(-45.0, -15.0, ends)).min(0.25 * n as f32 / rate);
    let (into, out) = ((rate * 0.002) as usize, (found.fades * rate) as usize);
    for k in 0..into.min(n) {
        x[k] *= k as f32 / into as f32;
    }
    for k in 0..out.min(n) {
        let t = k as f32 / out as f32;
        x[n - 1 - k] *= t * t * (3.0 - 2.0 * t);
    }
}
fn round(x: &mut Vec<f32>, rate: f32, over: f32, found: &mut Found) {
    let w = (rate * 0.01) as usize;
    // (What an mp3 puts before and after it.)
    let e = levels(x, w);
    let (Some(first), Some(last)) = (e.iter().position(|l| *l > -30.0), e.iter().rposition(|l| *l > -60.0)) else { return };
    let keep = if over > 0.1 { [first, last] } else { [0, if e.last().is_some_and(|l| *l < -90.0) && last + 6 > e.len() { last } else { e.len() - 1 }] };
    x.truncate(((keep[1] + 1) * w).min(x.len()));
    x.drain(..keep[0] * w);
    found.silent = (keep[0] * w) as f32 / rate;
    let n = x.len();
    let f = ((over * rate) as usize).min(n / 4);
    // (Its end over its beginning, their powers kept: they are nothing alike.)
    for k in 0..f {
        let t = (k as f32 + 0.5) / f as f32 * std::f32::consts::FRAC_PI_2;
        x[k] = x[k] * t.sin() + x[n - f + k] * t.cos();
    }
    x.truncate(n - f);
    found.fades = over;
}

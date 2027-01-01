use std::collections::VecDeque;
use web_time::Instant;

use draw::scene::Scene;
use draw::smooth::Edges;
use draw::times::Times;

use crate::card::Card;

/// What is told in the place of frame figures where they would be wrong.
pub const NOT: &str = "not a timing, so no frame figures: ask for the turn with --timing";

/// Whether frame figures may be told: not in an ordinary turn at the computer, whose other jobs make them wrong (scripts/turn.mjs says which it is; the
/// owner, 2026-12-26: "you reserve a timing slot instead of trying to run it alongside other sessions"). In no turn, as in the owner's own game, they are.
pub fn counts() -> bool {
    in_turn(std::env::var("STARGATE_TIMING").ok().as_deref())
}
/// Whether it runs in a timing: what loads is timed there too.
pub fn timing() -> bool {
    std::env::var("STARGATE_TIMING").is_ok_and(|t| t == "1")
}
fn in_turn(told: Option<&str>) -> bool {
    told != Some("0")
}

/// Each pass's time over some frames, and the frames' own.
pub struct Timed {
    pub passes: Vec<(&'static str, Vec<f64>)>,
    pub frames: f64,
}

fn median(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

impl Timed {
    /// Each pass's middle time, ms, and the frames', as JSON.
    pub fn written(&self) -> String {
        let passes: serde_json::Map<String, serde_json::Value> = self.passes.iter().map(|(name, t)| (name.to_string(), median(t).into())).collect();
        serde_json::json!({ "passes": passes, "frames": self.frames }).to_string()
    }
    pub fn told(&self) -> String {
        if !counts() {
            return NOT.into();
        }
        let of = |sky: bool| -> Vec<f64> {
            let all: Vec<_> = self.passes.iter().filter(|(n, _)| (*n == "sky") == sky).collect();
            (0..all.iter().map(|(_, t)| t.len()).min().unwrap_or(0)).map(|k| all.iter().map(|(_, t)| t[k]).sum()).collect()
        };
        let each: String = self.passes.iter().map(|(name, t)| format!("\n  {name:<9} {:.2} ms", median(t))).collect();
        format!("land {:.2} ms, sky {:.2} ms, {:.0} frames a second with nothing to wait for{each}", median(&of(false)), median(&of(true)), self.frames)
    }
}

/// So many frames one after another, with nothing to wait for, after some to warm up.
pub fn timed(card: &Card, scene: &mut Scene, n: usize) -> Result<Timed, String> {
    const WARM: usize = 60;
    let mut times = Times::new(&card.device, &card.queue).ok_or("this card tells no time")?;
    let mut passes: Vec<(&'static str, Vec<f64>)> = Vec::new();
    let mut started = Instant::now();
    let mut away = VecDeque::new();
    let all = || card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string());
    for k in 0..n + WARM {
        if k == WARM {
            all()?;
            started = Instant::now();
        }
        let mut encoder = card.device.create_command_encoder(&Default::default());
        // (The sea's waves are made each frame, as in play.)
        scene.waves_again();
        scene.draw(&card.queue, &mut encoder, None, Some(&mut times));
        let sent = card.queue.send(encoder.finish());
        // (Seen by who asked to, once, long before the first frame that counts.)
        if k == 1 {
            crate::shown::stands(card, scene);
        }
        let before = times.read;
        times.sent();
        if times.read > before && k > WARM {
            for (i, (name, ms)) in times.last.iter().enumerate() {
                if passes.len() <= i {
                    passes.push((name, Vec::new()));
                }
                passes[i].1.push(*ms);
            }
        }
        // (Two frames on their way at most, as a window has: the card never waits for us, nor we for long.)
        away.push_back(sent);
        if away.len() > 2 {
            card.device.poll(wgpu::PollType::Wait { submission_index: away.pop_front().flatten(), timeout: None }).map_err(|e| e.to_string())?;
        }
    }
    all()?;
    Ok(Timed { passes, frames: n as f64 / started.elapsed().as_secs_f64() })
}

/// The view as it was last drawn, read back: a frame of a flight, as the eye had it, with all that has pictures of its own in it (the jumper, a world beside).
pub fn seen(card: &Card, scene: &Scene) -> Result<Vec<u8>, String> {
    draw::pictures::read(&card.device, &card.queue, scene.picture())
}

/// How many frames a still picture is drawn over, its edges smoothed over several; three times as many where it is drawn at fewer points than it has.
pub const SETTLES: usize = 48;

/// The view drawn and read back: four bytes a pixel, its lowest row first, as the game's own are written out.
pub fn picture(card: &Card, scene: &mut Scene) -> Result<Vec<u8>, String> {
    // (As many frames as its edges are smoothed over, and some: each is seen a hair aside from the last.)
    let fewer = scene.drawn_size() != scene.size();
    for _ in 1..if scene.smoothing().edges == Edges::Frames { SETTLES * if fewer { 3 } else { 1 } } else { 1 } {
        drawn(card, scene)?;
    }
    next(card, scene)
}
/// The frame after the last, read back as `picture`'s.
pub fn next(card: &Card, scene: &mut Scene) -> Result<Vec<u8>, String> {
    drawn(card, scene)?;
    draw::pictures::read(&card.device, &card.queue, scene.picture())
}
fn drawn(card: &Card, scene: &mut Scene) -> Result<(), String> {
    let mut encoder = card.device.create_command_encoder(&Default::default());
    if !scene.draw(&card.queue, &mut encoder, None, None) {
        return Err("a program is missing".into());
    }
    card.queue.send(encoder.finish());
    crate::shown::frame(card, scene);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_turn_tells_no_frame_figures() {
        assert_eq!([Some("0"), Some("1"), None].map(in_turn), [false, true, true]);
        let told = Timed { passes: Vec::new(), frames: 61.0 }.told();
        assert_eq!(told.contains("61 frames a second"), counts());
        assert_eq!(told == NOT, !counts());
    }
}

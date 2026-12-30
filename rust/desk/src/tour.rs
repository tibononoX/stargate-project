//! A flight over a world without a window: from its ground to space and down again elsewhere, sixty frames a second of it, each timed; some seen.
use web_time::Instant;

use base::jobs::Pool;
use draw::scene::Scene;
use draw::writes::Writes;
use world::moment::{At, Chart};

use crate::bench;
use crate::card::Card;
use crate::flown::{Flown, Hands};

const BEAT: f64 = 1.0 / 60.0;

/// Level over the land from where it stands, northward, so high over the ground under it (m) and so fast (m/s), for so many seconds: how long the card
/// takes a beat there, first standing still, then flying; and the tiles of the near ground's rings painted meanwhile, which no timing of a still view has.
pub fn level(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, [seconds, high, fast]: [f64; 3]) -> Result<String, String> {
    let r = f.over.radius();
    let flat = Chart::default().flat(f.at.up, r);
    crate::shown::stands(card, scene);
    let mut ground = f.over.under.high;
    let mut said = String::new();
    for (name, fast, beats) in [("still", 0.0, 240), ("flying", fast, (seconds / BEAT) as usize)] {
        let (mut took, painted) = (Vec::with_capacity(beats), scene.tiles_painted());
        for k in 0..beats {
            let from = Instant::now();
            f.at = At::on_chart(&Chart::default(), [flat[0], flat[1] - fast * BEAT * k as f64], ground + high, 0.0, 0.35, r);
            f.over.follow(&mut f.at);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            if f.beat(card, pool, scene, &mut encoder, BEAT)? {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            let sent = Instant::now();
            card.queue.send(encoder.finish());
            f.sent(scene);
            card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            took.push(sent.elapsed().as_secs_f64() * 1000.0);
            crate::shown::frame(card, scene);
            ground = f.over.under.high;
            std::thread::sleep(std::time::Duration::from_secs_f64((BEAT - from.elapsed().as_secs_f64()).max(0.0)));
        }
        // (Standing still, its first half is what comes in there as one gets so high.)
        let half = if fast > 0.0 { 0 } else { beats / 2 };
        let mut took = took.split_off(half);
        took.sort_by(f64::total_cmp);
        let at = |share: f64| took[((took.len() - 1) as f64 * share) as usize];
        said += &format!(
            "{name}, {high:.0} m up at {fast:.0} m/s: {:.2} ms a beat on the card, 90 % under {:.2}, 99 % {:.2}; {} tiles painted in {beats} beats\n",
            at(0.5),
            at(0.9),
            at(0.99),
            scene.tiles_painted() - painted
        );
    }
    Ok(said)
}

/// So many seconds of it. `seen`: where so many pictures of it go, by their number.
pub fn flown(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, seconds: f64, seen: Option<(&str, usize)>) -> Result<String, String> {
    let beats = (seconds / BEAT) as usize;
    let each = seen.map_or(usize::MAX, |(_, n)| (beats / n.max(1)).max(1));
    let (mut took, mut waits, mut most) = (Vec::with_capacity(beats), 0usize, 0usize);
    crate::shown::stands(card, scene);
    for k in 0..beats {
        let t = k as f64 / beats as f64;
        // (Up for its first half, ahead at first and then level, then down again looking down.)
        let hands = Hands { go: [0.0, if t < 0.5 { 1.0 } else { -0.9 }, 1.0], fast: 1.0 };
        let from = Instant::now();
        f.go(&hands, 0.75, BEAT);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let there = f.beat(card, pool, scene, &mut encoder, BEAT)?;
        if there {
            scene.draw(&card.queue, &mut encoder, None, None);
        }
        took.push(from.elapsed().as_secs_f64() * 1000.0);
        card.queue.send(encoder.finish());
        f.sent(scene);
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        if there {
            crate::shown::frame(card, scene);
        }
        let left = f.over.land.waiting();
        (waits, most) = (waits + usize::from(left > 0), most.max(left));
        std::thread::sleep(std::time::Duration::from_secs_f64((BEAT - from.elapsed().as_secs_f64()).max(0.0)));
        if let Some((to, _)) = seen.filter(|_| k % each == each / 2) {
            let name = format!("{to}-{}.rgba", k / each);
            std::fs::write(&name, bench::seen(card, scene)?).map_err(|e| format!("{name}: {e}"))?;
            println!("{name}: {:.1} km up, {left} pieces waiting", f.high() / 1000.0);
        }
    }
    let waited = format!("pieces waited for in {waits} of them, {most} at most");
    if !bench::counts() {
        return Ok(format!("{beats} beats, {waited}; {}", bench::NOT));
    }
    took.sort_by(f64::total_cmp);
    let at = |share: f64| took[((took.len() - 1) as f64 * share) as usize];
    Ok(format!("{beats} beats on the processor: {:.2} ms, 99 % under {:.2}, the longest {:.2}; {waited}", at(0.5), at(0.99), at(1.0)))
}

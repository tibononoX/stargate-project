//! A flight over a world without a window: from its ground to space and down again elsewhere, sixty frames a second of it, each timed; some seen.
use std::time::Instant;

use base::jobs::Pool;
use draw::scene::Scene;

use crate::bench;
use crate::card::Card;
use crate::flown::{Flown, Hands};

const BEAT: f64 = 1.0 / 60.0;

/// So many seconds of it. `seen`: where so many pictures of it go, by their number.
pub fn flown(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, seconds: f64, seen: Option<(&str, usize)>) -> Result<String, String> {
    let beats = (seconds / BEAT) as usize;
    let each = seen.map_or(usize::MAX, |(_, n)| (beats / n.max(1)).max(1));
    let (mut took, mut waits, mut most) = (Vec::with_capacity(beats), 0usize, 0usize);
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
        card.queue.submit([encoder.finish()]);
        scene.sent(&mut f.over.back);
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let left = f.over.land.waiting();
        (waits, most) = (waits + usize::from(left > 0), most.max(left));
        std::thread::sleep(std::time::Duration::from_secs_f64((BEAT - from.elapsed().as_secs_f64()).max(0.0)));
        if let Some((to, _)) = seen.filter(|_| k % each == each / 2) {
            let name = format!("{to}-{}.rgba", k / each);
            std::fs::write(&name, bench::seen(card, scene)?).map_err(|e| format!("{name}: {e}"))?;
            println!("{name}: {:.1} km up, {left} pieces waiting", f.high() / 1000.0);
        }
    }
    took.sort_by(f64::total_cmp);
    let at = |share: f64| took[((took.len() - 1) as f64 * share) as usize];
    Ok(format!("{beats} beats on the processor: {:.2} ms, 99 % under {:.2}, the longest {:.2}; pieces waited for in {waits} of them, {most} at most", at(0.5), at(0.99), at(1.0)))
}

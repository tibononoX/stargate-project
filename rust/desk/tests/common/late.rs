//! What a busy computer has late, waited for by the clock: another world beside one's own, its land, its ball.
#![allow(dead_code)]
use desk::flown::Flown;

/// While another world is being made, a beat as long as the player's: the flight, run faster, would be there before its programs, which take what
/// they take (ticket 34: some seconds on a first start). So too, for two minutes in all (`left`, s), while it is made and its land is not laid in yet: its
/// squares are jobs of the pool's, which a busy computer has late (ticket 224: the moon was come to before its land).
pub fn in_its_time(f: &Flown, began: std::time::Instant, left: &mut f64) {
    let waits = *left > 0.0 && f.others.gone == 0 && f.scenes_beside().next().is_some() && !f.drawn_beside();
    if f.others.making() || waits {
        let rest = std::time::Duration::from_secs_f64(8.0 / 120.0).saturating_sub(began.elapsed());
        std::thread::sleep(rest);
        *left -= rest.as_secs_f64();
    }
}

/// Whether another world is being made still, for an eye that waits there: its beats go on, its world's clock does not. All its programs made anew after a shader's change
/// take some minutes on a busy computer: cut short by the test's end, none of them was ever kept, and it failed again each time (2026-12-27).
pub fn made_yet(f: &Flown, from: std::time::Instant) -> bool {
    let makes = f.others.making() && from.elapsed().as_secs() < 600;
    if makes {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    makes
}

/// Whether the ball of the planet left has had its time: the jobs that make it ready take theirs whatever the frames take, so that past the frames that are enough on a computer left alone, it is
/// by the clock, from when it was turned away from.
/// Looked at till its ball's ground is there, which is asked for in view alone: a busy computer had it turned away from before, for ever.
pub fn is_late(f: &Flown, after: &mut usize, turned: &mut std::time::Instant) -> bool {
    if *after < 960 || f.balls_there() || turned.elapsed().as_secs() > 120 {
        *after += 1;
    } else {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let after = *after;
    if after < 960 {
        *turned = std::time::Instant::now();
    } else if after > 4800 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    after > 4800 && turned.elapsed() > std::time::Duration::from_secs(120)
}

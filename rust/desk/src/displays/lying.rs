//! How the land in small under the flying jumper is held and how the jumper lies over it (rust/docs/systems/the-jumpers-hud-displays.md; `under.rs`): seen along its
//! nose, to a scale that holds still, the jumper turned as the true one is.
use sim::ship::Body;
use sim::views::ways_in;

use super::hand::P2;
use super::small::{M4, V3, turns};

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// The level way it is seen along: after its nose, a hair late, so that it is seen to turn; as it was while its nose is all but straight up or down. None: not known yet.
pub fn headed(was: V3, up: V3, nose: V3, dt: f64) -> Option<V3> {
    let flat = |v: V3| {
        let k = dot(v, up);
        let f: V3 = core::array::from_fn(|i| v[i] - k * up[i]);
        let l = dot(f, f).sqrt();
        (l > 0.12).then(|| f.map(|c| c / l))
    };
    match (flat(was), flat(nose)) {
        (Some(w), Some(n)) if dot(w, n) > -0.9 => {
            let k = 1.0 - (-dt / 0.08).exp();
            flat(core::array::from_fn(|i| w[i] + (n[i] - w[i]) * k))
        }
        (w, n) => n.or(w),
    }
}
/// The scale of the land shown, held still: the height it stands on, how much is told from there, how much its colours tell, m. Kept while the land from `low` to
/// `top` and the jumper, so `high`, are well in it; else the next of a few steps. (It followed the lowest and the highest in sight till 2026-12-26: the land heaved.)
pub fn steady(was: Option<V3>, [low, top]: P2, high: f64, least: f64) -> V3 {
    let step = |now: Option<f64>, need: f64| match now {
        Some(n) if need <= n && need > 0.25 * n => n,
        _ => 500.0 * 1.5f64.powf((1.15 * need / 500.0).max(1.0).log(1.5).ceil()),
    };
    let about = was.map_or(top - low, |w| w[1]);
    let base = was.map(|w| w[0]).filter(|b| low >= *b && low < b + 0.2 * about).unwrap_or(low - 0.06 * about);
    let deep = step(was.map(|w| w[1]), (top - base + 100.0).max(high - base).max(least));
    [base, deep, step(was.map(|w| w[2]), (top - base).max(400.0))]
}
/// How the jumper stands over the land shown: turned so far to the right of the way it is seen along, rolled (right down), its nose up; from its own frame.
pub fn stood([yaw, roll, pitch]: V3) -> M4 {
    turns::all([turns::y(core::f64::consts::PI - yaw), turns::x(-pitch), turns::z(roll)])
}
/// Its roll all the way round, over on its back too (`lies` tells how far from level alone).
pub fn rolled(b: &Body) -> f64 {
    let [port, up, _] = ways_in(b.q);
    port[1].atan2(up[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its land's scale holds still while it goes over hills, and what is shown is always in it; it changes once where the land does.
    #[test]
    fn its_scale_holds_still() {
        let (mut held, mut changes) = (None, 0);
        for i in 0..2_000 {
            let x = f64::from(i) * 0.02;
            let (low, top) = (200.0 + 80.0 * x.sin(), 900.0 + 300.0 * (1.3 * x).sin());
            let now = steady(held, [low, top], 2_000.0, 1_700.0);
            assert!(now[0] <= low && now[0] + now[1] >= top.max(2_000.0), "{now:?} for {low} {top}");
            changes += usize::from(held.is_some_and(|h| h != now));
            held = Some(now);
        }
        assert!(changes <= 2, "{changes}");
        let high = steady(held, [200.0, 900.0], 40_000.0, 1_700.0);
        assert!(high[1] >= 39_000.0 && steady(Some(high), [200.0, 900.0], 2_000.0, 1_700.0)[1] < 5_000.0);
    }
    /// The little jumper lies as the true one does: its nose to the right is to the right, up is up; its right wing down is down. It is seen along its nose, the short way
    /// round, and as it was while it points straight up.
    #[test]
    fn it_lies_as_it_flies() {
        let to = |m: &M4, p: V3| [0, 1, 2].map(|k| m[k] * p[0] + m[4 + k] * p[1] + m[8 + k] * p[2]);
        let (nose, port) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
        assert!(near(to(&stood([0.0; 3]), nose), [0.0, 0.0, -1.0]) && near(to(&stood([0.0; 3]), port), [-1.0, 0.0, 0.0]));
        let right = to(&stood([0.5, 0.0, 0.0]), nose);
        assert!(right[0] > 0.4 && right[2] < -0.8, "{right:?}");
        assert!(to(&stood([0.0, 0.0, 0.5]), nose)[1] > 0.4);
        assert!(to(&stood([0.0, 0.5, 0.0]), port)[1] > 0.4, "its left up");
        // (Yawed and pitched, a roll goes about its own nose.)
        assert!(near(to(&stood([0.7, 1.2, 0.6]), nose), to(&stood([0.7, 0.0, 0.6]), nose)));
        let up = [0.0, 1.0, 0.0];
        let mut h = headed([0.0; 3], up, [0.0, 0.2, -1.0], 0.01).expect("known");
        assert!(near(h, [0.0, 0.0, -1.0]));
        for _ in 0..100 {
            h = headed(h, up, [1.0, 0.0, -0.1], 0.01).expect("known");
        }
        assert!(h[0] > 0.99);
        assert!(near(headed(h, up, [0.02, 1.0, 0.05], 0.01).expect("known"), h), "straight up");
        assert!(headed([0.0; 3], up, up, 0.01).is_none());
    }
}

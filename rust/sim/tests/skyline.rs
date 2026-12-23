//! What hills and thick woods hide of what is behind them (`sim::skyline`): never what can be seen, most of what cannot. Today's `web/test/skyline.test.ts`.
use sim::skyline::Skyline;
use std::f64::consts::PI;

fn one(n: i64) -> f64 {
    let mut h = ((n as i32) ^ 0x9e37_79b9_u32 as i32).wrapping_mul(0x85eb_ca6b_u32 as i32);
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(0xc2b2_ae35_u32 as i32);
    f64::from((h ^ ((h as u32) >> 16) as i32) as u32) / 2f64.powi(32)
}

#[test]
fn hides_what_is_wholly_behind_a_hill_not_what_stands_over_it_beside_it_or_before_it() {
    let mut s = Skyline::default();
    assert!(!s.hides(2000.0, 0.0, 250.0, 10.0));
    s.stands(1000.0, 0.0, 180.0, 60.0);
    assert!(s.hides(4000.0, 0.0, 100.0, 60.0));
    // (Over it: 60 m at 820 m is 290 m at 4 km.)
    assert!(!s.hides(4000.0, 0.0, 100.0, 400.0));
    assert!(!s.hides(0.0, 4000.0, 100.0, 60.0));
    assert!(!s.hides(4000.0, 900.0, 250.0, 60.0));
    // (Round the eye, all ways: over the turn's end too.)
    let mut a = 0.0;
    while a < 2.0 * PI {
        s.clear();
        let (c, n) = (a.cos(), a.sin());
        assert!(!s.hides(4000.0 * c, 4000.0 * n, 100.0, 60.0));
        s.stands(1000.0 * c, 1000.0 * n, 180.0, 60.0);
        assert!(s.hides(4000.0 * c, 4000.0 * n, 100.0, 60.0), "{a:.1}");
        assert!(s.behind(4000.0 * c, 4000.0 * n, 100.0, 60.0), "{a:.1}");
        assert!(!s.hides(-4000.0 * c, -4000.0 * n, 100.0, 60.0));
        a += 0.1;
    }
}

#[test]
fn looks_down_into_a_valley_as_far_as_its_edge_lets_it() {
    let mut s = Skyline::default();
    // (From 50 m over a plateau: what lies deep behind its edge is hidden, the far side of the valley is not.)
    s.stands(800.0, 0.0, 180.0, -50.0);
    assert!(s.hides(1300.0, 0.0, 100.0, -200.0));
    assert!(!s.hides(3000.0, 0.0, 100.0, -50.0));
}

/// Over any land, every way to what it hides goes under what is nearer.
#[test]
fn never_hides_what_can_be_seen() {
    let mut hidden = 0;
    for world in 0..40i64 {
        let at = |i: i64, j: i64, k: i64| one(world * 7919 + (i + 50) * 104_729 + (j + 50) * 1_299_709 + k * 15_485_863);
        // (Tiles of 360 m side by side round the eye, each its ground so high at its lowest, its trees' tops so high at their highest.)
        let mut tiles = Vec::new();
        for i in -12..=12i64 {
            for j in -12..=12i64 {
                if i == 0 && j == 0 {
                    continue;
                }
                let low = 160.0 * (at(i, j, 1) - 0.6);
                let (x, z) = ((i * 360) as f64, (j * 360) as f64);
                tiles.push((x, z, low, low + 16.0 + 60.0 * at(i, j, 2), x.hypot(z)));
            }
        }
        tiles.sort_by(|a, b| a.4.total_cmp(&b.4));
        let mut s = Skyline::default();
        for (n, &(tx, tz, low, top, _)) in tiles.iter().enumerate() {
            if s.hides(tx, tz, 255.0, top) {
                hidden += 1;
                // (Its highest and nearest corners: each way to them from the eye, under the ground of a nearer tile somewhere along it.)
                for (u, v) in [(0.0, 0.0), (180.0, 180.0), (-180.0, 180.0), (180.0, -180.0), (-180.0, -180.0)] {
                    let (x, z) = (tx + u, tz + v);
                    let off = x.hypot(z);
                    let under = tiles[..n].iter().any(|o| {
                        let mut d = 5.0;
                        while d < off {
                            if ((x * d) / off - o.0).abs() <= 180.0 && ((z * d) / off - o.1).abs() <= 180.0 && (top * d) / off < o.2 {
                                return true;
                            }
                            d += 20.0;
                        }
                        false
                    });
                    assert!(under, "{world}: {tx}, {tz}");
                }
            }
            s.stands(tx, tz, 180.0, low);
        }
    }
    assert!(hidden > 3000, "{hidden} hidden");
}

#[test]
fn asked_once_all_is_in_hides_what_is_behind_a_wood_never_what_stands_before_it() {
    let mut s = Skyline::default();
    s.stands(300.0, 0.0, 32.0, 6.0);
    s.stands(2000.0, 0.0, 200.0, 200.0);
    // (Before the near wood, however low: the far hill's steepness is not its.)
    assert!(!s.behind(150.0, 0.0, 2.0, -1.5));
    // (Between the two: under the near wood's top.)
    assert!(s.behind(800.0, 0.0, 2.0, -1.0));
    assert!(!s.behind(800.0, 0.0, 2.0, 40.0));
    // (Beyond the hill, under it.)
    assert!(s.behind(3000.0, 0.0, 10.0, 250.0));
    assert!(!s.behind(150.0, 300.0, 2.0, -1.5));
}

/// Asked once all is in, it never hides what the walk from the nearest would show.
#[test]
fn asked_once_all_is_in_never_hides_what_the_walk_would_show() {
    for run in 0..40i64 {
        let mut stands: Vec<(f64, f64, f64, f64, f64)> = (0..60)
            .map(|i| {
                let (a, off) = (one(run * 1000 + i) * 2.0 * PI, 100.0 + one(run * 1000 + i + 500) * 3000.0);
                (off * a.cos(), off * a.sin(), 32.0, one(run * 1000 + i + 900) * 80.0 - 20.0, off)
            })
            .collect();
        stands.sort_by(|p, q| p.4.total_cmp(&q.4));
        let mut all = Skyline::default();
        for p in &stands {
            all.stands(p.0, p.1, p.2, p.3);
        }
        for q in 0..200 {
            let (a, off, top) = (one(run * 7000 + q) * 2.0 * PI, 50.0 + one(run * 7000 + q + 300) * 3500.0, one(run * 7000 + q + 600) * 100.0 - 30.0);
            let (x, z) = (off * a.cos(), off * a.sin());
            if !all.behind(x, z, 3.0, top) {
                continue;
            }
            let mut walk = Skyline::default();
            for p in stands.iter().filter(|p| p.4 + p.2 <= off - 3.0) {
                walk.stands(p.0, p.1, p.2, p.3);
            }
            assert!(walk.hides(x, z, 3.0, top), "{run}: {x}, {z}");
        }
    }
}

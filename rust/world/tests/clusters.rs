//! Where stones gather (world/rules/clusters.wgsl; docs/rust-plan/20-the-ground/13-small-stones.md), asked of the rule alone: no world is made.
use base::bytemuck::Zeroable;
use base::num::{F8, M8, V3, V4};
use world::clusters::{eight, one};
use world::given::Frame;

/// The most there can be of the small ones and of the large, of their mean (`GROUP_PEAK_`).
const PEAK: [f32; 2] = [6.136, 13.414];

/// Whole on the mean, or gathering stones would make more of them or fewer; in groups, over half of the ground having hardly any; never more than the rule
/// says; the large ones nearer the middles; of the large that gather, nine in ten are brought nearer by the way to their group's middle, and hardly any out of it.
#[test]
fn stones_gather_and_are_as_many() {
    let frame = Box::new(Frame::zeroed());
    let mut rule = one::State::new(&frame);
    let up = V3::new(0.0, 1.0, 0.0);
    let (mut sum, mut most, mut bare, mut n) = ([0f64; 2], [0f32; 2], 0usize, 0usize);
    // (How near a middle the small and the large lie, as many as they are; the places in a group; the large ones that gather, as many as they are: all, brought
    // nearer by the step to the middle, brought out of any group.)
    let (mut near, mut groups, mut moved) = ([0f64; 2], 0usize, [0f64; 3]);
    for i in 0..500 {
        for j in 0..500 {
            let at = V3::new(1.93 * i as f32, 0.0, 1.93 * j as f32);
            let a: V4<f32> = rule.gathersAt(at, up);
            for (k, many) in [a.x, a.y].into_iter().enumerate() {
                sum[k] += f64::from(many);
                near[k] += f64::from(many * a.z);
                most[k] = most[k].max(many);
            }
            bare += usize::from(a.x < 0.3);
            groups += usize::from(a.z > 0.0);
            assert!(a.w < 7.0, "a middle {} m off", a.w);
            n += 1;
            let gathers = f64::from(a.y) - 0.08;
            if gathers > 1e-3 {
                let g = rule.gathered_(at);
                let there = rule.gathersAt(V3::new(at.x + g.mid.x, 0.0, at.z + g.mid.z), up);
                for (k, yes) in [true, there.z >= a.z, there.z == 0.0].into_iter().enumerate() {
                    moved[k] += if yes { gathers } else { 0.0 };
                }
            }
        }
    }
    let mean = sum.map(|s| s / n as f64);
    println!("mean {mean:?}, most {most:?}, bare {:.2}, in a group {:.2}, brought nearer {:.3}, out {:.4}", bare as f64 / n as f64, groups as f64 / n as f64, moved[1] / moved[0], moved[2] / moved[0]);
    assert!((mean[0] - 1.0).abs() < 0.03 && (mean[1] - 1.0).abs() < 0.05, "as many as the law has: {mean:?}");
    assert!((0..2).all(|k| most[k] <= PEAK[k] && most[k] > 0.8 * PEAK[k]), "{most:?}");
    assert!(2 * bare > n && 5 * groups > n, "groups, and bare ground between");
    assert!(near[1] / sum[1] > 1.2 * near[0] / sum[0], "the large nearer the middles");
    assert!(moved[1] > 0.9 * moved[0] && moved[2] < 0.01 * moved[0], "its middle is that way");
}

/// Eight places at once are answered as each alone.
#[test]
fn eight_places_answer_as_one() {
    let frame = Box::new(Frame::zeroed());
    let (mut alone, mut all) = (one::State::new(&frame), eight::State::new(&frame));
    let at = |k: usize, i: usize| [3.1 * i as f32 + 0.7 * k as f32, 0.2 * k as f32, 11.3 * k as f32];
    for i in 0..400 {
        let lane = |c: usize| F8::of(core::array::from_fn(|k| at(k, i)[c]));
        let up = V3::new(F8::all(0.0), F8::all(1.0), F8::all(0.0));
        let together = all.gathersAt(M8::all(true), V3::new(lane(0), lane(1), lane(2)), up).x.array();
        for k in 0..8 {
            let [x, y, z] = at(k, i);
            let a = alone.gathersAt(V3::new(x, y, z), V3::new(0.0, 1.0, 0.0));
            assert_eq!(together[k].to_bits(), a.x.to_bits(), "{i}, {k}");
        }
    }
}

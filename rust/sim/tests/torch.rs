//! His flashlight and the jumper's headlight against today's (`web/src/tuner/camera/torch.ts`, its figures read by node from that file, 2026-12-22):
//! the block's numbers to the bit, the rest within the last bits of the sums the browser and `libm` work out apart.
use sim::aboard::lamps::HEADLAMP;
use sim::torch::{AIM, BeamMeter, Lit, TORCH, beam_of, beam_pool, eased_beam, light_at, numbers, torch_pool};

fn near(a: [f64; 3], b: [f64; 3], what: &str) {
    for k in 0..3 {
        assert!((a[k] - b[k]).abs() <= 1e-12 * b[k].abs().max(1e-300), "{what}: {a:?}, today's {b:?}");
    }
}

/// The block's numbers, his flashlight's and the headlight's, as today's gives them; the light the shaders work out from them in the beam's middle
/// and off to its side through what is thin.
#[test]
fn the_block_is_today_s() {
    let his = Lit { at: [1.5, 2.25, -3.0], to: [0.6, -0.48, -0.64], seen: 1.0, lamp: TORCH };
    let n = numbers(Some(&his), [1.0, 2.0, -2.0], 0.8);
    let today: [f64; 20] = [
        0.5,
        0.25,
        -1.0,
        1.0,
        0.6000000238418579,
        -0.47999998927116394,
        -0.6399999856948853,
        200.0,
        0.01604081317782402,
        0.015399180352687836,
        0.014436732046306133,
        0.0,
        0.882947564125061,
        0.9781476259231567,
        0.9848077297210693,
        0.9975640773773193,
        0.30000001192092896,
        0.0,
        0.0,
        0.0,
    ];
    assert_eq!(n.map(f64::from), today);
    let head = Lit { at: [3.0, 1.0, 5.0], to: [0.0, -0.2154, 0.9765], seen: 1.0, lamp: HEADLAMP };
    let today: [f64; 20] = [
        3.0,
        -1.0,
        5.0,
        2.0,
        0.0,
        -0.21539999544620514,
        0.9764999747276306,
        600.0,
        0.9398913979530334,
        0.892896831035614,
        0.8083065748214722,
        0.0,
        0.8660253882408142,
        0.9781476259231567,
        0.9902680516242981,
        0.9986295104026794,
        0.25,
        0.0,
        0.0,
        0.0,
    ];
    assert_eq!(numbers(Some(&head), [0.0, 2.0, 0.0], 2.5).map(f64::from), today);
    near(light_at(&n, [3.5, -2.15, -4.2], [-0.6, 0.48, 0.64], 0.0), [0.0006169543529932316, 0.0005922761674110707, 0.0005552589248579282], "in its beam");
    near(light_at(&n, [3.0, -2.0, -6.5], [0.0, 1.0, 0.0], 0.6), [4.9465019320837724e-05, 4.7486417628990674e-05, 4.451851796313742e-05], "a blade by it");
    // (Off, or not lit: all nought, nothing lit.)
    assert_eq!(numbers(None, [0.0; 3], 1.0), [0.0; 20]);
    assert_eq!(numbers(Some(&Lit { seen: 0.0, ..his }), [0.0; 3], 1.0), [0.0; 20]);
    assert_eq!(light_at(&[0.0; 20], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 0.0), [0.0; 3]);
}

/// Its beam through his eyes and from behind him, easing after where it is to go; his pool where its beam meets the view's middle; the headlight's
/// read all at once and ray by ray, eased, over sloping land.
#[test]
fn its_beam_and_its_pool_are_today_s() {
    near(beam_of([0.1, 1.4, 0.2], ([0.0, 1.6, 0.0], 0.7, 0.2), 1.1, true), [-0.630473877653621, -0.17937503678055483, -0.7552001627226926], "through his eyes");
    near(beam_of([0.1, 1.4, 0.2], ([0.0, 3.0, 4.0], 0.7, 0.2), 1.1, false), [0.8403008919971393, -0.3331347993100904, 0.42768635283047957], "from behind him");
    near(eased_beam(Some([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0], 1.0 / 60.0), [0.3049422736794767, 0.0, 0.9523708362414249], "eased a frame");
    assert_eq!(eased_beam(None, [1.0, 0.0, 0.0], 1.0 / 60.0), [1.0, 0.0, 0.0]);
    near(torch_pool(true, &TORCH, AIM), [0.00014216972878390203, 0.00013648293963254595, 0.00012795275590551182], "his pool");
    assert_eq!(torch_pool(false, &TORCH, AIM), [0.0; 3]);
    let ground = |x: f64, z: f64| 0.02 * x + 0.01 * z;
    let (at, to) = ([0.0, 30.0, 0.0], [0.0, -0.6, 0.8]);
    near(beam_pool(&HEADLAMP, at, to, ground), [0.00005771146130281922, 0.000054825888237678265, 0.00004963185672042453], "the headlight's pool");
    let mut m = BeamMeter::default();
    let mut pool = [0.0; 3];
    for _ in 0..20 {
        pool = m.pool(true, &HEADLAMP, (at, to), ground, 1.0 / 60.0);
    }
    near(pool, [0.000044665570200497035, 0.00004243229169047218, 0.00003841239037242744], "the headlight's pool, eased");
    assert_eq!(m.pool(false, &HEADLAMP, (at, to), ground, 1.0 / 60.0), [0.0; 3]);
}

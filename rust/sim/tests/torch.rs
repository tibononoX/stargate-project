//! His flashlight and the jumper's headlight against today's (`web/src/tuner/camera/torch.ts`, its figures read by node from that file, 2026-12-22):
//! the block's numbers to the bit, the rest within the last bits of the sums the browser and `libm` work out apart.
use sim::aboard::lamps::HEADLAMP;
use sim::torch::{AIM, BeamMeter, Lit, TORCH, beam_of, beam_pool, eased_beam, head_lands, in_its_beam, light_at, meets, nearer, numbers, settled, torch_pool};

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

/// Where its beam's middle meets the land: at his feet, a few metres off, no farther than `AIM`, with no jump as he raises it; and how bright it is there.
#[test]
fn its_beam_meets_the_land() {
    let at = [0.0, 1.4, 0.0];
    let (mut last, mut most) = (0.0, 0.0f64);
    for k in 0..=900 {
        let a = (90.0 - f64::from(k) / 10.0).to_radians();
        let far = meets(at, [0.0, -a.sin(), a.cos()], |_, _| 0.0);
        let true_ = if a > 1e-9 { (1.4 / a.sin()).min(AIM) } else { AIM };
        assert!((far - true_).abs() < 1e-6 * AIM, "{k}: {far}, not {true_}");
        most = most.max(far - last);
        last = far;
    }
    assert!(most < 1.5, "raised by a tenth of a degree, it went {most} m farther at once");
    assert_eq!(meets(at, [0.0, 1.0, 0.0], |_, _| 0.0), AIM, "at the sky");
    // (A trunk 2 m before him as he looks far, by night: told no more than some 5 times what the land is where its beam lands, 29 times as lit; by day as lit.)
    let told = |far: f64, share: f64| {
        let [z, by] = nearer(&TORCH, in_its_beam(&TORCH, AIM), share).map(f64::from);
        let lit = 1.0 / (far * far + TORCH.soft);
        lit * if by > 0.0 { (z / lit).min(1.0).powf(by) } else { 1.0 }
    };
    assert_eq!(nearer(&TORCH, 55.0, 1.0)[1], 0.0, "by day");
    let mut was = f64::MAX;
    for far in [0.5, 1.0, 2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 40.0] {
        let (night, day) = (told(far, 0.02), told(far, 1.0));
        assert!(night < was && night <= day && (far < AIM || (night / day - 1.0).abs() < 1e-6), "{far} m: {night}, {day} by day");
        was = night;
    }
    let ratio = told(2.0, 0.02) / told(AIM, 0.02);
    assert!(ratio > 4.0 && ratio < 6.0, "2 m before him, {ratio} times what the land is where it lands");
    let lux = in_its_beam(&TORCH, 3.0);
    assert!((lux - 800.0).abs() < 1.0, "3 m off: {lux} lux");
}

/// How bright the headlight is where it lands: parked, near what its middle lights a few metres off; from higher up, less; over nothing, none; the eye
/// settled to it at once as it is lit, then by degrees.
#[test]
fn the_headlight_lands() {
    let slope = 12.0f64.to_radians();
    let to = [0.0, -slope.sin(), slope.cos()];
    let read = |high: f64, land: f64| {
        let mut m = BeamMeter::default();
        for _ in 0..12 {
            m.pool(true, &HEADLAMP, ([0.0, high, 0.0], to), |_, _| land, 1.0 / 60.0);
        }
        m.lands()
    };
    let mut last = f64::MAX;
    for high in [1.0, 3.0, 10.0, 30.0] {
        let (lux, middle) = (read(high, 0.0), in_its_beam(&HEADLAMP, high / slope.sin()));
        println!("{high} m up: {lux:.1} lux, its middle's {middle:.1}");
        assert!(lux > 0.5 * middle && lux < 2.0 * middle && lux < last, "{high} m up: {lux}, its middle's {middle}");
        last = lux;
    }
    assert_eq!(read(5.0, -1e6), 0.0, "over nothing");
    let told = |high: f64, land: f64| head_lands(&HEADLAMP, read(high, land));
    assert_eq!([told(5.0, -1e6), told(1.0, 0.0)], [200.0, 25.0].map(|far| in_its_beam(&HEADLAMP, far)), "over nothing; parked");
    assert_eq!(told(10.0, 0.0), read(10.0, 0.0));
    // (Just lit, its nose up on level ground: read whole at once, though none of the first few rays meets the land.)
    let up = 0.4f64.to_radians();
    let up = ([0.0, 2.0, 0.0], [0.0, -up.sin(), up.cos()]);
    let (mut by_four, mut whole) = (BeamMeter::default(), BeamMeter::default());
    whole.just_lit(&HEADLAMP, up, |_, _| 0.0);
    by_four.pool(true, &HEADLAMP, up, |_, _| 0.0, 1.0 / 60.0);
    whole.pool(true, &HEADLAMP, up, |_, _| 0.0, 1.0 / 60.0);
    let at_once = whole.lands();
    for _ in 0..11 {
        by_four.pool(true, &HEADLAMP, up, |_, _| 0.0, 1.0 / 60.0);
    }
    println!("its nose up: {at_once:.0} lux at once, {:.0} by its rays one after the other", by_four.lands());
    assert!(at_once > 100.0 && (at_once / by_four.lands() - 1.0).abs() < 1e-9, "{at_once}, {}", by_four.lands());
    assert_eq!(settled(None, 40.0, 1.0 / 60.0), 40.0);
    let next = settled(Some(40.0), 4000.0, 1.0 / 60.0);
    assert!(next > 40.0 && next < 60.0 && (settled(Some(40.0), 4000.0, 9.0) - 4000.0).abs() < 1.0, "{next}");
}

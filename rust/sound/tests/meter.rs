//! The meter against the tones the rule's own makers check a meter by (EBU Tech 3341 and 3342): what each has to read.
use sound::ears::{Ears, HEADS, Layout};
use sound::meter::{Loud, Meter};
use sound::{BLOCK, RATE};

const TWO: Ears = Ears::Headphones(HEADS[1]);
/// A tone of 1 kHz, its peak at so many dBFS in each channel, for so many seconds, then the next.
fn tones(ears: Ears, parts: &[(&[f32], f32)]) -> Loud {
    let ch = ears.channels();
    let mut m = Meter::new(ears, RATE);
    let mut t = 0usize;
    for (db, seconds) in parts {
        let n = (seconds * RATE) as usize;
        let mut pcm = Vec::with_capacity(n * ch);
        for k in t..t + n {
            let s = (std::f64::consts::TAU * ((k % 48) as f64) / 48.0).sin() as f32;
            pcm.extend((0..ch).map(|c| s * 10f32.powf(db[c] / 20.0)));
        }
        pcm.chunks(BLOCK * ch).for_each(|b| m.hear(b));
        t += n;
    }
    m.all()
}
fn near(what: &str, is: f32, want: f32, by: f32) {
    assert!((is - want).abs() <= by, "{what}: {is:.2}, not {want}");
}

#[test]
fn a_known_tone_is_read_right_and_quiet_beside_it_does_not_count() {
    for level in [-23.0f32, -33.0] {
        let l = tones(TWO, &[(&[level; 2], 20.0)]);
        near("the whole", l.whole, level, 0.1);
        near("a moment", l.moment, level, 0.1);
        near("three seconds", l.short, level, 0.1);
        near("its peak", l.peak, level, 0.2);
    }
    near("quiet before and after", tones(TWO, &[(&[-36.0; 2], 10.0), (&[-23.0; 2], 60.0), (&[-36.0; 2], 10.0)]).whole, -23.0, 0.1);
    near("near silence too", tones(TWO, &[(&[-72.0; 2], 10.0), (&[-36.0; 2], 10.0), (&[-23.0; 2], 60.0), (&[-36.0; 2], 10.0), (&[-72.0; 2], 10.0)]).whole, -23.0, 0.1);
    near("two loudnesses", tones(TWO, &[(&[-26.0; 2], 20.0), (&[-20.0; 2], 20.1), (&[-26.0; 2], 20.0)]).whole, -23.0, 0.1);
    // (Left, right, ahead, the deep one, which does not count, and the two at one's sides, which count more.)
    near("five speakers", tones(Ears::Speakers(Layout::Five1), &[(&[-28.0, -28.0, -24.0, 0.0, -30.0, -30.0], 20.0)]).whole, -23.0, 0.1);
}

#[test]
fn how_far_quiet_stands_from_loud_is_read_right() {
    let two = |a: f32, b: f32| tones(TWO, &[(&[a; 2], 20.0), (&[b; 2], 20.0)]).range;
    near("ten", two(-20.0, -30.0), 10.0, 1.0);
    near("five", two(-20.0, -15.0), 5.0, 1.0);
    near("twenty", two(-40.0, -20.0), 20.0, 1.0);
    near("the faintest left out", tones(TWO, &[(&[-50.0; 2], 20.0), (&[-35.0; 2], 20.0), (&[-20.0; 2], 20.0), (&[-35.0; 2], 20.0), (&[-50.0; 2], 20.0)]).range, 15.0, 1.0);
}

/// A peak that falls between two samples is seen: a tone of so many samples a turn, begun at an angle.
#[test]
fn a_peak_between_two_samples_is_seen() {
    for (samples, degrees, high, want) in [(4.0, 0.0, 0.5, -6.0), (4.0, 45.0, 0.5, -6.0), (6.0, 60.0, 0.5, -6.0), (8.0, 67.5, 0.5, -6.0), (4.0, 45.0, 1.41, 3.0)] {
        let mut m = Meter::new(TWO, RATE);
        let pcm: Vec<f32> = (0..9600).flat_map(|k| [(std::f64::consts::TAU * (f64::from(k) / samples + degrees / 360.0)).sin() as f32 * high; 2]).collect();
        m.hear(&pcm);
        // (Its first step begins at once, with a click: the second is the tone alone.)
        let is = m.over(1, 2).peak;
        assert!(is > want - 0.4 && is < want + 0.2, "{samples} samples a turn, {degrees} degrees: {is:.2} dB, not {want}");
    }
}

#[test]
fn a_stretch_is_told_apart_from_the_rest_and_the_last_moment_by_itself() {
    let mut m = Meter::new(TWO, RATE);
    let tone = |db: f32| -> Vec<f32> { (0..480_000).flat_map(|k| [(std::f64::consts::TAU * f64::from(k % 48) / 48.0).sin() as f32 * 10f32.powf(db / 20.0); 2]).collect() };
    m.hear(&tone(-20.0));
    let at = m.steps();
    m.hear(&tone(-40.0));
    assert_eq!((at, m.steps()), (100, 200));
    near("the first", m.over(0, at).whole, -20.0, 0.1);
    near("the second", m.over(at + 1, m.steps()).whole, -40.0, 0.1);
    near("now", m.now().0, -40.0, 0.1);
    near("now, over three seconds", m.now().1, -40.0, 0.1);
}

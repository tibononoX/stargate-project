//! What the card is told of the event horizon: its ripples, its buffers' sizes.
#![allow(clippy::unwrap_used)]
use sim::horizon::told::{
    Room, Start, Surface, Way, disc, picture_size, waves_told,
};
use sim::horizon::{Wave, wave_uniforms};

fn bits(of: &[f32]) -> Vec<u32> {
    of.iter().map(|v| v.to_bits()).collect()
}

/// The ripples a shader is given, made without asking for memory, against the rule kept (`wave_uniforms`) and the size rule's steps.
#[test]
fn ripples_and_sizes() {
    let wave = |i: usize| Wave { x: i as f64 * 0.1, y: -0.2, at: 1000.0 + 700.0 * i as f64, strong: i.is_multiple_of(2).then_some(1.5) };
    for n in 0..9 {
        let waves: Vec<Wave> = (0..n).map(wave).collect();
        for now in [900.0, 1000.0, 2500.0, 4000.0, 4100.0, 6000.0, 20000.0] {
            assert_eq!(bits(&waves_told(None, &waves, now)), bits(&wave_uniforms(&waves, now)), "{n} ripples at {now}");
        }
    }
    assert_eq!([picture_size(100.0, 0), picture_size(128.0, 0), picture_size(129.0, 0), picture_size(5000.0, 256)], [256, 256, 384, 1536]);
    // (Smaller only once well under it.)
    assert_eq!([picture_size(300.0, 1024), picture_size(394.0, 1024), picture_size(130.0, 1024), picture_size(0.0, 1536)], [1024, 1024, 384, 256]);
    // (Nothing drawn where there is no event horizon.)
    let mut room = Room::new(Start { clock: 1.0, still: false, measure: true });
    let s = Surface {
        bent: [0.0; 3],
        swell: [0.0; 4],
        backwash: 0.0,
        waves: [0.0; 16],
        ripple: [0.0; 3],
        whirl: [0.0; 4],
        whirled: [0.0; 4],
        calm: [0.0; 2],
        params: sim::horizon::HORIZON_DEFAULTS,
    };
    disc(&mut room, &s, (0.0, 2.0), Way::Whole, &mut |_, _| panic!("drawn"));
}

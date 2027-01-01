//! His flashlight and the jumper's headlight in the program (`desk/src/torch.rs`): switched by their keys, their beam told every program of the
//! scene in the block `Torch_`, one at a time.

use crate::common::shared::on_3000;
use desk::flown::Flown;
use desk::start::From;
use sim::beat::{Asked, ENGINE, LIGHTS, TORCH};

/// Sat in the jumper by world 3000's gate at night: its lights key lights its headlight, its engine off: the scene's lamp, from its nose a
/// few metres before the eye, its beam ahead of it and a little down, 600 m long; there still as its engine comes on and goes off; out with its power, a few seconds after one is up; his flashlight then, 200 m long;
/// off again, nothing lit.
#[test]
fn the_headlight_and_the_flashlight() {
    let from = From { hour: Some(0.0), now: Some(0.0), ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let sat = Asked { walks: true, ..Asked::default() };
        f.step(&sat);
        f.sit();
        let mut frame = |f: &mut Flown, a: Asked| {
            f.step(&a);
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            *f.torch.told()
        };
        assert!(!f.head_lit(f.ship.as_ref().unwrap().id) && !f.ship.as_ref().unwrap().flying.ship.on);
        let n = frame(f, Asked { does: LIGHTS, ..sat });
        let b = f.ship.as_ref().unwrap().flying.ship;
        let ahead = forms::jumper::told::out_of_ship(&forms::jumper::told::Parked { at: [0.0; 3], turn: sim::ship::matrix_of(b.q) }, [0.0, 0.0, 1.0]);
        let (to, off) = ([n[4], n[5], n[6]].map(f64::from), f64::from(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt());
        assert!(f.head_lit(f.ship.as_ref().unwrap().id) && n[7] == 600.0 && n[8] > 0.0, "its headlight: {n:?}");
        assert!(off < 4.0 && (0..3).map(|k| to[k] * ahead[k]).sum::<f64>() > 0.95 && to[1] < 0.0, "its lens {off:.2} m from the eye, its beam {to:?}, ahead {ahead:?}");
        for on in [true, false] {
            frame(f, Asked { does: ENGINE, ..sat });
            assert!(f.head_lit(f.ship.as_ref().unwrap().id) && f.ship.as_ref().unwrap().flying.ship.on == on, "its engine on or off, its headlight as it was");
        }
        f.seated = false;
        for _ in 0..600 {
            f.step(&sat);
        }
        let n = frame(f, sat);
        assert!(!f.power.on && !f.head_lit(f.ship.as_ref().unwrap().id) && n == [0.0; 20], "out with its power: {n:?}");
        let n = frame(f, Asked { does: TORCH, ..sat });
        assert!(n[7] == 200.0 && n[8] > 0.0, "his flashlight: {n:?}");
        let n = frame(f, Asked { does: TORCH, ..sat });
        assert_eq!(n, [0.0; 20], "off");
    });
}

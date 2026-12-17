mod common;

use base::jobs::Pool;
use common::{PLAIN, card, scene};
use desk::{bench, open};
use packet::Packet;

/// The card lost on purpose, another asked for, all made again on it: the same picture, from where the eye had gone.
#[test]
fn a_lost_card_is_met() {
    let pool = Pool::for_this_computer();
    for a in [true, false].into_iter().filter_map(card) {
        let mut s = scene(&a, &pool);
        let mut eye = s.first_eye();
        draw::eye::go(&mut eye, 20.0, 5.0, 30.0);
        s.look(&a.queue, &Packet { eye });
        let before = bench::picture(&a, &mut s).expect("a picture");
        assert!(before.iter().any(|v| *v > 0), "nothing is drawn");
        a.lose();
        assert!(a.lost());
        let b = card(a.name.contains("Vulkan")).expect("the card again");
        let mut s = s.again(&b.device, &b.queue, &pool, PLAIN).expect("all made again");
        open::waited(&mut s).expect("its programs");
        assert!(bench::picture(&b, &mut s).expect("a picture") == before, "another picture by {}", b.name);
    }
}

//! A stick, a throttle, as a page reads them (docs/systems/the-page.md): by the browser's gamepads, or whole, from what they say of themselves and send.
//! (The owner, 2026-12-24: "you'll need to let the browser use other peripherals like my virpil"; before, 2026-12-14: "Make sure the controllers can support
//! more than the standard 32 buttons (some buttons on my virpil throttle don't work)".)
use desk::pads::whole::{Item, Layout, browsers};
use desk::pads::{HAT, Held};

const BUTTON: u32 = 0x0009_0000;
const DESKTOP: u32 = 0x0001_0000;

fn item(bits: u32, count: u32, [least, most]: [f64; 2], uses: &[u32]) -> Item {
    Item { report: 1, bits, count, least, most, uses: uses.to_vec(), ..Item::default() }
}
fn through(i: Item) -> Item {
    Item { through: true, ..i }
}
/// A throttle as such devices tell of themselves: 128 buttons, X, Y, Z and a slider, a hat of eight ways, four bits of room, a rudder's axis.
fn throttle() -> Vec<Item> {
    vec![
        through(item(1, 128, [0.0, 1.0], &[BUTTON + 1, BUTTON + 128])),
        item(16, 4, [0.0, 65535.0], &[DESKTOP + 0x30, DESKTOP + 0x31, DESKTOP + 0x32, DESKTOP + 0x36]),
        item(4, 1, [0.0, 7.0], &[DESKTOP + 0x39]),
        Item { still: true, ..item(4, 1, [0.0, 0.0], &[]) },
        item(16, 1, [0.0, 65535.0], &[0x0002_00ba]),
    ]
}
/// What it sends: the buttons pressed, its five axes, its hat's way (15: let go).
fn sent(pressed: &[usize], axes: [u16; 5], hat: u8) -> Vec<u8> {
    let mut b = vec![0u8; 16];
    pressed.iter().for_each(|i| b[i / 8] |= 1 << (i % 8));
    axes[..4].iter().for_each(|a| b.extend(a.to_le_bytes()));
    b.push(hat);
    b.extend(axes[4].to_le_bytes());
    b
}
fn pressed(h: &Held) -> Vec<usize> {
    h.buttons.iter().enumerate().filter(|(_, b)| b.0).map(|(i, _)| i).collect()
}

#[test]
fn every_button_of_a_device_read_whole_is_there() {
    let l = Layout::of(&throttle());
    assert_eq!((l.buttons, l.hats, l.any()), (128, 1, true));
    let mut h = Held::default();
    l.read(1, &sent(&[0, 31, 32, 77, 127], [0, 32768, 65535, 65535, 0], 15), &mut h);
    assert_eq!(pressed(&h), [0, 31, 32, 77, 127], "past the 32 a browser gives");
    // (X, Y, Z, then the slider, by the browser's own numbers; the rudder in the first place left.)
    assert!((h.axes[0] + 1.0).abs() < 1e-9 && h.axes[1].abs() < 1e-3 && (h.axes[2] - 1.0).abs() < 1e-9 && (h.axes[6] - 1.0).abs() < 1e-9);
    assert!((h.axes[3] + 1.0).abs() < 1e-9 && h.seen[3], "the rudder");
    assert!(!h.seen[4] && !h.seen[5] && !h.seen[7], "what it has not is not shown");
    // (Another report of its own, or one cut short: nothing of these moves, nothing fails.)
    l.read(2, &[255; 40], &mut h);
    assert_eq!(pressed(&h), [0, 31, 32, 77, 127]);
    l.read(1, &[], &mut h);
    assert!(pressed(&h).is_empty());
}

#[test]
fn a_hat_goes_eight_ways_and_is_let_go() {
    let l = Layout::of(&throttle());
    let mut h = Held::default();
    let ways = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [1.0, -1.0], [0.0, -1.0], [-1.0, -1.0], [-1.0, 0.0], [-1.0, 1.0]];
    for (k, way) in ways.iter().enumerate() {
        l.read(1, &sent(&[], [0; 5], k as u8), &mut h);
        assert_eq!([h.axes[HAT], h.axes[HAT + 1]], *way, "way {k}: up and right +, as on Windows");
        // (The same hat among the axes of the browser's gamepads, from -1 round to 1.)
        let mut axes = [0.0; 10];
        axes[9] = k as f64 / 7.0 * 2.0 - 1.0;
        let mut g = Held::default();
        browsers(&mut g, false, &[0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.28571], &[]);
        browsers(&mut g, false, &axes, &[]);
        assert_eq!([g.axes[HAT], g.axes[HAT + 1]], *way, "way {k}, as the browser tells it");
    }
    l.read(1, &sent(&[], [0; 5], 15), &mut h);
    assert_eq!([h.axes[HAT], h.axes[HAT + 1]], [0.0; 2]);
}

/// What is bound to a device as the browser gives it goes on once it is read whole: the same numbers.
#[test]
fn a_device_read_whole_keeps_the_browser_s_numbers() {
    let l = Layout::of(&throttle());
    let (mut whole, mut of) = (Held::default(), Held::default());
    l.read(1, &sent(&[3, 30], [6553, 13107, 52428, 60000, 0], 15), &mut whole);
    let at = |v: f64| v / 65535.0 * 2.0 - 1.0;
    let mut buttons = vec![(false, 0.0); 32];
    (buttons[3], buttons[30]) = ((true, 1.0), (true, 1.0));
    browsers(&mut of, false, &[at(6553.0), at(13107.0), at(52428.0), 0.0, 0.0, 0.0, at(60000.0), 0.0, 0.0, 1.28571], &buttons);
    assert!(!of.standard);
    assert_eq!(pressed(&whole), pressed(&of));
    for i in [0, 1, 2, 6] {
        assert!((whole.axes[i] - of.axes[i]).abs() < 1e-9 && whole.seen[i] && of.seen[i], "axis {i}");
    }
    assert!(!of.seen[4] && !of.seen[9], "an axis not heard from is not shown, nor the hat as one");
}

#[test]
fn a_standard_pad_is_as_the_browser_has_it() {
    let mut h = Held::default();
    let mut buttons = vec![(false, 0.0); 17];
    buttons[7] = (true, 0.6);
    browsers(&mut h, true, &[0.0, -1.0, 0.25, 0.0], &buttons);
    assert!(h.standard && h.seen.iter().all(|s| *s));
    assert_eq!((h.axes.as_slice(), h.buttons[7], h.buttons.len()), ([0.0, -1.0, 0.25, 0.0].as_slice(), (true, 0.6), 17));
}

#[test]
fn what_a_device_says_is_read_as_the_page_tells_it() {
    let told = [1.0, 0.0, 0.0, 1.0, 1.0, 128.0, 0.0, 1.0, 2.0, 589_825.0, 589_952.0, 1.0, 1.0, 0.0, 0.0, 4.0, 1.0, 0.0, 0.0, 0.0];
    let items = Item::all(&told);
    assert_eq!(items, [throttle()[0].clone(), throttle()[3].clone()]);
    assert!(Item::all(&[1.0, 0.0]).is_empty(), "cut short, nothing");
    // (Which button is pressed, told by name in place of one bit each; and a most told as less than its least.)
    let named = Layout::of(&[Item { named: true, ..through(item(8, 2, [0.0, 40.0], &[BUTTON + 1, BUTTON + 40])) }, item(16, 1, [0.0, -1.0], &[DESKTOP + 0x30])]);
    let mut h = Held::default();
    named.read(1, &[40, 0, 255, 255], &mut h);
    assert_eq!((pressed(&h), h.buttons.len(), h.axes[0]), (vec![39], 40, 1.0));
}

/// The owner's two, as a browser told of them on 2026-12-24, and what each sent with no hand on it: what Windows says of them at the same time.
#[test]
fn the_owner_s_stick_and_throttle_are_read_untouched() {
    let axes = |most: f64, uses: [u32; 6]| item(16, 6, [0.0, most], &uses.map(|u| DESKTOP + u));
    let throttle = Layout::of(&[
        axes(60000.0, [0x33, 0x34, 0x35, 0x30, 0x31, 0x32]),
        Item { still: true, ..item(1, 64, [0.0, 0.0], &[]) },
        through(item(1, 128, [0.0, 0.0], &[BUTTON + 1, BUTTON + 64])),
    ]);
    // (Room for 128 buttons, of which it names 64.)
    assert_eq!((throttle.buttons, throttle.axes, throttle.hats), (64, 6, 0));
    let mut h = Held::default();
    throttle.met(&mut h);
    assert!(h.axes.len() == 6 && !h.seen.contains(&true), "met, not heard from: nowhere yet, not half way");
    let mut told = vec![0, 0, 0, 0, 0x60, 0xea, 0x30, 0x75, 0x30, 0x75, 0x30, 0x75];
    told.extend([0; 14]);
    told.extend([0x80, 0xf0, 0, 0, 0, 0, 0, 0, 0, 0]);
    throttle.read(1, &told, &mut h);
    assert_eq!(h.axes, [0.0, 0.0, 0.0, -1.0, -1.0, 1.0], "its levers where they stand");
    assert_eq!(pressed(&h), [55, 60, 61, 62, 63], "its switches, all past the 32 a browser shows");
    let stick = Layout::of(&[axes(16384.0, [0x30, 0x31, 0x34, 0x33, 0x36, 0x32]), through(item(1, 31, [0.0, 0.0], &[BUTTON + 1, BUTTON + 31])), Item { still: true, ..item(1, 1, [0.0, 0.0], &[]) }]);
    let mut h = Held::default();
    stick.read(1, &[0, 0x20, 0, 0x20, 0, 0x20, 0, 0x20, 0, 0, 0, 0x20, 1, 0, 0, 0], &mut h);
    assert_eq!((h.axes.as_slice(), h.buttons.len(), pressed(&h)), ([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0].as_slice(), 31, vec![0]));
}

/// What the devices plugged in here tell the game, nothing of them touched: run by hand (`-- --ignored --nocapture the_devices_here`), a driven copy reading none.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "it tells of the devices of the computer it runs on"]
fn the_devices_here() {
    let (mut pads, mut pressed) = (desk::pads::Pads::default(), Vec::new());
    for beat in 0..120 {
        pads.read(&mut pressed);
        if [0, 30, 119].contains(&beat) {
            println!("after {} ms:", beat * 25);
            for h in &pads.list {
                let axes: Vec<_> = h.axes.iter().zip(&h.seen).map(|(a, seen)| if *seen { format!("{a:.2}") } else { "none yet".into() }).collect();
                println!("  {} (standard {}): {} buttons, axes {}", h.id, h.standard, h.buttons.len(), axes.join(", "));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

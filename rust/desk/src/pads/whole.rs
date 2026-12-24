//! A device read in a page (docs/systems/the-page.md), by the numbers a browser gives a stick's or a throttle's parts: as its gamepads have it (`browsers`: 32
//! buttons and one hat at most, that hat as an axis), or whole, from what the device says of itself and sends (WebHID: `Layout`), its first buttons and
//! its axes by the same numbers, so that what is bound to it goes on once it is picked to be read whole.
use super::{HAT, Held};

/// What a device says of a part of its reports: so many values of so many bits each, one after the other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub report: u8,
    /// Nothing in it but room.
    pub still: bool,
    /// Its values name what is pressed, in place of a value for each.
    pub named: bool,
    pub bits: u32,
    pub count: u32,
    pub least: f64,
    pub most: f64,
    /// What each value is (its page, then its number there, 16 bits each); from the first to the second, if it goes `through` them.
    pub uses: Vec<u32>,
    pub through: bool,
}
impl Item {
    /// Told as numbers one after the other, as `sticks.js` gives them.
    pub fn all(told: &[f64]) -> Vec<Item> {
        let (mut items, mut rest) = (Vec::new(), told);
        while let [report, still, named, through, bits, count, least, most, uses, more @ ..] = rest {
            let n = (*uses as usize).min(more.len());
            items.push(Item {
                report: *report as u8,
                still: *still > 0.0,
                named: *named > 0.0,
                bits: *bits as u32,
                count: *count as u32,
                least: *least,
                most: *most,
                uses: more[..n].iter().map(|u| *u as u32).collect(),
                through: *through > 0.0,
            });
            rest = &more[n..];
        }
        items
    }
    /// (One past those told of is nothing: the owner's throttle keeps room for 128 buttons and names 64.)
    fn is(&self, i: u32) -> u32 {
        match (self.uses.as_slice(), self.through) {
            ([first, last, ..], true) if i <= last.saturating_sub(*first) => first + i,
            (uses, false) => uses.get(i as usize).copied().unwrap_or(0),
            _ => 0,
        }
    }
}

const DESKTOP: u32 = 0x01;
const SIMULATION: u32 = 0x02;
const PRESSED: u32 = 0x09;
/// Generic desktop's X, of the axes the first (then Y, Z, their turns, a slider, a dial, a wheel); its hat.
const X: u32 = 0x30;
const WHEEL: u32 = 0x38;
const ROUND: u32 = 0x39;
/// Where a browser's gamepad has a stick's hat, among its axes.
const HATTED: usize = (ROUND - X) as usize;
/// The most a device may have of each: what says more is not believed.
const MOST: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Button(usize),
    Axis(usize),
    Hat(usize),
    /// Which button is pressed, its first one so.
    Named(usize),
}
#[derive(Clone, Copy, Debug)]
struct Field {
    report: u8,
    at: u32,
    bits: u32,
    least: f64,
    most: f64,
    part: Part,
}
/// Where each part of a device is in what it sends.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    fields: Vec<Field>,
    pub buttons: usize,
    pub axes: usize,
    pub hats: usize,
}

impl Layout {
    pub fn of(items: &[Item]) -> Layout {
        let mut l = Layout::default();
        let mut ends: Vec<(u8, u32)> = Vec::new();
        // (The axes with a number of their own first, as the browsers do; then the others, a throttle's or a rudder's, where there is room.)
        let mut others = Vec::new();
        let mut taken = [false; MOST];
        for item in items {
            let k = ends.iter().position(|e| e.0 == item.report).unwrap_or_else(|| {
                ends.push((item.report, 0));
                ends.len() - 1
            });
            let from = ends[k].1;
            ends[k].1 += item.bits * item.count;
            if item.still || item.bits == 0 || item.bits > 32 || item.count as usize > MOST {
                continue;
            }
            // (A largest value of all its bits, told as a number with a sign, comes as less than its least.)
            let most = if item.most < item.least { item.most + 2f64.powi(item.bits as i32) } else { item.most };
            for i in 0..item.count {
                let (page, n) = (item.is(if item.named { 0 } else { i }) >> 16, item.is(if item.named { 0 } else { i }) & 0xffff);
                let part = match (page, n) {
                    (PRESSED, first) if item.named => {
                        let first = (first as usize).max(1) - 1;
                        l.buttons = l.buttons.max((first + most as usize).min(MOST));
                        Part::Named(first)
                    }
                    (PRESSED, n) if n > 0 && n as usize <= MOST => {
                        l.buttons = l.buttons.max(n as usize);
                        Part::Button(n as usize - 1)
                    }
                    (DESKTOP, ROUND) => {
                        l.hats += 1;
                        taken[HATTED] = true;
                        Part::Hat(l.hats - 1)
                    }
                    (DESKTOP, X..=WHEEL) if !taken[(n - X) as usize] => {
                        taken[(n - X) as usize] = true;
                        Part::Axis((n - X) as usize)
                    }
                    (DESKTOP, X..=WHEEL) | (SIMULATION, 0xb0..=0xc8) => {
                        others.push((page == DESKTOP, l.fields.len()));
                        Part::Axis(0)
                    }
                    _ => continue,
                };
                l.fields.push(Field { report: item.report, at: from + i * item.bits, bits: item.bits, least: item.least, most, part });
            }
        }
        others.sort();
        for (_, f) in others {
            // (Short of a hat's own place, past which its axes go.)
            if let Some(free) = (0..HAT).find(|i| !taken[*i]) {
                taken[free] = true;
                l.fields[f].part = Part::Axis(free);
            }
        }
        l.axes = l.fields.iter().filter_map(|f| if let Part::Axis(i) = f.part { Some(i + 1) } else { None }).max().unwrap_or(0);
        l
    }

    /// Whether anything of a stick's, a throttle's or a pad's is in it.
    pub fn any(&self) -> bool {
        !self.fields.is_empty()
    }

    /// A device as it is met: all of its buttons, its axes, none heard from yet.
    pub fn met(&self, h: &mut Held) {
        h.standard = false;
        h.buttons.resize(self.buttons, (false, 0.0));
        let axes = if self.hats > 0 { HAT + 2 * self.hats } else { self.axes };
        h.axes.resize(axes, 0.0);
        h.seen.resize(axes, false);
    }

    /// What it sent, put in how it is held: a report's bytes, its number not among them. What another report tells is left as it was.
    pub fn read(&self, report: u8, sent: &[u8], h: &mut Held) {
        self.met(h);
        let of = || self.fields.iter().filter(|f| f.report == report);
        if of().any(|f| matches!(f.part, Part::Named(_))) {
            h.buttons.fill((false, 0.0));
        }
        for f in of() {
            let v = value(sent, f.at, f.bits, f.least < 0.0);
            let within = v >= f.least && v <= f.most;
            match f.part {
                Part::Button(i) => h.buttons[i] = (v != 0.0, f64::from(u8::from(v != 0.0))),
                Part::Named(first) if within && v > 0.0 => {
                    if let Some(b) = h.buttons.get_mut(first + v as usize - 1) {
                        *b = (true, 1.0);
                    }
                }
                Part::Named(_) => {}
                Part::Axis(i) => {
                    h.axes[i] = if f.most > f.least { ((v - f.least) / (f.most - f.least) * 2.0 - 1.0).clamp(-1.0, 1.0) } else { 0.0 };
                    h.seen[i] = true;
                }
                Part::Hat(i) => {
                    let ways = f.most - f.least + 1.0;
                    put_hat(h, i, within.then(|| (v - f.least) / ways));
                }
            }
        }
    }
}

/// So many bits from so far into a report, the least first; `signed`, its last one a sign.
fn value(sent: &[u8], at: u32, bits: u32, signed: bool) -> f64 {
    let mut v = 0u64;
    for i in 0..bits {
        let bit = at + i;
        if sent.get((bit >> 3) as usize).is_some_and(|b| b >> (bit & 7) & 1 == 1) {
            v |= 1 << i;
        }
    }
    let v = v as f64;
    if signed && v >= 2f64.powi(bits as i32 - 1) { v - 2f64.powi(bits as i32) } else { v }
}

/// A hat pushed so far of a turn round from up, by the right; none, let go: its two axes, across then up and down, up and right +, as Windows' are.
fn put_hat(h: &mut Held, i: usize, turn: Option<f64>) {
    let (sin, cos) = turn.map_or((0.0, 0.0), |t| (t * std::f64::consts::TAU).sin_cos());
    for (k, v) in [sin, cos].into_iter().enumerate() {
        h.axes[HAT + 2 * i + k] = if v.abs() > 0.3 { v.signum() } else { 0.0 };
        h.seen[HAT + 2 * i + k] = true;
    }
}

/// A device as the browser's gamepads have it: its axes, its buttons (pressed, how far). A standard pad's as they are; any other's axes known once they were
/// anywhere but 0 (the browser says 0 of one not heard from, and of one the device has not), its hat out of them: let go, it lies past an axis's end.
pub fn browsers(h: &mut Held, standard: bool, axes: &[f64], buttons: &[(bool, f64)]) {
    h.standard = standard;
    h.buttons.clear();
    h.buttons.extend_from_slice(buttons);
    if standard {
        h.axes.clear();
        h.axes.extend_from_slice(axes);
        h.seen.clear();
        h.seen.resize(axes.len(), true);
        return;
    }
    let hatted = h.axes.len() > HAT || axes.get(HATTED).is_some_and(|v| v.abs() > 1.05);
    let n = if hatted { HAT + 2 } else { axes.len().min(HAT) };
    h.axes.resize(n, 0.0);
    h.seen.resize(n, false);
    for (i, v) in axes.iter().enumerate().take(HAT) {
        if hatted && i == HATTED {
            put_hat(h, 0, (v.abs() <= 1.05).then(|| ((v + 1.0) * 3.5).round() / 8.0));
        } else {
            h.axes[i] = *v;
            h.seen[i] |= *v != 0.0;
        }
    }
}

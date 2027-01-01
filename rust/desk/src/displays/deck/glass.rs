//! SHIP on the jumper's glass (`deck.rs`; docs/rust-plan/16-flying-better/engineering.html): its rows down the pillar, where WHERE TO GO was; its inside seen from above over the way ahead.
use super::super::hand::{Hand, Look, P2, Say, mix, soft};
use super::super::sheet::{go_spine, pillar_x};
use super::map::View;
use super::{Deck, MOST, SHOWN, Spot, aired, rows};
use crate::hud_painter::{Align, CYAN, GOLD, WHITE};

/// Its first row, how far each is under the last, how wide they are.
const TOP: f64 = 222.0;
const PITCH: f64 = 30.0;
const FAR: f64 = 268.0;
/// Where its map is; what is told of the row in hand ends so far across, under it.
pub const MAP: [f64; 4] = [650.0, 236.0, 1566.0, 578.0];
const SAYS: f64 = 1506.0;

pub fn full() -> P2 {
    [MAP[2] - MAP[0], MAP[3] - MAP[1]]
}
fn y(i: f64) -> f64 {
    TOP + PITCH * i
}
/// Whether a point is where it lies: of the sheet as its list is moved on it, as its map is.
pub fn covers([x, y]: P2, map: P2) -> bool {
    x < go_spine(y) + FAR + 22.0 && y > 150.0 && y < TOP + SHOWN as f64 * PITCH + 8.0 || on_map(map)
}
fn on_map([x, y]: P2) -> bool {
    x > MAP[0] && x < MAP[2] && y > MAP[1] - 20.0 && y < MAP[3] + 20.0
}
/// What of it is there.
pub fn spot(d: &Deck, p: P2, on: P2, side: f64) -> Option<Spot> {
    if on_map(on) {
        return map(d, side)?.near(d, on).map(Spot::Map);
    }
    let x = go_spine(p[1]);
    let row = d.row_at((p[1] - TOP) / PITCH).filter(|_| p[0] > x - 14.0 && p[0] < x + FAR + 14.0)?;
    let tenth = Deck::has_level(row).then(|| rows::tenth(p[0], x + FAR, side)).flatten().filter(|_| d.level(row).is_some());
    Some(tenth.map_or(Spot::Row(row), |to| Spot::Tenth(row, to)))
}
fn map(d: &Deck, side: f64) -> Option<View> {
    d.now.map(|n| View::of(n.plan, full(), MAP, side))
}
/// What is darkened behind its list and behind its map, so much of it there.
pub fn behind_list(h: &mut Hand<'_>, d: &Deck, v: f64) {
    let foot = y((d.many().min(SHOWN) as f64) - 0.6).max(TOP);
    h.pane([196.0, foot], &|y| [go_spine(y) + 10.0, go_spine(y) + FAR + 10.0], 0.9 * v, 26.0);
}
pub fn behind_map(h: &mut Hand<'_>, v: f64) {
    let [x0, y0, x1, y1] = MAP;
    h.pane([y0 + 10.0, y1 + 20.0], &|y| [mix(x0 + 60.0, x0 + 10.0, (y - y0) / (y1 - y0)), mix(x1 - 110.0, x1 - 60.0, (y - y0) / (y1 - y0))], 1.5 * v, 26.0);
}
/// Its rows, so much of them.
pub fn list(h: &mut Hand<'_>, d: &Deck, v: f64) {
    h.alpha(v, |h| {
        title(h, [pillar_x(176.0) + 8.0, 176.0], "SHIP");
        let last = (0..MOST).map(|k| d.at(k)).filter(|r| r.1 > 0.05).map(|r| r.0).fold(0.0, f64::max);
        let end = (y(last) + 14.0).min(TOP + SHOWN as f64 * PITCH - 6.0);
        const N: usize = 48;
        let at = |k: usize| mix(182.0, end, k as f64 / (N - 1) as f64);
        let points: [P2; N] = core::array::from_fn(|k| [go_spine(at(k)), at(k)]);
        h.line_by(&points, &Look::of(rows::SPINE, 1.8), &|k| ((end + 4.0 - at(k)) / 44.0).clamp(0.0, 1.0));
        let v = y(d.band());
        let (near, far) = (|y: f64| [go_spine(y) + 2.0, y], |y: f64| [go_spine(y) + FAR + 12.0, y]);
        h.band([near(v - 16.0), near(v + 16.0)], [far(v - 16.0), far(v + 16.0)], 1.0);
        for v in [v - 16.0, v + 16.0] {
            const E: usize = 9;
            let points: [P2; E] = core::array::from_fn(|k| [mix(near(v)[0], far(v)[0], k as f64 / (E - 1) as f64), v]);
            h.line_by(&points, &Look::of(CYAN, 1.0).glow(0.0), &|k| 0.75 * (1.0 - (k as f64 + 0.5) / (E - 1) as f64));
        }
        for k in 0..MOST {
            let (i, there) = d.at(k);
            let (v, x) = (y(i), go_spine(y(i)));
            if there > 0.01 {
                h.alpha(there, |h| {
                    if Deck::is_nested(k) {
                        h.line(&[[x + 2.0, v], [x + 9.0, v]], &Look::of(rows::SPINE, 1.4));
                    }
                    rows::one(h, d, k, [x + 2.0, v], x + FAR);
                });
            }
        }
    });
}
/// A display's title in a word: a tab as wide as it is, underlined in gold.
fn title(h: &mut Hand<'_>, [x, y]: P2, name: &str) {
    let say = Say::of(12.0, WHITE).ls(1.6);
    let w = h.wide(name, &say) + 8.0;
    h.line(&[[x, y], [x + 10.0, y - 13.0], [x + 14.0 + w, y - 13.0], [x + 24.0 + w, y]], &Look::of(rows::SPINE, 1.8));
    h.word([x + 16.0, y - 0.5], name, &say);
    h.line(&[[x + 14.0, y + 5.0], [x + 12.0 + w, y + 5.0]], &Look::of(GOLD, 1.0).op(0.65).glow(2.0));
}
/// Its map, and what is told of the row in hand.
pub fn whole(h: &mut Hand<'_>, d: &Deck, v: f64) {
    let Some(view) = map(d, h.s.side) else { return };
    h.alpha(v * soft((d.out() - 0.3) * 1.6), |h| view.lay(h, d));
    h.alpha(v * soft((d.out() - 0.7) * 4.0), |h| {
        aired::says(h, d, [SAYS, MAP[3] + 14.0], &Say::of(13.0, d.style.dim).to(Align::End));
    });
}

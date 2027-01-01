//! A way over the ground from where one stands to a place, round what stands there: squares laid from him on, shut where he does not fit, the shortest
//! way over them, its corners cut straight. Pure: who asks says where one stands (`stands`) and where is far enough (`there`).
use std::collections::{BinaryHeap, HashMap};

/// A square's side, m: over the land, and in a ship's rooms, where the way past what stands there may be no wider than he is; as many of them each way from him.
pub const SQUARE: f64 = 0.25;
pub const FINE: f64 = 0.0625;
const MANY: i32 = 80;
/// Beside what is shut a square costs so much more, so that a way keeps clear where there is room; a metre up costs as much as so many along.
const BESIDE: f64 = 0.6;
const UP: f64 = 1.5;
/// Two heights are one floor when they are nearer than this, m: less than the least he cannot step up.
const FLOOR: f64 = 0.25;
/// What is too high to step up is jumped onto, as if he came to it from this much higher, m; which costs as much as so many metres of way: only
/// where nothing goes round it.
const LEAP: f64 = 0.9;
/// So high a thing he jumps onto at the most, m: as the game's own jump has it, its key held (`walk.rs`, its test).
pub const HIGH: f64 = LEAP + sim::foot::BUMP;
/// So many squares off at the most, as wide as over the land: before a step's edge he is kept off it by his own width, and only past it does he stand on it.
const OVER: i32 = 3;
/// He comes down running: with fewer squares than this to stand on ahead of him (a ramp come onto from its side), it costs twice as much.
const RUNS_OUT: i32 = 7;
const LEAPS: f64 = 12.0;

/// Where one stands at a place of the chart, coming to it from a height: the height there; none: he does not fit there. In the air (true): that very
/// height, if he fits there with nothing under him.
pub type Stands<'a> = dyn FnMut([f64; 2], f64, bool) -> Option<f64> + 'a;

/// How the squares lie: one's middle, the way their rows go (a unit way): along a ship, its door being hardly wider than one; how wide each is, m.
#[derive(Clone, Copy, Debug)]
pub struct Lie {
    pub at: [f64; 2],
    pub along: [f64; 2],
    pub square: f64,
}
impl Lie {
    fn place(&self, [i, j]: [i32; 2]) -> [f64; 2] {
        let (a, b) = (f64::from(i) * self.square, f64::from(j) * self.square);
        [self.at[0] + a * self.along[1] + b * self.along[0], self.at[1] - a * self.along[0] + b * self.along[1]]
    }
    fn square(&self, [x, z]: [f64; 2]) -> [i32; 2] {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        [dx * self.along[1] - dz * self.along[0], dx * self.along[0] + dz * self.along[1]].map(|v| (v / self.square).round() as i32)
    }
}
/// A place to go through; whether what is shut is close by it; jumped onto from the one before it: how much higher, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub at: [f64; 2],
    pub tight: bool,
    pub leap: Option<f64>,
}
/// Where it ends: there; at the edge of the squares, the place farther on; as near as one can come, that far off, standing there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    There,
    Edge,
    Nearest(f64, [f64; 3]),
}
type Node = ([i32; 2], i32);
struct Seen {
    y: f64,
    cost: f64,
    from: Option<Node>,
    done: bool,
    tight: bool,
    leap: Option<f64>,
}
/// What is to be looked at next, the least first.
#[derive(PartialEq)]
struct Next(f64, Node);
impl Eq for Next {}
impl Ord for Next {
    fn cmp(&self, o: &Next) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0).then_with(|| o.1.cmp(&self.1))
    }
}
impl PartialOrd for Next {
    fn partial_cmp(&self, o: &Next) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

/// The way from his feet to the nearest place that is `there`, asked only of those within `within` m of `to`.
pub fn way(lie: &Lie, feet: [f64; 3], (to, within): ([f64; 2], f64), stands: &mut Stands<'_>, there: &mut dyn FnMut([f64; 3]) -> bool) -> (Vec<Stop>, End) {
    let off = |p: [f64; 2]| (p[0] - to[0]).hypot(p[1] - to[1]);
    let left = |p: [f64; 2]| (off(p) - within).max(0.0);
    let floor = |y: f64| (y / FLOOR).round() as i32;
    let from = lie.square([feet[0], feet[2]]);
    // (Each square's height, by the floor one comes from.)
    let mut known: HashMap<(Node, bool), Option<f64>> = HashMap::new();
    let mut stood = |s: [i32; 2], y: f64, air: bool| *known.entry(((s, floor(y)), air)).or_insert_with(|| stands(lie.place(s), y, air));
    // (The square he stands on, or the nearest he fits on.)
    let wide = (SQUARE / lie.square).round() as i32;
    let off_it = (2 * wide).max(4);
    let mut near: Vec<[i32; 2]> = (-off_it..=off_it).flat_map(|i| (-off_it..=off_it).map(move |j| [from[0] + i, from[1] + j])).collect();
    let his = |s: &[i32; 2]| (lie.place(*s)[0] - feet[0]).hypot(lie.place(*s)[1] - feet[2]);
    near.sort_by(|a, b| his(a).total_cmp(&his(b)));
    let Some((first, y)) = near.iter().find_map(|s| Some((*s, stood(*s, feet[1], false)?))) else {
        return (Vec::new(), End::Nearest(off([feet[0], feet[2]]), feet));
    };
    let mut seen: HashMap<Node, Seen> = HashMap::new();
    let mut next = BinaryHeap::new();
    let start = (first, floor(y));
    seen.insert(start, Seen { y, cost: his(&first), from: None, done: false, tight: false, leap: None });
    next.push(Next(left(lie.place(first)), start));
    // (On finer squares he looks half as far.)
    let many = MANY * (wide / 2).max(1);
    let beyond = |s: [i32; 2]| (s[0] - from[0]).abs().max((s[1] - from[1]).abs()) >= many;
    let mut nearest = (f64::INFINITY, start);
    let mut found = None;
    while let Some(Next(_, node)) = next.pop() {
        let (s, at) = (node.0, lie.place(node.0));
        let Some(n) = seen.get_mut(&node).filter(|n| !n.done) else { continue };
        n.done = true;
        let (y, cost) = (n.y, n.cost);
        if off(at) < nearest.0 {
            nearest = (off(at), node);
        }
        if off(at) <= within && there([at[0], y, at[1]]) {
            found = Some((node, End::There));
            break;
        }
        if beyond(s) {
            // (Where he goes is farther on: the rest from there. Else there is nothing past the edge for him.)
            if !beyond(lie.square(to)) {
                continue;
            }
            found = Some((node, End::Edge));
            break;
        }
        // (Its eight neighbours; aslant only where both beside that way are open.)
        const ROUND: [[i32; 2]; 8] = [[1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1], [-1, -1], [1, -1]];
        let open: [Option<f64>; 8] = std::array::from_fn(|k| stood([s[0] + ROUND[k][0], s[1] + ROUND[k][1]], y, false));
        let tight = open.iter().any(Option::is_none);
        seen.entry(node).and_modify(|n| n.tight = tight);
        let mut goes = |by: [i32; 2], high: f64, leap: Option<(f64, f64)>| {
            let to = ([s[0] + by[0], s[1] + by[1]], floor(high));
            let long = lie.square * f64::from(by[0]).hypot(f64::from(by[1]));
            let cost = cost + long * if tight { 1.0 + BESIDE } else { 1.0 } + UP * (high - y).max(0.0) + leap.map_or(0.0, |l| l.1);
            if seen.get(&to).is_none_or(|n| !n.done && cost < n.cost) {
                seen.insert(to, Seen { y: high, cost, from: Some(node), done: false, tight: false, leap: leap.map(|l| l.0) });
                next.push(Next(cost + left(lie.place(to.0)), to));
            }
        };
        for (k, high) in open.iter().enumerate() {
            if let Some(high) = high.filter(|_| k < 4 || open[k - 4].is_some() && open[(k - 3) % 4].is_some()) {
                goes(ROUND[k], high, None);
            }
        }
        // (What he does not step up onto but may jump onto, straight at it, over what keeps him off its edge: a ramp's foot over a dip.)
        for k in 0..4 {
            let by = |n: i32| [ROUND[k][0] * n, ROUND[k][1] * n];
            let most = if open[k].is_none() { OVER * wide } else { 1 };
            // (And down over such an edge, which he drops past.)
            let off = (2..=most).find_map(|n| Some((n, stood([s[0] + by(n)[0], s[1] + by(n)[1]], y, false)?)));
            if let Some((n, low)) = off.filter(|(n, low)| *low < y && (1..*n).all(|i| stood([s[0] + by(i)[0], s[1] + by(i)[1]], y, true).is_some())) {
                goes(by(n), low, None);
            }
            let onto = (1..=most).find_map(|n| Some((n, stood([s[0] + by(n)[0], s[1] + by(n)[1]], y + LEAP, false).filter(|h| *h > y + FLOOR)?)));
            let Some((n, high)) = onto.filter(|(_, high)| open[k].is_none_or(|o| *high > o + FLOOR)) else { continue };
            if (1..n).all(|i| stood([s[0] + by(i)[0], s[1] + by(i)[1]], high, true).is_some()) {
                let runs = (n + 1..=n + RUNS_OUT * wide).try_fold(high, |y, i| stood([s[0] + by(i)[0], s[1] + by(i)[1]], y, false).filter(|to| (to - y).abs() < FLOOR)).is_some();
                goes(by(n), high, Some((high - y, LEAPS * if runs { 1.0 } else { 2.0 })));
            }
        }
    }
    let (last, end) = found.unwrap_or_else(|| {
        let (far, node) = nearest;
        let at = lie.place(node.0);
        (node, End::Nearest(far, [at[0], seen[&node].y, at[1]]))
    });
    let mut stops: Vec<(Stop, f64)> = std::iter::successors(Some(last), |n| seen[n].from).map(|n| (Stop { at: lie.place(n.0), tight: seen[&n].tight, leap: seen[&n].leap }, seen[&n].y)).collect();
    stops.reverse();
    (straightened(&stops, stands), end)
}

/// The same way by as few places as go straight from one to the next: the farthest one can go straight to, and on from there.
fn straightened(all: &[(Stop, f64)], stands: &mut Stands<'_>) -> Vec<Stop> {
    let mut out: Vec<Stop> = all.first().map(|s| s.0).into_iter().collect();
    let mut k = 0;
    while k + 1 < all.len() {
        let mut to = k + 1;
        // (By leaps that double, then back by halves: a way of hundreds of squares is asked of some tens of times.)
        let (mut leap, mut most) = (2, all.len());
        while leap > 0 {
            let far = (to + leap).min(all.len() - 1);
            if far > to && far < most && all[k + 1..=far].iter().all(|s| s.0.leap.is_none()) && straight(&all[k], &all[far], stands) {
                to = far;
                leap *= 2;
            } else {
                most = most.min(far.max(to + 1));
                leap /= 2;
            }
        }
        // (Close by something anywhere between, it is gone through with care.)
        let tight = all[k + 1..=to].iter().any(|s| s.0.tight);
        out.push(Stop { at: all[to].0.at, tight, leap: all[to].0.leap });
        k = to;
    }
    out
}
/// Whether one goes straight from one to the other, his feet on what is there all along, and ends at the height the way has there.
fn straight((a, y): &(Stop, f64), (b, end): &(Stop, f64), stands: &mut Stands<'_>) -> bool {
    let (dx, dz) = (b.at[0] - a.at[0], b.at[1] - a.at[1]);
    let n = (dx.hypot(dz) / 0.1).ceil().max(1.0) as u32;
    let last = (1..=n).try_fold(*y, |y, k| {
        let t = f64::from(k) / f64::from(n);
        stands([a.at[0] + dx * t, a.at[1] + dz * t], y, false)
    });
    last.is_some_and(|y| (y - end).abs() < 0.8 * FLOOR)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIE: Lie = Lie { at: [0.0, 0.0], along: [0.0, 1.0], square: SQUARE };
    /// Level ground with walls on it, each from its lowest corner to its highest: one fits 25 cm off them.
    fn among(walls: &'static [[f64; 4]]) -> impl FnMut([f64; 2], f64, bool) -> Option<f64> {
        move |[x, z], _, _| (!walls.iter().any(|w| x > w[0] - 0.25 && x < w[1] + 0.25 && z > w[2] - 0.25 && z < w[3] + 0.25)).then_some(0.0)
    }
    fn long(from: [f64; 2], stops: &[Stop]) -> f64 {
        stops.iter().fold((0.0, from), |(l, a), s| (l + (s.at[0] - a[0]).hypot(s.at[1] - a[1]), s.at)).0
    }
    fn to(goal: [f64; 2], walls: &'static [[f64; 4]]) -> (Vec<Stop>, End) {
        way(&LIE, [0.0; 3], (goal, 0.3), &mut among(walls), &mut |p| (p[0] - goal[0]).hypot(p[2] - goal[1]) < 0.3)
    }

    #[test]
    fn over_open_ground_it_goes_straight() {
        let (stops, end) = to([3.0, 7.0], &[]);
        assert!(end == End::There && stops.len() <= 3 && long([0.0; 2], &stops) < 7.62 + 0.2, "{stops:?} {end:?}");
    }

    #[test]
    fn round_a_wall_and_through_a_door_one_wide() {
        // (A wall 6 m wide right before him.)
        let (stops, end) = to([0.0, 6.0], &[[-3.0, 3.0, 2.0, 2.4]]);
        assert!(end == End::There && stops.iter().any(|s| s.at[0].abs() > 3.2) && long([0.0; 2], &stops) < 9.5, "{stops:?}");
        // (Shut in by four, a door 80 cm wide in the one behind him.)
        const ROOM: [[f64; 4]; 5] = [[-3.0, 3.0, 2.0, 2.4], [-3.0, -2.6, -2.4, 2.4], [2.6, 3.0, -2.4, 2.4], [-3.0, -0.4, -2.4, -2.0], [0.4, 3.0, -2.4, -2.0]];
        let (stops, end) = to([0.0, 6.0], &ROOM);
        assert!(end == End::There && stops.iter().any(|s| s.at[0].abs() < 0.2 && s.at[1] < -1.9), "out by the door behind: {stops:?}");
    }

    #[test]
    fn shut_in_it_says_how_near_one_comes() {
        const SHUT: [[f64; 4]; 4] = [[-3.0, 3.0, 2.0, 2.4], [-3.0, -2.6, -2.4, 2.4], [2.6, 3.0, -2.4, 2.4], [-3.0, 3.0, -2.4, -2.0]];
        let (_, end) = to([0.0, 6.0], &SHUT);
        let End::Nearest(far, at) = end else { panic!("{end:?}") };
        assert!((4.2..4.6).contains(&far) && at[2] > 1.4, "{far} from {at:?}");
    }

    #[test]
    fn a_way_aslant_hardly_wider_than_he_is_is_found_on_a_ships_squares() {
        // (14 cm to spare, a hand's breadth aside every 40 cm: past the Tel'tak's console.)
        let mut stands = |[x, z]: [f64; 2], _: f64, _: bool| (!(0.0..3.0).contains(&z) || (x - 0.25 * z).abs() < 0.07).then_some(0.0);
        for (square, found) in [(FINE, true), (SQUARE, false)] {
            let (_, end) = way(&Lie { square, ..LIE }, [0.0, 0.0, -0.5], ([0.75, 3.5], 0.3), &mut stands, &mut |_| true);
            assert_eq!(end == End::There, found, "by squares of {square} m: {end:?}");
        }
    }

    #[test]
    fn a_place_far_off_is_gone_toward_to_the_squares_edge() {
        let (stops, end) = to([5.0, 90.0], &[]);
        let last = stops.last().expect("a way").at;
        assert!(end == End::Edge && (last[1] - 20.0).abs() < 0.3 && last[0] < 2.5, "{stops:?}");
    }

    #[test]
    fn a_floor_is_come_onto_by_its_ramp_never_from_under_it() {
        // (A floor 1 m up over z 4 to 8, its ramp down to z 0 between x -1 and 1; its sides open: from the ground beside it one goes under it.)
        let mut stands = |[x, z]: [f64; 2], y: f64, _: bool| {
            let top = if (-1.0..=1.0).contains(&x) && (0.0..=8.0).contains(&z) { (z / 4.0).min(1.0) } else { 0.0 };
            Some(if top <= y + 0.3 { top } else { 0.0 })
        };
        let (stops, end) = way(&LIE, [3.0, 0.0, 6.0], ([0.0, 6.0], 0.5), &mut stands, &mut |p| p[1] > 0.9);
        assert!(end == End::There && stops.iter().any(|s| s.at[1] < 1.6) && stops.iter().all(|s| s.leap.is_none()), "round to the ramp's foot: {stops:?}");
    }

    #[test]
    fn what_is_too_high_to_step_up_is_jumped_onto_and_said_so() {
        // (The same floor, its ramp's foot 40 cm over the ground, as the jumper's hangs over a dip, its edge keeping him off by his width; before it, or
        // not, a wall he would have to jump through; 1.3 m up is too high to jump.)
        let ramp = |[x, z]: [f64; 2], y: f64, air: bool, wall: bool| {
            let over = |by: f64| (-1.0 - by..=1.0 + by).contains(&x) && (-by..=8.0 + by).contains(&z);
            let top = if over(0.0) { 0.4 + 0.6 * (z / 4.0).min(1.0) } else { 0.0 };
            let to = if air { y } else if top <= y + 0.3 { top } else { 0.0 };
            (!(over(0.29) && to < 0.18) && !(wall && over(0.29) && !over(0.0))).then_some(to)
        };
        let mut stands = |at: [f64; 2], y: f64, air: bool| ramp(at, y, air, false);
        let (stops, end) = way(&LIE, [0.1, 0.0, -3.0], ([0.0, 6.0], 0.5), &mut stands, &mut |p| p[1] > 0.9);
        let leaps: Vec<f64> = stops.iter().filter_map(|s| s.leap).collect();
        assert!(end == End::There && leaps.len() == 1 && (0.35..0.75).contains(&leaps[0]), "{stops:?}");
        let (stops, end) = way(&LIE, [0.0, 1.0, 6.0], ([0.0, -3.0], 0.3), &mut |at, y, air| ramp(at, y, air, false), &mut |p| p[1] < 0.1);
        assert!(end == End::There && stops.iter().all(|s| s.leap.is_none()), "down it again: {stops:?} {end:?}");
        let (_, end) = way(&LIE, [0.1, 0.0, -3.0], ([0.0, 6.0], 0.5), &mut |at, y, air| ramp(at, y, air, true), &mut |p| p[1] > 0.9);
        assert!(matches!(end, End::Nearest(..)), "through a wall: {end:?}");
        let mut stands = |[_, z]: [f64; 2], y: f64, _: bool| Some(if z > 0.0 && y > 1.0 { 1.3 } else { 0.0 });
        let (_, end) = way(&LIE, [0.0, 0.0, -3.0], ([0.0, 3.0], 0.5), &mut stands, &mut |p| p[1] > 0.9);
        assert!(matches!(end, End::Nearest(..)), "{end:?}");
    }
}

//! A ship's sheet (the owner, 2026-12-29: "listing stuff like I sent on the screen (Tel'Tak specs), a summup of its speeds, rotation rate, accelleration etc"): its figures as
//! the game has them, read off its own file, and what only the show's ship has, said so.
use sim::craft::Craft;
use sim::drive::space_most;
use sim::seated::flies;
use sim::ship::{Flight, Limits, well_at};
use sim::space::{LIGHT, Which};

use super::flown::Goes;

/// What a row tells: one thing; two, hovering and flying; what the show's ship has and the game's does not.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    One(String),
    Two([String; 2]),
    Show(&'static str),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: &'static str,
    pub told: Told,
    pub help: &'static str,
}
pub type Sheet = Vec<(&'static str, Vec<Row>)>;

fn one(name: &'static str, told: String) -> Row {
    Row { name, told: Told::One(told), help: "" }
}
fn two(name: &'static str, [hover, fly]: [String; 2]) -> Row {
    Row { name, told: Told::Two([hover, fly]), help: "" }
}
impl Row {
    fn help(self, help: &'static str) -> Row {
        Row { help, ..self }
    }
}
/// A figure with no more decimals than it has.
pub fn plain(v: f64) -> String {
    let s = format!("{:.*}", if v.abs() < 20.0 { 1 } else { 0 }, v);
    let s = s.strip_suffix(".0").map_or(s.clone(), str::to_string);
    if v.abs() >= 1000.0 { crate::models::facts::thousands(v.round() as usize) } else { s }
}
fn or_none(v: f64, unit: &str) -> String {
    if v > 0.0 { format!("{} {unit}", plain(v)) } else { "none".into() }
}
fn both(f: &Flight, unit: &str, of: fn(&Limits) -> f64) -> [String; 2] {
    [&f.closed, &f.open].map(|l| or_none(of(l), unit))
}

/// How fast it goes with its drive far from every star and world, over light's.
fn cruise(f: &Flight) -> f64 {
    let sun = sim::space::Body { key: Which::Sun, id: None, at: [0.0; 3], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY };
    let met = |b: &sim::space::Body| sim::drive::Meets { top: 1e5, helps: sim::drive::helps_from(0.0, b.radius), ground: 0.0, own: 1000.0, held: 1.0 };
    space_most(&[sun], [0.0, 9e18, 0.0], [0.0, 1.0, 0.0], &met, f).0 / LIGHT
}

/// How big it is, its wings or its pods in: its length, its width, its height, m; how high it is with them out, if it is another height then (`flying`: its model's own, once
/// counted).
fn size(of: Craft, flying: Option<[f64; 3]>) -> Vec<Row> {
    let s = of.spec();
    let [wide, _, long] = s.room;
    let tall = match flying.filter(|f| of != Craft::Jumper && (f[2] - s.tall).abs() > 0.05) {
        Some(f) => format!("{} m landed, {} m flying", plain(s.tall), plain(f[2])),
        None => format!("{} m", plain(s.tall)),
    };
    let mass = one("Mass", format!("{} t", plain(s.flight.mass / 1000.0)));
    vec![one("Length", format!("{long:.1} m")), one("Width", format!("{wide:.1} m")).help("Landed: its wings or its pods in."), one("Height", tall), mass]
}
fn fast(f: &Flight) -> Vec<Row> {
    let most = f.high[2];
    let from = f.high[0] + f.high[1] * (most - 1.0);
    let at = |up: f64| plain(f.open.forward * well_at(up, f));
    vec![
        two("Ahead", both(f, "m/s", |l| l.forward)).help("Near the ground."),
        two("Higher up", [format!("up to {} times, from {} m", plain(most), plain(from)), format!("{} m/s at 1 km, {} at 10 km", at(1_000.0), at(10_000.0))])
            .help("How fast it goes ahead then: the higher over the ground, the faster."),
        two("Back", both(f, "m/s", |l| l.back)),
        two("Up", both(f, "m/s", |l| l.up)),
        two("Down", both(f, "m/s", |l| l.down)),
        two("Aside", both(f, "m/s", |l| l.side)),
        two("Least speed", ["none".into(), or_none(f.least, "m/s")]),
    ]
}
fn speeds_up(f: &Flight, goes: Option<&Goes>) -> Vec<Row> {
    let Some(g) = goes else { return vec![one("Being flown", "…".into())] };
    let mut all =
        vec![one("At the most", format!("{} m/s²", plain(g.hardest))), one("0 to full speed", format!("{:.1} s", g.full)).help("Flying near the ground, to 95 % of its most.")];
    if f.builds[0].is_finite() {
        all.insert(0, one("From rest", format!("{} m/s²", plain(f.builds[0]))));
    }
    if let Some(s) = g.hundred {
        all.insert(all.len() - 1, one("0 to 100 m/s", format!("{s:.1} s")));
    }
    let [s, m] = g.stops;
    let stops = one("Full speed to a stop", format!("{s:.1} s, over {:.1} km", m / 1000.0));
    all.extend([
        one("Slows by", format!("{} m/s² at the most", plain(g.slows))),
        stops.help("Its throttle let go. A ship that keeps a least speed in flight mode is told as if it had none."),
        one("Hover, 0 to full speed", format!("{:.1} s", g.hover)),
    ]);
    all
}
fn turns(f: &Flight) -> Vec<Row> {
    vec![
        two("To a side", both(f, "°/s", |l| l.yaw)).help("The faster it flies, the less it turns."),
        two("Nose up, down", both(f, "°/s", |l| l.pitch)),
        two("Rolls", both(f, "°/s", |l| l.roll)),
    ]
}
fn aboard(of: Craft) -> Vec<Row> {
    let (s, seats) = (of.spec(), of.seats());
    let crew = if seats.iter().filter(|p| flies(p)).count() > 1 { "Pilot, co-pilot" } else { "Pilot" };
    let rooms: Vec<String> = s.plan.airs.rooms.iter().map(|r| format!("{} {} m³", r.name, plain(r.holds))).collect();
    vec![one("Crew", crew.into()), one("Seats", seats.len().to_string()), one("Rooms", rooms.join(", ")).help("The air each holds.")]
}
fn takes(of: Craft) -> Vec<Row> {
    let s = of.spec();
    let time = |name, t: f64| one(name, format!("{t:.1} s"));
    let mut all = vec![time(if of == Craft::Jumper { "Pods out" } else { "Wings out" }, s.shape.pods[0])];
    match &s.rooms {
        Some(r) => {
            all.push(time("Landing gear", r.gear.0[0]));
            all.extend(r.doors.iter().map(|d| time(if d.name == "hatch" { "Hatch" } else { "Hold door" }, d.time[0])));
        }
        None => all.extend([time("Ramp", forms::jumper::ramp::SECONDS), time("Cabin door", forms::jumper::bulkhead::DOORS[0])]),
    }
    all.push(time("Power up", s.flight.power_up));
    all
}
/// What the ship has: in the game, and in the show alone. (A new ship: its own list here, the compiler asks for it.)
fn has(of: Craft) -> Vec<Row> {
    let show = |name, words| Row { name, told: Told::Show(words), help: "" };
    match of {
        Craft::Jumper => vec![
            one("Engines", "Two drive pods".into()),
            show("Sensors", "Life signs"),
            show("Hides by", "Cloaking device"),
            show("Weapons", "Six drones"),
            show("Other", "Dials the gate from its seat"),
        ],
        // (The sheet the owner sent, 2026-12-29: tag `Tel'tak`, "teltak specifications".)
        Craft::Teltak => vec![
            one("Engines", "Sublight engines".into()),
            show("Hyperdrive", "Goa'uld, between the stars"),
            show("Power", "Naquadah generator"),
            show("Shields", "Goa'uld shields"),
            show("Sensors", "Goa'uld sensors"),
            show("Hides by", "Cloaking device"),
            show("Weapons", "None; staff cannons once added"),
            show("Passengers", "25 at the most"),
            show("Cargo", "35 t"),
            show("Other", "Transport rings, escape pods, self-destruct").help("Its pods and its rings' plate are in its rooms, to look at only."),
        ],
    }
}
/// All of it.
pub fn sheet(of: Craft, flying: Option<[f64; 3]>, goes: Option<&Goes>) -> Sheet {
    let f = of.flight();
    let light = one("At the most", format!("{} times light", plain((cruise(f) / 100.0).round() * 100.0))).help("Far from every star and world; less near one.");
    vec![
        ("Its size", size(of, flying)),
        ("How fast", fast(f)),
        ("In space", vec![light]),
        ("How it speeds up", speeds_up(f, goes)),
        ("How fast it turns", turns(f)),
        ("What it has", has(of)),
        ("Aboard", aboard(of)),
        ("How long it takes", takes(of)),
    ]
}
/// Its flight as its page tells it, till its numbers can be moved there.
pub fn feels(of: Craft) -> Vec<Row> {
    let f = of.flight();
    let mut all = vec![
        one("Trails its nose", format!("{} s", f.trails)).help("How late its path follows where its nose points."),
        one("Comes to a mode", format!("{} m/s³", plain(f.shifts))).help("How sharply it goes from one mode to the other: low is soft."),
        one("Off the ground", if f.avoids { "keeps itself off it" } else { "goes where it is flown" }.into()),
    ];
    if f.builds[0].is_finite() {
        all.push(one("Speeds up from rest", format!("{} m/s²", plain(f.builds[0]))).help("How hard it speeds up from standing still."));
    }
    all
}
/// How it is seen from outside, beside the jumper.
pub fn outside(of: Craft) -> Vec<Row> {
    let o = &of.spec().outside;
    vec![
        one("How far", format!("{:.0} %", 100.0 * o.far)).help("How far behind it the camera stands, the jumper's way being 100 %."),
        one("How high it looks", format!("{:.0} %", 100.0 * o.low)).help("Where the ship is in the window: under 0, over its middle. The jumper's way is 100 %."),
        one("Looks down", format!("{:.0}°", o.down.to_degrees())).help("How much farther down the camera looks at it: under 0, up."),
    ]
}

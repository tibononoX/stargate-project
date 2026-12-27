//! What the Model Viewer shows (docs/ascended-editor-plan/06-the-model-viewer.md; the owner, 2026-12-22: "Port the 3D viewer model into the new AE"):
//! the game's own models, each with the views to see it from, how near and how far one can go. The views are the web's (`tuner/models/ModelViewer.tsx`),
//! told in the model's own frame, its front to +z; those of the jumper that show a part ask it out.
pub mod facts;
pub mod shown;
mod teltak;

use draw::layers::Layer;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Model {
    Gate,
    Dhd,
    Jumper,
    Teltak,
    Man,
    Thing,
}
/// What of the jumper a view asks for: flying, its pods out, its ramp down, its weapon bays out; none, left as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asks {
    pub flying: Option<bool>,
    pub pods: Option<bool>,
    pub ramp: Option<bool>,
    pub weapons: Option<bool>,
}
/// A view: its name, how far round it (0: its front) and how high, degrees, how far off, m, the place looked at in its own frame, m.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub name: &'static str,
    pub round: f64,
    pub lift: f64,
    pub far: f64,
    pub at: [f64; 3],
    pub asks: Asks,
    /// So high a view, degrees, as from where somebody's eye is in the game; else through the longer lens.
    pub high: Option<f64>,
}
const AS_IT_IS: Asks = Asks { flying: None, pods: None, ramp: None, weapons: None };
// (What a view shows of it out, the rest that would hide it in.)
const RAMP: Asks = Asks { flying: Some(false), pods: Some(false), ramp: Some(true), weapons: Some(false) };
const PODS: Asks = Asks { flying: Some(true), pods: Some(true), ramp: Some(false), weapons: Some(false) };
const PODS_IN: Asks = Asks { pods: Some(false), ramp: Some(false), weapons: Some(false), ..AS_IT_IS };
const FLYING: Asks = Asks { flying: Some(true), ramp: Some(false), ..AS_IT_IS };
const WEAPONS: Asks = Asks { pods: Some(false), ramp: Some(false), weapons: Some(true), ..AS_IT_IS };
const fn seen(name: &'static str, [round, lift, far]: [f64; 3], at: [f64; 3], asks: Asks) -> Seen {
    Seen { name, round, lift, far, at, asks, high: None }
}
const fn view(name: &'static str, eye: [f64; 3], at: [f64; 3]) -> Seen {
    seen(name, eye, at, AS_IT_IS)
}

/// The gate's, from its middle.
const GATE: &[Seen] = &[
    view("Aslant", [32.0, 8.0, 11.0], [0.0; 3]),
    view("In front", [0.0, 0.0, 10.5], [0.0; 3]),
    view("Its side", [90.0, 0.0, 10.5], [0.0; 3]),
    view("Behind", [180.0, 0.0, 10.5], [0.0; 3]),
    view("The top chevron", [0.0, -14.0, 2.0], [0.0, 3.1, 0.2]),
    view("A shoulder", [24.0, 12.0, 1.5], [0.5, 3.22, 0.2]),
    view("The inner side", [-90.0, 6.0, 1.5], [2.57, 0.0, 0.0]),
    view("The ring", [-8.0, 4.0, 1.7], [0.0, 2.75, 0.1]),
];
/// The DHD's, from its head's middle.
const DHD: &[Seen] = &[
    view("Aslant", [28.0, 24.0, 2.6], [0.0, -0.28, 0.0]),
    view("In front", [0.0, 10.0, 2.5], [0.0, -0.28, 0.0]),
    view("Behind", [180.0, 14.0, 2.6], [0.0, -0.28, 0.0]),
    view("Its keys", [0.0, 58.0, 1.1], [0.0; 3]),
];
/// The man's, from his feet.
const MAN: &[Seen] =
    &[view("Aslant", [24.0, 4.0, 3.4], [0.0, 0.95, 0.0]), view("Behind", [180.0, 4.0, 3.4], [0.0, 0.95, 0.0]), view("His face", [14.0, 0.0, 0.8], [0.0, 1.68, 0.0])];
/// The jumper's, from its floor's middle, its nose to +z, its port side to +x.
const JUMPER: &[Seen] = &[
    view("Aslant", [38.0, 16.0, 15.0], [0.0, 1.4, 0.0]),
    view("In front", [0.0, 10.0, 11.0], [0.0, 1.5, 2.0]),
    view("Its side", [90.0, 3.0, 14.0], [0.0, 1.5, 0.0]),
    view("Behind", [180.0, 8.0, 10.0], [0.0, 1.5, -2.5]),
    view("Behind, aslant", [148.0, 14.0, 14.0], [0.0, 1.4, 0.0]),
    seen("Its ramp", [152.0, 9.0, 8.0], [0.0, 0.9, -3.6], RAMP),
    seen("Up its ramp", [180.0, 2.0, 4.2], [0.0, 1.3, -1.8], RAMP),
    view("Its cockpit", [14.0, 30.0, 2.6], [-0.1, 0.85, 1.0]),
    view("Inside, to its window", [179.0, -1.5, 3.0], [0.03, 1.5, 2.85]),
    view("Inside, the wall that leans", [-29.0, 16.0, 2.5], [0.55, 1.0, -0.2]),
    view("Inside, its aft cabin", [-140.0, 10.0, 2.3], [0.75, 0.95, 0.0]),
    view("From above", [0.0, 72.0, 15.0], [0.0, 1.5, 0.5]),
    view("The windshield", [20.0, 38.0, 5.5], [0.0, 1.9, 2.6]),
    seen("A pod, in", [100.0, 6.0, 7.0], [1.8, 1.2, -1.5], PODS_IN),
    seen("A pod, out", [122.0, 17.0, 8.5], [2.1, 0.6, -1.5], PODS),
    seen("How a pod is held", [58.0, 38.0, 6.5], [2.4, 0.4, -1.3], PODS),
    seen("Its engines, from behind", [168.0, 7.0, 10.5], [0.0, 0.9, -2.2], PODS),
    seen("A weapon bay, out", [26.0, 14.0, 2.8], [1.95, 1.05, 1.1], WEAPONS),
    seen("Its drones, from behind", [160.0, 24.0, 2.4], [2.2, 0.9, 0.9], WEAPONS),
    seen("From under", [150.0, -9.0, 16.0], [0.0, 1.5, 0.0], FLYING),
    seen("Its belly", [-40.0, -28.0, 4.6], [0.0, -0.1, 1.6], FLYING),
];
/// The Tel'tak's, from its wings' foot under its middle, its nose to +z, its port side to +x: in flight, its wings out, unless it says otherwise.
const TELTAK: &[Seen] = &[
    aloft("Aslant", [42.0, 16.0, 42.2], [0.0, 4.9, 0.0]),
    aloft("In front", [0.0, 6.0, 32.7], [0.0, 4.9, 1.4]),
    aloft("Its side", [90.0, 3.0, 38.1], [0.0, 5.2, 0.0]),
    aloft("Behind", [180.0, 10.0, 34.0], [0.0, 5.2, -2.7]),
    aloft("Behind, aslant", [142.0, 26.0, 39.5], [0.0, 4.6, -1.4]),
    aloft("From above", [0.0, 78.0, 43.6], [0.0, 4.1, 0.0]),
    aloft("From under", [36.0, -24.0, 35.4], [0.0, 3.3, 0.0]),
    landed("Landed, its hatch open", [-52.0, 9.0, 31.3], [0.0, 4.1, 0.7], true),
    landed("Its hatch", [-68.0, 6.0, 8.2], [-3.5, 3.1, 3.0], true),
    landed("Its hatch, shut", [-68.0, 6.0, 8.2], [-3.5, 3.1, 3.0], false),
    landed("Landed, its port side", [66.0, 6.0, 19.1], [2.7, 3.5, 0.8], false),
    landed("Landed, from behind", [-142.0, 5.0, 23.1], [-1.4, 3.5, -2.7], false),
    aloft("Its windshield", [28.0, 20.0, 9.5], [0.4, 5.0, 9.0]),
    aloft("Its nose", [62.0, 7.0, 13.4], [0.9, 3.8, 7.4]),
    aloft("Its brow", [58.0, 26.0, 12.9], [2.2, 5.4, 4.6]),
    aloft("Its gold, close up", [82.0, 22.0, 6.8], [3.7, 5.9, -1.6]),
    aloft("Its back, close up", [180.0, 14.0, 10.2], [0.0, 6.8, -8.2]),
    aloft("A wing", [62.0, 30.0, 12.2], [6.8, 1.2, -0.8]),
    landed("Its cockpit", [177.0, 7.0, 3.2], [0.0, 4.85, 9.2], false),
    // (The pilot's eye, to starboard, the copilot's seat to port: a hand's breadth inward of the seat's middle, level: from -0.449, 4.963, 9.121.)
    Seen { high: Some(53.0), ..aloft("From its pilot's seat", [180.0, -0.5, 0.4], [-0.449, 4.966, 9.521]) },
    landed("Its cockpit, from in front", [0.0, 15.0, 3.3], [0.0, 4.05, 6.5], false),
    landed("A red ball", [212.0, 34.0, 0.75], [0.58, 4.24, 9.77], false),
    landed("Its console", [190.0, 18.0, 2.1], [0.0, 4.35, 7.1], false),
    landed("Its pod room, from its cockpit", [0.0, 20.0, 5.6], [0.0, 3.2, 0.3], true),
    landed("Its pod room, to its cockpit", [180.0, -3.0, 4.2], [0.0, 3.9, 4.6], true),
    landed("Its pod room, from the hatch", [-60.0, 10.0, 3.1], [1.0, 3.1, 1.4], true),
    landed("Its pods", [25.0, 9.0, 3.8], [-1.4, 3.1, 0.5], true),
    landed("Its hatch, from within", [96.0, 7.5, 4.5], [-2.2, 3.0, 2.94], true),
    landed("Across from its hatch", [-84.0, 6.0, 3.6], [2.2, 3.0, 2.94], false),
    landed("Its hold", [2.0, 21.0, 3.3], [-0.1, 2.7, -3.0], true),
    landed("Its hold, its door shut", [-164.0, 9.7, 4.15], [-0.1, 3.0, 0.05], false),
    landed("Its writing", [77.0, 6.0, 1.8], [-2.65, 2.9, -2.3], false),
];
const fn aloft(name: &'static str, [round, lift, far]: [f64; 3], at: [f64; 3]) -> Seen {
    seen(name, [round, lift, far], at, Asks { flying: Some(true), pods: Some(true), ramp: Some(false), weapons: Some(false) })
}
const fn landed(name: &'static str, [round, lift, far]: [f64; 3], at: [f64; 3], hatch: bool) -> Seen {
    seen(name, [round, lift, far], at, Asks { flying: Some(false), pods: Some(false), ramp: Some(hatch), weapons: Some(hatch) })
}
/// A thing's, from its ball's middle, in its ball's radii (`shown::Shown::aim`).
const THING: &[Seen] = &[
    view("Aslant", [30.0, 14.0, 3.4], [0.0; 3]),
    view("In front", [0.0, 6.0, 3.4], [0.0; 3]),
    view("Close up", [30.0, 24.0, 1.7], [0.0; 3]),
    view("From above", [0.0, 70.0, 3.6], [0.0; 3]),
];

impl Model {
    pub const ALL: [Model; 6] = [Model::Gate, Model::Dhd, Model::Jumper, Model::Teltak, Model::Man, Model::Thing];
    pub fn name(self) -> &'static str {
        match self {
            Model::Gate => "The gate",
            Model::Dhd => "The DHD",
            Model::Jumper => "The puddle jumper",
            Model::Teltak => "The Tel'tak",
            Model::Man => "The man",
            Model::Thing => "A rock or a small plant",
        }
    }
    pub fn views(self) -> &'static [Seen] {
        match self {
            Model::Gate => GATE,
            Model::Dhd => DHD,
            Model::Jumper => JUMPER,
            Model::Teltak => TELTAK,
            Model::Man => MAN,
            Model::Thing => THING,
        }
    }
    /// How near and how far one can go, m.
    pub fn reach(self) -> [f64; 2] {
        match self {
            Model::Gate => [0.4, 40.0],
            Model::Dhd | Model::Man => [0.4, 12.0],
            Model::Jumper => [0.4, 60.0],
            Model::Teltak => [0.4, 120.0],
            Model::Thing => [0.1, 30.0],
        }
    }
    /// The frame's layers it is drawn by.
    pub fn layers(self) -> &'static [Layer] {
        match self {
            Model::Gate => &[Layer::Gate],
            Model::Dhd => &[Layer::Dhd],
            Model::Jumper | Model::Teltak => &[Layer::Jumper],
            Model::Man => &[Layer::Person],
            Model::Thing => &[Layer::Rocks, Layer::Plants],
        }
    }
}

/// The kinds of things a world has, each its number and its name in plain words, as the land's rules call that number ("Rock 2", "Grey shrub"); none till
/// they are made.
pub fn kinds(view: &crate::view::View) -> Vec<(usize, String)> {
    (0..forms::things::MANY).filter(|k| facts::Thing::of(view, *k).is_some()).map(|k| (k, plain(forms::things::name(k)))).collect()
}
pub fn plain(name: &str) -> String {
    let mut out = crate::families::rows::words(name);
    if let Some(k) = out.find(|c: char| c.is_ascii_digit()) {
        out.insert(k, ' ');
    }
    out[..1].to_uppercase() + &out[1..]
}

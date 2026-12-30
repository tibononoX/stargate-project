//! What the Model Viewer shows (docs/ascended-editor-plan/06-the-model-viewer.md; the owner, 2026-12-22: "Port the 3D viewer model into the new AE"):
//! the game's own models, each with the views to see it from, how near and how far one can go. The views are the web's (`tuner/models/ModelViewer.tsx`),
//! told in the model's own frame, its front to +z; those of the jumper that show a part ask it out.
pub mod facts;
pub mod shown;
mod teltak;

use draw::layers::Layer;
use sim::craft::Craft;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Model {
    Gate,
    Dhd,
    Jumper,
    Teltak,
    Man,
    Woman,
    Thing,
}
/// What of the jumper a view asks for: flying, its pods out, its ramp down, its weapon bays out; of the Tel'tak, its landing gear out, its console's hood open; none, left as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asks {
    pub flying: Option<bool>,
    pub pods: Option<bool>,
    pub ramp: Option<bool>,
    pub weapons: Option<bool>,
    pub gear: Option<bool>,
    pub hood: Option<bool>,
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
const AS_IT_IS: Asks = Asks { flying: None, pods: None, ramp: None, weapons: None, gear: None, hood: None };
// (What a view shows of it out, the rest that would hide it in.)
const RAMP: Asks = Asks { flying: Some(false), pods: Some(false), ramp: Some(true), weapons: Some(false), gear: None, hood: None };
const PODS: Asks = Asks { flying: Some(true), pods: Some(true), ramp: Some(false), weapons: Some(false), gear: None, hood: None };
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
    &[
        view("Aslant", [24.0, 4.0, 3.4], [0.0, 0.95, 0.0]),
        view("Behind", [180.0, 4.0, 3.4], [0.0, 0.95, 0.0]),
        view("His face", [14.0, 0.0, 0.8], [0.0, 1.71, 0.0]),
        view("In front", [0.0, 2.0, 3.4], [0.0, 0.95, 0.0]),
        view("His side", [90.0, 2.0, 3.4], [0.0, 0.95, 0.0]),
        view("A hand", [62.0, 4.0, 0.7], [0.26, 0.84, 0.04]),
    ];
const WOMAN: &[Seen] = &[
    view("Aslant", [24.0, 4.0, 3.2], [0.0, 0.88, 0.0]),
    view("Behind", [180.0, 4.0, 3.2], [0.0, 0.88, 0.0]),
    view("Her face", [14.0, 0.0, 0.8], [0.0, 1.6, 0.0]),
    view("In front", [0.0, 2.0, 3.2], [0.0, 0.88, 0.0]),
    view("Her side", [90.0, 2.0, 3.2], [0.0, 0.88, 0.0]),
    view("A hand", [62.0, 4.0, 0.7], [0.25, 0.78, 0.04]),
];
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
    aloft("Aslant", [42.0, 16.0, 41.436], [0.0, 4.809, 0.0]),
    aloft("In front", [0.0, 6.0, 32.105], [0.0, 4.809, 1.376]),
    aloft("Its side", [90.0, 3.0, 37.405], [0.0, 5.104, 0.0]),
    aloft("Behind", [180.0, 10.0, 33.383], [0.0, 5.104, -2.655]),
    aloft("Behind, aslant", [142.0, 26.0, 38.782], [0.0, 4.514, -1.376]),
    aloft("From above", [0.0, 78.0, 42.804], [0.0, 4.022, 0.0]),
    aloft("From under", [36.0, -24.0, 34.76], [0.0, 3.236, 0.0]),
    landed("Landed, its hatch open", [-52.0, 9.0, 30.729], [0.0, 4.022, 0.688], true),
    landed("Its hatch", [-68.0, 6.0, 8.053], [-3.84, 3.41, 3.3], true),
    seen("Its hatch, shut", [-68.0, 6.0, 8.053], [-3.84, 3.41, 3.3], Asks { flying: Some(false), gear: Some(true), ..PODS_IN }),
    seen("Its landing gear in", [-68.0, 6.0, 8.053], [-3.84, 3.41, 3.3], Asks { flying: Some(true), gear: Some(false), ..PODS_IN }),
    landed("Landed, its port side", [66.0, 6.0, 18.752], [2.655, 3.432, 0.787], false),
    landed("Landed, from behind", [-142.0, 5.0, 22.684], [-1.376, 3.432, -2.655], false),
    aloft("Its windshield", [28.0, 20.0, 9.331], [0.393, 3.724, 9.004]),
    aloft("Its nose", [62.0, 7.0, 13.157], [0.885, 2.656, 7.352]),
    aloft("Its brow", [58.0, 26.0, 12.665], [2.163, 4.418, 4.716]),
    aloft("Its gold, close up", [82.0, 22.0, 6.677], [3.629, 5.792, -1.573]),
    aloft("Its back, close up", [180.0, 14.0, 10.01], [0.0, 6.677, -8.053]),
    aloft("A wing", [62.0, 30.0, 11.977], [6.677, 1.18, -0.787]),
    landed("Its cockpit", [177.0, 7.0, 3.146], [0.0, 3.481, 9.062], false),
    // (The pilot's eye, to starboard, the copilot's seat to port: a hand's breadth inward of the seat's middle, level: from -0.441, 3.59, 8.981.)
    Seen { high: Some(53.0), ..aloft("From its pilot's seat", [180.0, -0.5, 0.4], [-0.441, 3.593, 9.381]) },
    landed("Its cockpit, from in front", [0.0, 15.0, 3.236], [0.0, 2.694, 6.408], false),
    landed("A red ball", [212.0, 34.0, 0.733], [0.572, 2.882, 9.616], false),
    landed("Its console", [190.0, 18.0, 2.065], [0.0, 2.989, 6.998], false),
    seen("Under its hood", [196.0, 38.0, 0.78], [0.0, 3.06, 7.65], Asks { hood: Some(true), gear: Some(true), ..PODS_IN }),
    landed("Its green ball", [-22.0, 33.0, 0.86], [0.0, 3.07, 7.62], false),
    landed("Its hold's door", [8.0, 4.0, 2.6], [-0.1, 3.0, 0.1], false),
    landed("Its hatch's panel", [84.0, 3.0, 0.62], [-2.66, 3.244, 1.672], false),
    landed("Its hold door's panel", [70.0, 3.0, 0.56], [-0.44, 3.344, 0.146], false),
    landed("Its cockpit, from behind its console", [180.0, -3.0, 3.1], [0.0, 3.45, 7.9], false),
    landed("Its pod room, from its cockpit", [0.0, 11.0, 4.6], [0.0, 3.146, 0.295], true),
    landed("Its pod room, to its cockpit", [180.0, -3.0, 4.12], [0.0, 3.048, 4.54], true),
    landed("Its pod room, from the hatch", [-60.0, 10.0, 3.048], [0.983, 3.048, 1.376], true),
    landed("Its pods", [25.0, 9.0, 3.727], [-1.376, 3.048, 0.492], true),
    landed("An open pod", [6.0, 2.0, 2.145], [1.108, 3.084, 0.536], true),
    landed("Its hatch, from within", [96.0, 7.5, 4.415], [-2.42, 3.3, 3.23], true),
    landed("Its port wall", [-84.0, 6.0, 3.53], [2.42, 3.3, 3.23], false),
    landed("Its hold", [2.0, 21.0, 3.236], [-0.098, 2.655, -2.95], true),
    landed("Its hold, its door shut", [-164.0, 9.7, 4.076], [-0.098, 2.95, 0.045], false),
    landed("Its writing", [77.0, 6.0, 1.77], [-2.601, 2.851, -2.261], false),
];
const fn aloft(name: &'static str, [round, lift, far]: [f64; 3], at: [f64; 3]) -> Seen {
    seen(name, [round, lift, far], at, Asks { gear: Some(false), ..PODS })
}
const fn landed(name: &'static str, [round, lift, far]: [f64; 3], at: [f64; 3], hatch: bool) -> Seen {
    seen(name, [round, lift, far], at, Asks { flying: Some(false), pods: Some(false), ramp: Some(hatch), weapons: Some(hatch), gear: Some(true), hood: Some(false) })
}
/// A thing's, from its ball's middle, in its ball's radii (`shown::Shown::aim`).
const THING: &[Seen] = &[
    view("Aslant", [30.0, 14.0, 3.4], [0.0; 3]),
    view("In front", [0.0, 6.0, 3.4], [0.0; 3]),
    view("Close up", [30.0, 24.0, 1.7], [0.0; 3]),
    view("From above", [0.0, 70.0, 3.6], [0.0; 3]),
];

impl Model {
    pub const ALL: [Model; 7] = [Model::Gate, Model::Dhd, Model::Jumper, Model::Teltak, Model::Man, Model::Woman, Model::Thing];
    /// A ship's.
    pub fn of(ship: Craft) -> Model {
        match ship {
            Craft::Jumper => Model::Jumper,
            Craft::Teltak => Model::Teltak,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Model::Gate => "The gate",
            Model::Dhd => "The DHD",
            Model::Jumper => "The puddle jumper",
            Model::Teltak => "The Tel'tak",
            Model::Man => "The man",
            Model::Woman => "The woman",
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
            Model::Woman => WOMAN,
            Model::Thing => THING,
        }
    }
    /// How near and how far one can go, m.
    pub fn reach(self) -> [f64; 2] {
        match self {
            Model::Gate => [0.4, 40.0],
            Model::Dhd | Model::Man | Model::Woman => [0.4, 12.0],
            Model::Jumper => [0.4, 60.0],
            Model::Teltak => [0.4, 120.0],
            Model::Thing => [0.1, 30.0],
        }
    }
    /// Whether it is a person; the one it is comes in the place of the other.
    pub fn walks(self, view: &mut crate::view::View) -> bool {
        use sim::person::holds::Figure;
        let who = match self {
            Model::Man => Figure::Man,
            Model::Woman => Figure::Woman,
            _ => return false,
        };
        view.flown.walking.plays(who);
        true
    }
    /// The frame's layers it is drawn by.
    pub fn layers(self) -> &'static [Layer] {
        match self {
            Model::Gate => &[Layer::Gate],
            Model::Dhd => &[Layer::Dhd],
            Model::Jumper | Model::Teltak => &[Layer::Jumper],
            Model::Man | Model::Woman => &[Layer::Person],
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

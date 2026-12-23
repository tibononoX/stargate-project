//! How the views are lit and which of their layers are drawn (the Light and layers tab, `editor::light`; docs/ascended-editor-plan/02-the-program.md
//! §6, phase A4): told to every view each frame (`Views::lit`), so that a lamp turned with the eye follows it. Only the frame's numbers and the frame's
//! programs drawn change: no shader's text, no program made again.
use draw::layers::Layers;
use serde_json::{Value, json};
use world::moment::Lamp;

/// The lamp's colours: white, a bulb's, daylight's, the shade's.
pub const COLOURS: [(&str, [f64; 3]); 4] =
    [("White", [1.0, 1.0, 1.0]), ("Warm, a bulb's (3,000 K)", [1.0, 0.71, 0.42]), ("Daylight (5,500 K)", [1.0, 0.93, 0.87]), ("Cool, the shade's (8,000 K)", [0.79, 0.85, 1.0])];
/// From the eye, as the web's tree maker had its light: so far to the eye's left of the way back to it, degrees.
pub const FROM_EYE: f64 = 35.0;
/// Its strength's range.
pub const STRENGTH: [f64; 2] = [0.02, 4.0];

/// The lamp as asked: lit or not, its way (from the eye, or turned by hand: degrees round the chart from its +z, and up), its colour (`COLOURS`), its
/// strength (1, its star's light above its air), its sky's light its own, its shadows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamped {
    pub on: bool,
    pub from_eye: bool,
    pub turn: f64,
    pub high: f64,
    pub colour: usize,
    pub strength: f64,
    pub sky: bool,
    pub shadows: bool,
}
impl Default for Lamped {
    fn default() -> Lamped {
        Lamped { on: false, from_eye: true, turn: 0.0, high: 48.0, colour: 0, strength: 1.0, sky: true, shadows: false }
    }
}
impl Lamped {
    /// The lamp it is, for an eye turned so (`At::yaw`, radians); none while unlit.
    pub fn lamp(&self, yaw: f64) -> Option<Lamp> {
        if !self.on {
            return None;
        }
        // (The way back to the eye is at its turn; the eye's left FROM_EYE less.)
        let turn = if self.from_eye { yaw - FROM_EYE.to_radians() } else { self.turn.to_radians() };
        let high = self.high.clamp(5.0, 90.0).to_radians();
        let way = [high.cos() * turn.sin(), high.sin(), high.cos() * turn.cos()];
        let colour = COLOURS.get(self.colour).map_or([1.0; 3], |c| c.1);
        Some(Lamp { way, colour, strength: self.strength.clamp(STRENGTH[0], STRENGTH[1]), sky: self.sky, shadows: self.shadows })
    }
}

/// What the views are told: the layers hidden; the northern lights, the shadows of what stands, the hills' shadow drawn; the weather held clear or as
/// its world has it (none: as the editor started); the lamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub hidden: u32,
    pub northern: bool,
    pub shadows: bool,
    pub hills: bool,
    pub clear: Option<bool>,
    pub lamp: Lamped,
}
impl Default for Lit {
    fn default() -> Lit {
        Lit { hidden: 0, northern: true, shadows: true, hills: true, clear: None, lamp: Lamped::default() }
    }
}
impl Lit {
    /// As kept in the editor's state.
    pub fn kept(&self) -> Value {
        let l = &self.lamp;
        json!({ "hidden": self.hidden, "northern": self.northern, "shadows": self.shadows, "hills": self.hills, "clear": self.clear,
            "lamp": { "on": l.on, "fromEye": l.from_eye, "turn": l.turn, "high": l.high, "colour": l.colour, "strength": l.strength, "sky": l.sky, "shadows": l.shadows } })
    }
    /// Read back from it: what is not there as by default.
    pub fn of(v: Option<&Value>) -> Lit {
        let d = Lit::default();
        let Some(v) = v else { return d };
        let yes = |v: &Value, k: &str, or: bool| v.get(k).and_then(Value::as_bool).unwrap_or(or);
        let num = |v: &Value, k: &str, or: f64| v.get(k).and_then(Value::as_f64).unwrap_or(or);
        let (l, dl) = (v.get("lamp").cloned().unwrap_or(Value::Null), d.lamp);
        Lit {
            hidden: v.get("hidden").and_then(Value::as_u64).map_or(0, |h| h as u32),
            northern: yes(v, "northern", true),
            shadows: yes(v, "shadows", true),
            hills: yes(v, "hills", true),
            clear: v.get("clear").and_then(Value::as_bool),
            lamp: Lamped {
                on: yes(&l, "on", dl.on),
                from_eye: yes(&l, "fromEye", dl.from_eye),
                turn: num(&l, "turn", dl.turn),
                high: num(&l, "high", dl.high),
                colour: l.get("colour").and_then(Value::as_u64).map_or(0, |c| (c as usize).min(COLOURS.len() - 1)),
                strength: num(&l, "strength", dl.strength),
                sky: yes(&l, "sky", dl.sky),
                shadows: yes(&l, "shadows", dl.shadows),
            },
        }
    }
    pub fn layers(&self) -> Layers {
        Layers(self.hidden)
    }
    /// Told to a view, from its next frame.
    pub fn told(&self, v: &mut crate::view::View) {
        v.scene.hide(self.layers());
        v.flown.shadows = self.shadows;
        if let Some(clear) = self.clear {
            v.flown.hold_clear(clear);
        }
        let yaw = v.flown.at.yaw;
        let light = &mut v.flown.over.light;
        (light.no_northern, light.no_hills, light.lamp) = (!self.northern, !self.hills, self.lamp.lamp(yaw));
    }
}

//! The puddle jumper drawn where it is (`forms::jumper`): its model at the level of detail its size on the screen asks for, given to the scene
//! once a level; each frame today's draw list (`told::Room`: its own picture from the sun when that has changed, its shadow in the sun's near
//! map, its solid parts, its panes, its glows) laid in the scene's blocks, a block a draw.
use draw::scene::Scene;
use draw::ship::Onto;
use forms::jumper::hull::{Jumper, level_for, make_jumper};
use forms::jumper::mesh::indexed;
use forms::jumper::shape::SHAPE;
use forms::jumper::told::{Eye, Look, Parked, Part, Pass, Room, Step, WorldLight, glows, head_glow};

use crate::card::Card;

/// How it is seen this frame: the eye on the chart, its axes there (right, up, back), a metre's pixels a metre away, the window.
pub struct Seen {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub px: f64,
    pub size: (f64, f64),
}
pub struct Shipped {
    made: [Option<Jumper>; 4],
    given: [bool; 4],
    level: usize,
    room: Room,
}
impl Default for Shipped {
    fn default() -> Shipped {
        Shipped { made: Default::default(), given: [false; 4], level: 3, room: Room::new() }
    }
}
/// A mesh's own number among the scene's: its level's hundred, then its part.
fn number(level: usize, part: Part) -> usize {
    100 * level
        + match part {
            Part::Outside => 0,
            Part::Fore => 1,
            Part::Aft => 2,
            Part::Ramp => 3,
            Part::Glass => 4,
            Part::Pod(k) => 10 + k,
            Part::Leaf(k) => 40 + k,
            Part::Weapon(k) => 50 + k,
            Part::Glow(k) => 60 + k,
            Part::HeadGlow => 70,
        }
}
/// Its meshes as the card is given them, by their numbers.
fn meshes(level: usize, j: &Jumper) -> Vec<(usize, Vec<f32>, Vec<u32>)> {
    let mut all: Vec<(Part, &[f32])> = vec![(Part::Outside, &j.outside), (Part::Fore, &j.fore), (Part::Aft, &j.aft), (Part::Ramp, &j.ramp), (Part::Glass, &j.glass)];
    all.extend(j.pods.iter().enumerate().map(|(k, p)| (Part::Pod(k), &p.data[..])));
    all.extend(j.leaves.iter().enumerate().map(|(k, l)| (Part::Leaf(k), &l.data[..])));
    all.extend(j.weapons.iter().enumerate().map(|(k, w)| (Part::Weapon(k), &w.data[..])));
    let (glows, head) = (glows(), head_glow());
    all.extend(glows.iter().enumerate().map(|(k, g)| (Part::Glow(k), &g[..])));
    all.push((Part::HeadGlow, &head));
    all.into_iter().map(|(part, data)| { let (c, t) = indexed(data); (number(level, part), c, t) }).collect()
}
/// Today's view matrix, columns first: from the chart to the window, by the eye's place and axes and a metre's pixels a metre off.
fn see_of(s: &Seen) -> [f64; 16] {
    let [right, up, back] = s.axes;
    let (sx, sy) = (2.0 * s.px / s.size.0, 2.0 * s.px / s.size.1);
    let dot = |a: [f64; 3]| a[0] * s.eye[0] + a[1] * s.eye[1] + a[2] * s.eye[2];
    let mut m = [0.0; 16];
    for c in 0..3 {
        (m[c * 4], m[c * 4 + 1], m[c * 4 + 2], m[c * 4 + 3]) = (sx * right[c], sy * up[c], -back[c], -back[c]);
    }
    (m[12], m[13], m[14], m[15]) = (-sx * dot(right), -sy * dot(up), dot(back) - 0.2, dot(back));
    m
}

impl Shipped {
    /// A frame: where it is parked and how it is shown, the sun's way on the chart, the light where it is, the sun's near map's view (none:
    /// it casts nothing there), the eye (none: out of the view).
    #[allow(clippy::too_many_arguments)]
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, (parked, look): (&Parked, &Look), sun: [f64; 3], lit: &WorldLight, map: Option<&[f32; 16]>, seen: Option<&Seen>) -> Result<(), String> {
        let by = (&card.device, &card.queue);
        scene.ship_begun();
        if let Some(s) = seen {
            let far = (0..3).map(|k| (s.eye[k] - parked.at[k]).powi(2)).sum::<f64>().sqrt().max(0.1);
            self.level = level_for(s.px / far, self.level);
        }
        let level = self.level;
        let ship = self.made[level].get_or_insert_with(|| make_jumper(&SHAPE, level));
        if !self.given[level] || !scene.ship_has() {
            let all = meshes(level, ship);
            let given: Vec<(usize, &[f32], &[u32])> = all.iter().map(|(k, c, t)| (*k, &c[..], &t[..])).collect();
            scene.ship_put(by, &given, &vec![0; (draw::ship::GLYPHS_PX[0] * draw::ship::GLYPHS_PX[1]) as usize])?;
            self.given[level] = true;
        }
        let mut failed = None;
        let mut sun_drawn = false;
        let mut sink = |step: Step| match step {
            Step::Sun => sun_drawn = true,
            Step::Draw(pass, part, table) => {
                let (program, onto) = match pass {
                    Pass::Sun => ("shipSun", Onto::Sun),
                    Pass::Cast => ("shipShade", Onto::Cast),
                    Pass::Solid => ("ship", Onto::View),
                    Pass::Glass => ("shipGlass", Onto::View),
                    Pass::Glow => ("shipGlow", Onto::View),
                };
                if let Err(e) = scene.ship_drawn(by, program, number(level, part), table, onto) {
                    failed = Some(e);
                }
            }
            _ => {}
        };
        self.room.prepare((level, ship), parked, sun, look, &mut sink);
        if let Some(m) = map {
            self.room.cast(ship, &m.map(f64::from), &mut sink);
        }
        if let Some(s) = seen {
            let eye = Eye { at: s.eye, right: s.axes[0], up: s.axes[1] };
            self.room.draw_in(ship, &see_of(s), &eye, lit, None, &mut sink);
        }
        if let Some(e) = failed {
            return Err(e);
        }
        if sun_drawn {
            scene.ship_sent(by, Onto::Sun, true);
        }
        Ok(())
    }
}

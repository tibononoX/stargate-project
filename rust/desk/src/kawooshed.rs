//! The kawoosh of the gate one stands at, each frame while it is out: drawn into its own picture as today's is (`sim::vortex::told`), and that
//! laid over the view.
use base::bytemuck;
use draw::bound::made;
use draw::scene::Scene;
use forms::gate::told::Footing;
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::{HORIZON_RADIUS, Now};
use sim::vortex::behind::Vortex;
use sim::vortex::told::{self, By, Mesh, Room, Step, out_now, picture_size, vortex};
use sim::vortex::{Passage, VORTEX_DEFAULTS, WHEN};

use crate::card::Card;
use crate::gated::Seen;

pub struct Kawooshed {
    room: Room,
    block: Box<made::Puffs>,
    smear: Box<made::Smear>,
    /// How far it is got ready before it bursts (`readied`), and for which opening.
    ready: (f64, u8),
}
impl Default for Kawooshed {
    fn default() -> Kawooshed {
        Kawooshed { room: Room::new(), block: Box::new(bytemuck::Zeroable::zeroed()), smear: Box::new(bytemuck::Zeroable::zeroed()), ready: (0.0, 0) }
    }
}

/// The view's matrix as today's has it, columns first: from the gate's land's frame to the window, by the eye's place and axes there (right, up,
/// back) and a metre's pixels a metre off. (How deep a thing is told is not today's: nothing here reads it.)
pub fn see_of(s: &Seen) -> [f64; 16] {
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

impl Kawooshed {
    /// A frame at `beat`, the world's clock's ms: `wormhole`, the gate's passage and what shows of its opening; `seen`: how the gate is seen,
    /// none out of the view; `bent`: how the event horizon is bent. Not drawn of today's: what hides it (the gate, the sheet's place), its
    /// bubbles under the sea, its first frames' warming.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, wormhole: Option<(Passage, Option<Vortex>)>, beat: f64, seen: Option<&Seen>, bent: [f64; 3]) {
        let now = Now { ms: beat, horizon: &HORIZON_DEFAULTS, look: &VORTEX_DEFAULTS, passage: wormhole.map(|w| w.0), vortex: wormhole.and_then(|w| w.1), ripples: &[], sea: false, footing: Footing::Buried, sheen: [0.0; 2] };
        let Some(s) = seen else { return scene.kawoosh_laid(&card.queue, None) };
        let by = (&card.device, &card.queue);
        let centre = now.centre();
        let across = 2.0 * HORIZON_RADIUS * s.px / f64::hypot(f64::hypot(s.eye[0], s.eye[1] - centre), s.eye[2]).max(0.1);
        let see = see_of(s);
        let how = told::Seen { see: &see, w: s.size.0, h: s.size.1, px: s.px, across, eye: s.eye, bent, first: false };
        let Some(out) = out_now(&now) else {
            let coming = now.vortex.filter(|v| v.clear && (0.0..WHEN.burst).contains(&(now.ms - v.at)));
            let laid = coming.is_some_and(|v| self.readied(by, scene, &now, (v.at, &how)));
            return scene.kawoosh_laid(&card.queue, laid.then_some(1.0));
        };
        if !scene.kawoosh_has() {
            meshes_put(&card.device, scene);
        }
        let (block, smear) = (&mut *self.block, &mut *self.smear);
        let (mut begun, mut resolved, mut gain) = (false, false, None);
        vortex(&mut self.room, &now, Some(&out), &how, &mut |step| match step {
            Step::Begin { size } => match scene.kawoosh_begun(&card.device, [size[0] as u32, size[1] as u32]) {
                Ok(()) => begun = true,
                Err(e) => println!("the kawoosh: {e}"),
            },
            Step::Places(places) if begun => scene.kawoosh_places(by, places),
            Step::Draw(d, table) if begun => match (d.by, d.mesh) {
                (By::Vortex, Mesh::Puffs | Mesh::Body | Mesh::Tufts) => {
                    table.iter().for_each(|(name, v)| draw::kawoosh::put(block, name, v));
                    scene.kawoosh_drawn(by, block, (mesh_of(d.mesh), d.count as u32, d.instances as u32), d.colour);
                }
                (By::Blur, _) => {
                    table.iter().for_each(|(name, v)| draw::horizon::put_smear(smear, name, v));
                    scene.kawoosh_resolved(by, Some(smear));
                    resolved = true;
                }
                (By::Lay, _) => {
                    if !resolved {
                        scene.kawoosh_resolved(by, None);
                    }
                    gain = table.iter().find(|t| t.0 == "u_gain").and_then(|t| t.1.first().copied());
                }
                _ => {}
            },
            _ => {}
        });
        scene.kawoosh_laid(&card.queue, gain);
    }
    /// Got ready in the second and three quarters before it bursts, a step a frame: its meshes, its pictures at the size they will have, then all its
    /// programs used once, its picture emptied and laid over the view. All in the frame it burst in else, 0.1 to 0.3 s of it. True: its picture, empty, is to be laid.
    fn readied(&mut self, by: (&wgpu::Device, &draw::writes::Queue), scene: &mut Scene, now: &Now, (at, how): (f64, &told::Seen)) -> bool {
        if self.ready.0 != at {
            self.ready = (at, 0);
        }
        let [w, h] = picture_size(how).0.map(|s| s as u32);
        match self.ready.1 {
            0 if !scene.kawoosh_has() => meshes_put(by.0, scene),
            0 => {}
            1 if !scene.kawoosh_can() || scene.kawoosh_begun(by.0, [w, h]).is_err() => return false,
            1 => {}
            2 => {
                let block = &mut *self.block;
                if scene.kawoosh_begun(by.0, [w, h]).is_err() {
                    return false;
                }
                vortex(&mut self.room, now, None, &told::Seen { first: true, ..*how }, &mut |step| match step {
                    Step::Places(places) => scene.kawoosh_places(by, places),
                    Step::Draw(d, table) if d.by == By::Vortex && d.mesh != Mesh::Bubbles => {
                        table.iter().for_each(|(name, v)| draw::kawoosh::put(block, name, v));
                        scene.kawoosh_drawn(by, block, (mesh_of(d.mesh), d.count as u32, d.instances as u32), d.colour);
                    }
                    _ => {}
                });
                // (A whole kawoosh was drawn, by the frame's own view: none of it stays in what is laid.)
                scene.kawoosh_emptied(by);
            }
            _ => return false,
        }
        self.ready.1 += 1;
        self.ready.1 == 3
    }
}
/// Which of the scene's three meshes: puffs, body, tufts.
fn mesh_of(mesh: Mesh) -> usize {
    usize::from(mesh != Mesh::Puffs) + usize::from(mesh == Mesh::Tufts)
}
fn meshes_put(device: &wgpu::Device, scene: &mut Scene) {
    let (puffs, body, tufts) = (told::puff(), told::body(), told::tufts());
    scene.kawoosh_put(device, [(&puffs.0, &puffs.1), (&body.0, &body.1), (&tufts.0, &tufts.1)]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use forms::gate::told::{Foot, Light};
    use sim::vortex::{Kind, WHEN};

    fn seen() -> Seen {
        let light = Light { from: [0.0, 1.0, 0.0], direct: [1.0; 3], ambient: [0.2; 3] };
        Seen { eye: [0.0, 2.0, 10.0], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], px: 800.0, size: (1280.0, 720.0), light, foot: Foot { foot: [0.3; 3], high: 0.0, aged: [0.0; 3], moss: [0.3; 3] } }
    }

    #[test]
    fn what_is_straight_ahead_is_in_the_middle_of_the_view() {
        let m = see_of(&seen());
        let at = |p: [f64; 3], row: usize| m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
        assert_eq!([at([0.0, 2.0, 0.0], 0), at([0.0, 2.0, 0.0], 1), at([0.0, 2.0, 0.0], 3)], [0.0, 0.0, 10.0]);
        assert!((at([1.0, 2.0, 0.0], 0) / at([1.0, 2.0, 0.0], 3) - 2.0 * 800.0 / 1280.0 / 10.0).abs() < 1e-12, "a metre to the right, ten off");
    }

    #[test]
    fn all_the_kawoosh_is_told_has_its_place_in_its_block() {
        let (s, mut room) = (seen(), Room::new());
        let passage = Passage { kind: Kind::Opening, at: 0.0 };
        let now = Now { ms: WHEN.burst + 300.0, horizon: &HORIZON_DEFAULTS, look: &VORTEX_DEFAULTS, passage: Some(passage), vortex: Some(Vortex { at: 0.0, clear: true }), ripples: &[], sea: false, footing: Footing::Buried, sheen: [0.0; 2] };
        let out = out_now(&now).expect("it is out, 0.3 s after its burst");
        let see = see_of(&s);
        let how = told::Seen { see: &see, w: 1280.0, h: 720.0, px: s.px, across: 300.0, eye: s.eye, bent: [0.0, 0.0, 1.0], first: false };
        let (mut draws, mut laid, mut lost) = (0, 0, Vec::new());
        vortex(&mut room, &now, Some(&out), &how, &mut |step| {
            if let Step::Draw(d, table) = step {
                match d.by {
                    By::Vortex => {
                        draws += 1;
                        lost.extend(table.iter().map(|t| t.0).filter(|n| *n != "u_see" && !made::Puffs::PARTS.iter().any(|p| p.name == *n)));
                    }
                    By::Lay => laid += 1,
                    _ => {}
                }
            }
        });
        assert!(draws >= 4 && laid == 1, "its two passes, then laid: {draws}, {laid}");
        assert!(lost.is_empty(), "told, with no place in its block: {lost:?}");
    }
}

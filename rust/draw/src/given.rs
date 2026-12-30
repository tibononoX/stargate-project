use base::bytemuck::{self, Pod, Zeroable};
use base::num::as_far;
use world::given::{Lattices, World_};

use crate::bound::made::{Frame, Gate_, Mounds_, Torch_};

/// Where a view's numbers come from, by name.
pub trait Files {
    fn read(&self, name: &str) -> Result<Vec<u8>, String>;
}

pub struct Picture {
    pub name: String,
    pub format: Format,
    pub size: [u32; 3],
    pub levels: Vec<Vec<u8>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Depth,
    Colour(wgpu::TextureFormat, u32),
}

/// Four lists of four numbers: a piece's middle, its ways along and across, where it begins from the eye.
pub type Piece = [f32; 16];

/// All the card is given for a view, on the processor's side: whatever is on the card can be made again from it.
pub struct Given {
    pub size: [u32; 2],
    pub kind: String,
    pub frame: Box<Frame>,
    pub world: World_,
    pub gate: Gate_,
    pub torch: Torch_,
    pub mounds: Box<Mounds_>,
    pub lattices: Lattices,
    pub lists: Vec<(String, Vec<u8>)>,
    pub pictures: Vec<Picture>,
    pub pieces: Vec<Piece>,
    pub grid: Vec<u8>,
    pub index: Vec<u8>,
    /// How many pieces are drawn, the first `near` of them by the near part of the land's program; how they are seen (a matrix's columns).
    pub near: u32,
    /// The first of them that have pages of their finer relief: none, where no land is made here.
    pub fine: u32,
    pub all: u32,
    /// Whether walls hang from their edges: some of the land has not come.
    pub hung: bool,
    pub see: [f32; 16],
}

fn block<T: Pod>(files: &dyn Files, name: &str) -> Result<T, String> {
    let data = files.read(name)?;
    bytemuck::try_pod_read_unaligned(&data).map_err(|_| format!("{name}: {} bytes, not {}", data.len(), size_of::<T>()))
}
fn word<T: std::str::FromStr>(w: &[&str], k: usize) -> Result<T, String> {
    w.get(k).and_then(|v| v.parse().ok()).ok_or_else(|| format!("view.txt: {}", w.join(" ")))
}

/// The corners of a quarter of a piece, sixteen steps a side, two triangles a step.
pub const STEPS: u16 = 16;
fn corners() -> Vec<u8> {
    let on = (0..=STEPS).flat_map(|y| (0..=STEPS).map(move |x| [x, y]));
    on.chain(rim().map(|c| c.map(|v| v + HUNG))).flatten().map(f32::from).flat_map(f32::to_le_bytes).collect()
}
/// What tells the foot of its walls from its edge right over it, added to both its places (`pass/pack_corners.wgsl`).
pub const HUNG: u16 = 32;
/// The corners of its edges, once round.
fn rim() -> impl Iterator<Item = [u16; 2]> {
    (0..4 * STEPS).map(|k| {
        let (side, on) = (k / STEPS, k % STEPS);
        match side {
            0 => [on, 0],
            1 => [STEPS, on],
            2 => [STEPS - on, STEPS],
            _ => [0, STEPS - on],
        }
    })
}
/// The triangles of the walls that hang from its edges, drawn while some of the land has not come (`Land::hung`): where a fine quarter meets a coarse one that stands in for what is not made
/// yet, or one still turning into its own shape, one looked between them into the dark (ticket 162).
pub fn walls() -> Vec<u8> {
    let (row, first) = (STEPS + 1, (STEPS + 1) * (STEPS + 1));
    let edge: Vec<u16> = rim().map(|[x, y]| y * row + x).collect();
    let wall = |k: usize| {
        let next = (k + 1) % edge.len();
        let (a, b, under, by) = (edge[k], edge[next], first + k as u16, first + next as u16);
        [a, b, by, a, by, under]
    };
    (0..edge.len()).flat_map(wall).flat_map(u16::to_le_bytes).collect()
}
fn triangles() -> Vec<u8> {
    let row = STEPS + 1;
    let step = |k: u16| {
        let a = k / STEPS * row + k % STEPS;
        [a, a + 1, a + row + 1, a, a + row + 1, a + row]
    };
    (0..STEPS * STEPS).flat_map(step).flat_map(u16::to_le_bytes).collect()
}

impl Given {
    /// Nothing given yet: a world's land, its sky and its light are to be told (`Scene::over`).
    pub fn empty(size: [u32; 2], kind: &str) -> Given {
        let named = |name: &str| {
            let air = name == "u_farAirs";
            let format = if air { Format::Colour(wgpu::TextureFormat::Rgba16Float, 8) } else { Format::Colour(wgpu::TextureFormat::Rgba8Unorm, 4) };
            Picture { name: name.into(), format, size: if air { crate::data::AIR } else { [4, 4, 2] }, levels: Vec::new() }
        };
        let binds = crate::bound::made::SHARED.iter().copied().flatten().chain(crate::bound::made::PROGRAMS.iter().flat_map(|p| p.own));
        let mut pictures: Vec<Picture> = Vec::new();
        for b in binds.filter(|b| matches!(b.what, crate::bound::What::Picture(..))) {
            if !pictures.iter().any(|p| p.name == b.name) {
                pictures.push(named(b.name));
            }
        }
        Given {
            size,
            kind: kind.into(),
            frame: Box::new(Frame::zeroed()),
            world: World_::zeroed(),
            gate: Gate_::zeroed(),
            torch: Torch_::zeroed(),
            mounds: Box::new(Mounds_::zeroed()),
            lattices: Lattices::zeroed(),
            lists: ["u_slopes", "u_atlas", "u_where"].map(|n| (n.to_string(), vec![0; 4096])).into(),
            pictures,
            pieces: vec![[0.0; 16]],
            grid: corners(),
            index: triangles(),
            near: 1,
            fine: 0,
            all: 1,
            hung: false,
            see: [0.0; 16],
        }
    }
    pub fn read(files: &dyn Files) -> Result<Given, String> {
        let mut g = Given {
            size: [1, 1],
            kind: String::new(),
            frame: Box::new(block(files, "frame.bin")?),
            // (What its numbers have that the view was not given is 0.)
            world: as_far(&files.read("World_.bin")?),
            gate: as_far(&files.read("Gate_.bin")?),
            torch: block(files, "Torch_.bin")?,
            mounds: Box::new(block(files, "Mounds_.bin").unwrap_or_else(|_| Mounds_::zeroed())),
            lattices: as_far(&files.read("Lattices.bin")?),
            lists: Vec::new(),
            pictures: Vec::new(),
            pieces: files.read("pieces.bin")?.chunks_exact(size_of::<Piece>()).map(bytemuck::pod_read_unaligned).collect(),
            grid: files.read("grid.bin")?,
            index: files.read("index.bin")?,
            near: 0,
            fine: 0,
            all: 0,
            hung: false,
            see: [0.0; 16],
        };
        let text = String::from_utf8(files.read("view.txt")?).map_err(|e| e.to_string())?;
        for line in text.lines() {
            g.line(&line.split_whitespace().collect::<Vec<_>>(), files)?;
        }
        if g.all == 0 { Err("view.txt: no pieces".into()) } else { Ok(g) }
    }

    fn line(&mut self, w: &[&str], files: &dyn Files) -> Result<(), String> {
        match w.first().copied() {
            Some("size") => self.size = [word(w, 1)?, word(w, 2)?],
            Some("kind") => self.kind = word(w, 1)?,
            Some("list") => self.lists.push((word(w, 1)?, files.read(&format!("{}.bin", w[1]))?)),
            Some("none") => self.pictures.push(Picture {
                name: word(w, 1)?,
                format: Format::Colour(wgpu::TextureFormat::Rgba8Unorm, 4),
                size: [1, 1, if w[1] == "u_ground" { 2 } else { 1 }],
                levels: Vec::new(),
            }),
            Some("picture") => {
                let (name, count): (String, usize) = (word(w, 1)?, word(w, 6)?);
                let levels = (0..count).map(|l| files.read(&format!("{name}.{l}.bin"))).collect::<Result<_, _>>()?;
                self.pictures.push(Picture { format: format(w[2])?, size: [word(w, 3)?, word(w, 4)?, word(w, 5)?], name, levels });
            }
            Some("half") => {
                // (Today's game draws its depth in two parts: the last has all the pieces.)
                (self.near, self.all) = (word(w, 3)?, word(w, 4)?);
                for (k, s) in self.see.iter_mut().enumerate() {
                    *s = word(w, 5 + k)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether any piece is near: from high up none is, and their program is not asked for.
    pub fn has_near(&self) -> bool {
        self.near > 0
    }
}

fn format(name: &str) -> Result<Format, String> {
    use wgpu::TextureFormat as F;
    Ok(match name {
        "depth" => Format::Depth,
        "rgba32float" => Format::Colour(F::Rgba32Float, 16),
        "rgba16float" => Format::Colour(F::Rgba16Float, 8),
        "rgba8unorm" => Format::Colour(F::Rgba8Unorm, 4),
        "rgba8unorm-srgb" => Format::Colour(F::Rgba8UnormSrgb, 4),
        "r32float" => Format::Colour(F::R32Float, 4),
        other => return Err(format!("view.txt: a picture of {other}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct One(Vec<u8>);
    impl Files for One {
        fn read(&self, _: &str) -> Result<Vec<u8>, String> {
            Ok(self.0.clone())
        }
    }

    /// Every step of its edge has its wall, from the edge itself to the foot right under it, and nothing inside it has one.
    #[test]
    fn a_wall_hangs_from_every_step_of_its_edge() {
        let corners: Vec<[f32; 2]> = corners().chunks_exact(8).map(bytemuck::pod_read_unaligned).collect();
        let walls: Vec<u16> = walls().chunks_exact(2).map(bytemuck::pod_read_unaligned).collect();
        let (hung, steps) = (f32::from(HUNG), f32::from(STEPS));
        assert_eq!((corners.len(), walls.len()), (17 * 17 + 64, 64 * 6));
        for wall in walls.chunks_exact(6) {
            let at = [0, 1, 2, 5].map(|k| corners[usize::from(wall[k])]);
            assert!(at[2] == at[1].map(|v| v + hung) && at[3] == at[0].map(|v| v + hung), "its foot under it: {at:?}");
            assert!((0..2).any(|k| at[0][k] == at[1][k] && (at[0][k] == 0.0 || at[0][k] == steps)), "on an edge: {at:?}");
            assert!((at[0][0] - at[1][0]).abs() + (at[0][1] - at[1][1]).abs() == 1.0, "one step: {at:?}");
        }
    }

    #[test]
    fn a_block_of_another_length_is_refused() {
        assert!(block::<World_>(&One(vec![0; size_of::<World_>()]), "World_.bin").is_ok());
        assert!(block::<World_>(&One(vec![0; 12]), "World_.bin").is_err_and(|e| e.contains("12 bytes")));
    }
}

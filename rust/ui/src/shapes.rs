//! egui's triangles and pictures into the lists the card draws (`packet::screens`): in the window's pixels, each run cut to its rectangle.
use egui::epaint::{
    ClippedPrimitive, Primitive, TextureId,
    textures::{TextureFilter, TexturesDelta},
};
use packet::screens::{Picture, Run, Shapes};

/// A picture's id: egui's own ones even, those of others odd.
fn id(t: TextureId) -> u64 {
    match t {
        TextureId::Managed(n) => n * 2,
        TextureId::User(n) => n * 2 + 1,
    }
}

pub fn fill(out: &mut Shapes, prims: &[ClippedPrimitive], textures: &TexturesDelta, ppp: f32) {
    for (t, deltas) in &textures.set {
        for d in deltas {
            let egui::ImageData::Color(image) = &d.image;
            let [w, h] = image.resolution();
            let rgba = image.pixels().iter().flat_map(|c| c.to_array()).collect();
            out.pictures.push(Picture {
                id: id(*t),
                at: d.pos.map(|[x, y]| [x as u32, y as u32]),
                size: [w as u32, h as u32],
                rgba,
                smooth: d.options.magnification == TextureFilter::Linear,
            });
        }
    }
    out.freed.extend(textures.free.iter().map(|t| id(*t)));
    for p in prims {
        let Primitive::Mesh(mesh) = &p.primitive else { continue };
        if mesh.indices.is_empty() {
            continue;
        }
        let r = p.clip_rect;
        let (x0, y0) = ((r.min.x * ppp).round().max(0.0), (r.min.y * ppp).round().max(0.0));
        let (x1, y1) = ((r.max.x * ppp).round().max(x0), (r.max.y * ppp).round().max(y0));
        let base = out.corners.len() as u32;
        out.corners.extend(mesh.vertices.iter().map(|v| [v.pos.x * ppp, v.pos.y * ppp, v.uv.x, v.uv.y]));
        out.colours.extend(mesh.vertices.iter().map(|v| u32::from_le_bytes(v.color.to_array())));
        let first = out.indices.len() as u32;
        out.indices.extend(mesh.indices.iter().map(|i| i + base));
        out.runs.push(Run { first, count: mesh.indices.len() as u32, cut: [x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32], picture: id(mesh.texture_id) });
    }
}

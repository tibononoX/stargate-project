//! Reading a glTF binary file (today's `lib/character/rig/glb.ts`), what the characters need of it: nodes, skins, meshes, and the numbers they
//! point to. The format is a JSON text and one block of bytes. Pure.
use super::math::most;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Default)]
pub struct Node {
    pub name: Option<String>,
    #[serde(default)]
    pub children: Vec<usize>,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    pub translation: Option<[f64; 3]>,
    pub rotation: Option<[f64; 4]>,
    pub scale: Option<[f64; 3]>,
    pub matrix: Option<Vec<f64>>,
    pub extras: Option<serde_json::Value>,
}
#[derive(Deserialize)]
pub struct Skin {
    pub joints: Vec<usize>,
    #[serde(rename = "inverseBindMatrices")]
    pub binds: Option<usize>,
}
#[derive(Deserialize)]
pub struct Primitive {
    /// (In the file's order: today's key for corners shared by several parts is the text of it.)
    pub attributes: BTreeMap<String, usize>,
    pub indices: Option<usize>,
    pub material: Option<usize>,
    pub mode: Option<u32>,
    pub extras: Option<serde_json::Value>,
}
#[derive(Deserialize)]
pub struct Mesh {
    pub name: Option<String>,
    pub primitives: Vec<Primitive>,
}
#[derive(Deserialize, Default)]
pub struct Pbr {
    #[serde(rename = "baseColorFactor")]
    pub factor: Option<Vec<f64>>,
    #[serde(rename = "baseColorTexture")]
    pub texture: Option<serde_json::Value>,
    #[serde(rename = "roughnessFactor")]
    pub roughness: Option<f64>,
}
#[derive(Deserialize)]
pub struct Material {
    #[serde(rename = "pbrMetallicRoughness")]
    pub pbr: Option<Pbr>,
}
#[derive(Deserialize)]
pub struct Accessor {
    #[serde(rename = "bufferView")]
    pub view: Option<usize>,
    #[serde(rename = "byteOffset", default)]
    pub offset: usize,
    #[serde(rename = "componentType")]
    pub component: u32,
    #[serde(default)]
    pub normalized: bool,
    pub count: usize,
    #[serde(rename = "type")]
    pub kind: String,
    pub sparse: Option<serde_json::Value>,
}
#[derive(Deserialize)]
pub struct View {
    #[serde(rename = "byteOffset", default)]
    pub offset: usize,
    #[serde(rename = "byteStride")]
    pub stride: Option<usize>,
}
#[derive(Deserialize, Default)]
pub struct Asset {
    pub extras: Option<serde_json::Value>,
}
#[derive(Deserialize)]
pub struct Gltf {
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub skins: Vec<Skin>,
    #[serde(default)]
    pub meshes: Vec<Mesh>,
    #[serde(default)]
    pub materials: Vec<Material>,
    #[serde(default)]
    pub accessors: Vec<Accessor>,
    #[serde(rename = "bufferViews", default)]
    pub views: Vec<View>,
    #[serde(rename = "extensionsRequired", default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub asset: Asset,
}
pub struct Glb<'a> {
    pub json: Gltf,
    pub bytes: &'a [u8],
}

const MAGIC: u32 = 0x4654_6c67;
/// What this reads of what a file may say it can't be read without.
const KNOWN: [&str; 1] = ["KHR_mesh_quantization"];

fn u32_at(file: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?))
}
pub fn read_glb(file: &[u8]) -> Result<Glb<'_>, String> {
    if file.len() < 20 || u32_at(file, 0) != Some(MAGIC) || u32_at(file, 4) != Some(2) {
        return Err("Not a glTF 2 binary file".into());
    }
    let (mut json, mut bytes): (Option<Gltf>, &[u8]) = (None, &[]);
    let mut at = 12;
    while at + 8 <= file.len() {
        let (size, kind) = (u32_at(file, at).unwrap_or(0) as usize, u32_at(file, at + 4));
        let chunk = file.get(at + 8..at + 8 + size).ok_or("A glTF file cut short")?;
        if kind == Some(0x4e4f_534a) {
            json = Some(serde_json::from_slice(chunk).map_err(|e| format!("glTF: {e}"))?);
        } else if kind == Some(0x004e_4942) {
            bytes = chunk;
        }
        at += 8 + size;
    }
    let json = json.ok_or("A glTF file without its description")?;
    let unknown: Vec<&str> = json.required.iter().map(String::as_str).filter(|e| !KNOWN.contains(e)).collect();
    if !unknown.is_empty() {
        return Err(format!("This glTF file needs {}: export it without compression", unknown.join(", ")));
    }
    Ok(Glb { json, bytes })
}

/// How many numbers one of a kind holds.
pub fn size_of(kind: &str) -> Option<usize> {
    Some(match kind {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT4" => 16,
        _ => return None,
    })
}
/// An accessor's numbers, one after another, as 32-bit ones (today's `numbers`); whole ones said to be shares (`normalized`) as shares.
pub fn numbers(glb: &Glb, accessor: usize) -> Result<Vec<f32>, String> {
    let a = glb.json.accessors.get(accessor).ok_or_else(|| format!("glTF: no accessor {accessor}"))?;
    if a.sparse.is_some() {
        return Err("glTF: sparse accessors are not read".into());
    }
    let n = size_of(&a.kind).ok_or("glTF: an accessor of no kind")?;
    let mut out = vec![0f32; a.count * n];
    let Some(v) = a.view.and_then(|v| glb.json.views.get(v)) else { return Ok(out) };
    let b = glb.bytes;
    let (size, whole): (usize, f64) = match a.component {
        5120 => (1, 127.0),
        5121 => (1, 255.0),
        5122 => (2, 32767.0),
        5123 => (2, 65535.0),
        5125 | 5126 => (4, 1.0),
        _ => return Err("glTF: numbers of no kind".into()),
    };
    let read = |o: usize| -> Option<f64> {
        let at = b.get(o..o + size)?;
        Some(match a.component {
            5120 => f64::from(at[0] as i8),
            5121 => f64::from(at[0]),
            5122 => f64::from(i16::from_le_bytes([at[0], at[1]])),
            5123 => f64::from(u16::from_le_bytes([at[0], at[1]])),
            5125 => f64::from(u32::from_le_bytes([at[0], at[1], at[2], at[3]])),
            _ => f64::from(f32::from_le_bytes([at[0], at[1], at[2], at[3]])),
        })
    };
    let stride = v.stride.unwrap_or(size * n);
    let from = v.offset + a.offset;
    for i in 0..a.count {
        for j in 0..n {
            let read = read(from + i * stride + j * size).ok_or("glTF: numbers past the file's end")?;
            out[i * n + j] = if a.normalized { most(-1.0, read / whole) } else { read } as f32;
        }
    }
    Ok(out)
}

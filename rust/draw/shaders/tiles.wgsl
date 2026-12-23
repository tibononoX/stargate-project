//! uses: bound

// A tile's place, its x then its y by 65536, and its volcanoes, a bit each: a list for each kind, one after another.
@group(3) @binding(33) var<storage, read> tiles: array<vec2u>;
// Each tile's volcanoes, by its place in the window.
@group(3) @binding(36) var<storage, read> burning: array<u32>;

fn across() -> u32 { return (textureDimensions(u_g).x + 7u) / 8u; }

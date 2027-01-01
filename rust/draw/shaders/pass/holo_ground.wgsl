//! uses: holo, holo_land

@group(3) @binding(152) var u_outlines: texture_2d_array<f32>;
// How far a place is out of the ship's outline, m (under 0: in it), and out of what bears on the ground (sim/src/craft/sole.rs); its own frame's first way is its port.
fn printed_(own: vec2f) -> vec2f {
  let on = (vec2f(-own.x, own.y) - holo.sole.xy) * holo.sole.z;
  let most = vec2f(textureDimensions(u_outlines)) - 1.0;
  if (holo.sole.z <= 0.0 || any(on < vec2f(0.0)) || any(on >= most)) {
    return vec2f(9.0);
  }
  let k = vec2i(on);
  let by = fract(on);
  let layer = i32(holo.sole.w);
  let low = mix(textureLoad(u_outlines, k, layer, 0).xy, textureLoad(u_outlines, k + vec2i(1, 0), layer, 0).xy, by.x);
  let high = mix(textureLoad(u_outlines, k + vec2i(0, 1), layer, 0).xy, textureLoad(u_outlines, k + vec2i(1, 1), layer, 0).xy, by.x);
  return (mix(low, high, by.y) * 255.0 - 128.0) * 0.012;
}
// Too steep to set down on: a rise over run of so much (desk/src/hud_relief.rs, `STEEP`).
const STEEP_: f32 = 0.268;

// Its ground: what one may set down on, too steep, water, each going gently into the next; lit as it is turned, its hills' edges with light of their own; thin lines that lie on the
// land itself, so that they go by under the ship; the ship's outline where it would stand. Premultiplied, gone toward its rim.
@fragment
fn pixels(in: HoloFlat) -> @location(0) vec4f {
  let q = in.place.xz;
  let own = q / holo.ways.z;
  let l = holoLand_(q);
  // (Taken here, where every pixel goes by.)
  let fine = max(fwidth(own.x), fwidth(own.y));
  let shore = abs(l.sea - 0.5) / max(fwidth(l.sea), 1e-4);
  let w = holo.ways.xy;
  let on = holo.lines.xy + vec2f(-own.x * w.y + own.y * w.x, own.x * w.x + own.y * w.y);
  let cell = on / holo.lines.z;
  let wide = max(fwidth(cell), vec2f(1e-4));
  let there = holoThere_(in.place) * smoothstep(0.4, 0.9, l.known);
  if (there <= 0.0) {
    discard;
  }
  let above = holo.how.x > 0.5;
  // (A rise is eased, its slope with it.)
  let e = tanh(l.rise * holo.ways.z / holo.how.w);
  let n = normalize(vec3f(-l.slope.x * (1.0 - e * e), 1.0, -l.slope.y * (1.0 - e * e)));
  let lit = holo.light.w + (1.0 - holo.light.w) * max(dot(n, holo.light.xyz), 0.0);
  let sea = smoothstep(0.35, 0.65, l.sea);
  let steep = smoothstep(0.85, 1.15, length(l.slope) / STEEP_) * (1.0 - sea);
  let clear = smoothstep(0.0, 1.4, l.clear);
  var c = mix(mix(mix(holo.held.rgb, holo.clear.rgb, clear), holo.steep.rgb, steep), holo.sea.rgb, sea);
  c *= mix(1.25 * lit, 0.9, sea);
  let d = abs(fract(cell - 0.5) - 0.5) / wide;
  let half_ = abs(fract(2.0 * cell - 0.5) - 0.5) / (2.0 * wide);
  let drawn = max(1.0 - smoothstep(0.2, 1.5, min(d.x, d.y)), holo.line.w * (1.0 - smoothstep(0.2, 1.5, min(half_.x, half_.y))));
  let line = drawn * holo.lines.w * (1.0 - sea) * mix(1.0, 0.3, length(q) / holo.ways.w);
  if (above) {
    // (Too steep is barred as well, that it is read with no colour; the water's edge is a line.)
    let bars = 1.0 - smoothstep(0.06, 0.16, abs(fract((in.at.x + in.at.y) / (5.0 * holo.how.z)) - 0.5));
    c += holo.line.rgb * 0.34 * bars * steep;
    c += holo.rim.rgb * 0.7 * (1.0 - smoothstep(0.8, 2.2, shore));
    c += holo.line.rgb * line;
  } else {
    let to = normalize(holo.eye.xyz - in.place);
    c += holo.rim.rgb * pow(1.0 - clamp(dot(n, to), 0.0, 1.0), 3.0);
    c = mix(c, holo.line.rgb, line);
  }
  // (Its outline, as its mark on the land itself: broken where it may not.)
  let out = printed_(own);
  let half = max(0.05, 1.1 * fine);
  let whole = select(1.0, smoothstep(0.0, 0.10, abs(fract((own.x + own.y) / (12.0 * fine)) - 0.5) - 0.2), holo.print.a > 0.5);
  // (From above the ship itself is over it: all of its line is round it.)
  let edge = (1.0 - smoothstep(half, half + fine, abs(out.x - select(0.0, half + fine, above)))) * whole;
  let inside = 1.0 - smoothstep(-fine, 0.0, out.x);
  let bears = 1.0 - smoothstep(0.0, fine, out.y);
  let ink = max(edge, max(0.22 * inside, 0.42 * bears * inside));
  c = mix(c, holo.print.rgb, ink);
  let a = max(mix(holo.how.y, 0.72 * holo.how.y, sea), ink) * there;
  return vec4f(clamp(c, vec3f(0.0), vec3f(1.0)) * a, a);
}

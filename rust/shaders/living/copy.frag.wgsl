// The land laid into the view by its pieces (glLandOnce.ts FS_COPY).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

@group(3) @binding(4) var u_onceColor: texture_2d<f32>;

fn fetch_u_onceColor(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_onceColor, p, lod); }

@group(3) @binding(5) var u_onceDepth: texture_depth_2d;

fn size_u_onceDepth() -> vec2i { return vec2i(textureDimensions(u_onceDepth)); }

fn fetch_u_onceDepth(p: vec2i, lod: i32) -> vec4f { return vec4f(textureLoad(u_onceDepth, p, lod)); }

var<private> gl_FragCoord: vec4f;

var<private> o: vec4f;



var<private> top_: vec2i;

var<private> p_: vec2i;

var<private> z_: f32;

var<private> dz_: vec2f;

var<private> best_: f32;

var<private> at_: vec2i;

fn tryAt(o: vec2i) {
  let q: vec2i = clamp(p_ + o, vec2i(0), top_);
  let d: f32 = fetch_u_onceDepth(q, 0).x;
  let e: f32 = select(1e9, abs(d - ((z_ + f32(o.x) * dz_.x + f32(o.y) * dz_.y))), d < 1.0);
  if (e < best_) {
    best_ = e;
    at_ = q;
  }
}

fn main_() {
  p_ = vec2i(gl_FragCoord.xy);
  top_ = size_u_onceDepth() - 1;
  z_ = gl_FragCoord.z;
  dz_ = vec2f(dpdx(z_), dpdy(z_));
  let tol: f32 = 0.5 * ((abs(dz_.x) + abs(dz_.y))) + 2.3842e-7;
  at_ = p_;
  // (Land only: at the horizon its depth changes so much from one pixel to the next that the empty depth, 1, is on its plane too.)
  let own_: f32 = fetch_u_onceDepth(p_, 0).x;
  best_ = select(1e9, 0.0, own_ < 1.0 && abs(own_ - z_) <= tol);
  if (best_ > 0.0) {
    for (var k: i32 = 0; k < 8; k++) {
      tryAt(tables.RING1[k].xy);
    }
  }
  if (best_ > 1e8) {
    for (var k: i32 = 0; k < 16; k++) {
      tryAt(tables.RING2[k].xy);
    }
  }
  o = vec4f(fetch_u_onceColor(at_, 0).xyz, 1.0);
}

struct In {
  @builtin(position) at: vec4f,

}

struct Out {
  @location(0) o: vec4f,
}

@fragment
fn fs(in: In) -> Out {
  gl_FragCoord = in.at;
  main_();
  return Out(o);
}

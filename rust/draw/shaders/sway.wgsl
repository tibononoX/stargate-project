//! uses: made/blocks

// How what grows moves in the wind (docs/plant-maker-plan/21-the-wind.md; the owner, 2026-12-23: "I want you to let the vegetation react to wind (when
// appropriate), as grass seems to do already"). The same gusts as cross the grass (grass/tuft.wgsl): fronts running with the wind, quick to come, slow to
// let go. What stands leans with each from its foot, its boughs swing by how far out they reach, its twigs flutter, each kind as much as it is supple
// (`forms::flora::supple`): how far over its top goes for each metre of its height, how far a bough's end swings for each metre out, how far its twigs
// flutter, m, all in a wind of 1 (a gale 0.9, today's 0.2); how long one of its sways takes, s. Told by its place in the trees' list; nothing told: it stays
// still. Only where it is seen moves: it is painted, lit and shaded where it stands at rest, and the sun's maps have it so.
@group(3) @binding(118) var<uniform> suppleOf: array<vec4f, 512>;

// A speed is taken over so long, s: a sixteenth, which the world's own time still tells apart.
const OVER_ = 0.0625;
// Past so far from the eye, m, from there to there, nothing moves: less than a pixel.
const STILL_ = vec2f(110.0, 170.0);

// How hard it blows on what stands at `foot` at `t`: the steady wind and its gust, each front as strong as its own number says. A slower one (`sway`, s)
// leans in over longer; `own`, 0 to 1: a little sooner or later than its neighbours.
fn blows_(foot: vec2f, own: f32, sway: f32, t: f32) -> f32 {
  let along: f32 = dot(foot + fr.u_unrolled, fr.u_wind.xy) * 0.045 + 0.2 * own - t * 0.16;
  let front: f32 = fract(along);
  let comes: f32 = 1.0 - clamp(0.12 + 0.07 * sway, 0.14, 0.45);
  let gust: f32 = smoothstep(1.0, comes, front) * smoothstep(0.0, comes, front);
  return fr.u_wind.z * (0.25 + gust * (0.45 + 0.55 * fract(floor(along) * 0.6180340)));
}

// How far round a swing of `often` times a second is at `t`, radians. (The clock runs to 100,000 s, where so many turns are no longer told apart: it is
// taken round every 4,096 s, and as many whole turns are made in them, so that nothing jumps as it comes round.)
fn turned_(often: f32, t: f32) -> f32 {
  return 6.2831853 * fract((t - 4096.0 * floor(t / 4096.0)) * (round(often * 4096.0) / 4096.0));
}

// How far a point of it is off its place at `t`, m: along the wind, and up. `p` from its foot, at rest; `high` its height.
fn off_(p: vec3f, high: f32, s: vec4f, foot: vec2f, own: f32, t: f32) -> vec2f {
  let up: f32 = clamp(p.y / high, 0.0, 1.3);
  let blows: f32 = blows_(foot, own, s.w, t);
  let lean: f32 = s.x * high * blows * (0.35 * up + 0.65 * up * up);
  // (Its boughs, by how far out they reach, none by its foot: neighbours along a bough together, so that nothing of it comes apart.)
  let out: f32 = length(p.xz);
  let bough: f32 = s.y * min(out, 7.0) * smoothstep(0.03, 0.35, up) * blows
    * (0.6 * sin(turned_(0.9 / s.w, t) + dot(p, vec3f(0.9, 0.5, -0.7)) + 6.28 * own) + 0.4 * sin(turned_(1.5 / s.w, t) - dot(p, vec3f(0.8, -0.6, 1.1)) + 17.0 * own));
  let twig: f32 = s.z * blows * smoothstep(0.03, 0.14, out / high) * sin(turned_(1.4, t) + dot(p, vec3f(5.1, 4.3, -4.7)) + 40.0 * own);
  // (A bough goes up and down as it swings; the whole a little lower as it leans, its length kept.)
  return vec2f(lean + bough + twig, 0.4 * bough + 0.5 * twig - 0.6 * lean * lean / high);
}

// Where a point of what stands at `foot` is moved to, from its place at rest, m, and how fast it goes along the wind, m/s. `turn`: its own, radians, its
// chance too.
fn swayed_(at: vec3f, foot: vec3f, high: f32, s: vec4f, turn: f32) -> vec4f {
  let still: f32 = smoothstep(STILL_.x, STILL_.y, distance(foot, fr.u_eyeAt));
  if (s.w <= 0.0 || high <= 0.0 || still >= 1.0) {
    return vec4f(0.0);
  }
  let own: f32 = fract(turn * 0.7548777);
  let now: vec2f = off_(at - foot, high, s, foot.xz, own, fr.u_wind.w) * (1.0 - still);
  let was: vec2f = off_(at - foot, high, s, foot.xz, own, fr.u_wind.w - OVER_) * (1.0 - still);
  return vec4f(fr.u_wind.x * now.x, now.y, fr.u_wind.y * now.x, (now.x - was.x) / OVER_);
}
// A far one's picture moved as its crown is, as a whole (it can be moved, not bent).
fn swayedFar_(foot: vec3f, high: f32, s: vec4f, turn: f32) -> vec3f {
  return swayed_(foot + vec3f(0.0, 0.62 * high, 0.0), foot, high, s, turn).xyz * vec3f(1.0, 0.0, 1.0);
}

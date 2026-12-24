//! uses: stones/look

// One of the pictures a world's stones wear (draw/src/looks.rs), painted by the look its line of programs.txt puts in the place of `stones/look`: `painted`, its tone and
// how high it stands at a place, 0 to 1 across it, its far sides its near ones again. Those, then how it climbs across and up, as the ground's layers are kept.
const LOOK_WIDE_: f32 = 512.0;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  // (Itself, then half a point either side along each axis: one call in a loop.)
  var by: array<vec2f, 5> = array<vec2f, 5>(vec2f(0.0), vec2f(0.5, 0.0), vec2f(-0.5, 0.0), vec2f(0.0, 0.5), vec2f(0.0, -0.5));
  var high: array<f32, 5>;
  var tone: f32 = 0.5;
  for (var i: i32 = 0; i < 5; i++) {
    let p: vec2f = painted(fract((at.xy + by[i]) / LOOK_WIDE_));
    high[i] = p.y;
    if (i == 0) {
      tone = p.x;
    }
  }
  // (How high its shapes stand for how wide it is: a climb of 1 is as steep as 45 degrees.)
  let climb: vec2f = vec2f(high[1] - high[2], high[3] - high[4]) * LOOK_WIDE_ * 0.012;
  return vec4f(clamp(tone, 0.0, 1.0), clamp(high[0], 0.0, 1.0), clamp(climb * 0.5 + 0.5, vec2f(0.0), vec2f(1.0)));
}

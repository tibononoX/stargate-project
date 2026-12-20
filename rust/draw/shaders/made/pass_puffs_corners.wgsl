// Made from the game's shaders by tools/today/modules.mjs.
//! uses: horizon, made/flora

var<private> v_at: vec3f;

fn main_() {
  v_tuft = vec4f(0.0);
  if (pff.u_shell.x > 0.0) {
    tufted();
  } else {
    if ((pff.u_puffs != 0)) {
      puff();
    } else {
      body_puffs(a_st);
    }
    shaped();
  }
  v_world = v_at;
  round__puffs(v_at);
  gl_Position = seen_puffs(v_at);
}

// From its middle to the ring, round it in turns.
var<private> a_st: vec2f;

// A puff's: lib/vortex.ts placePuffs.
var<private> a_ball: vec4f;

var<private> a_way: vec4f;

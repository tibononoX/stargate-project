//! uses: gullies, overBeds, relief, made/relief, made/foot, made/globe

// What a gate's place asks of the land round it (map/own.rs): the land's own rules, at the lattices of where every gate stands.
// Its relief there, m, footed by its climate; what it rises about is left in mean_.
fn gateRelief(q: vec3f, land: vec2f, climate: vec3f) -> f32 {
  formBy(climate.x, climate.y, climate.z);
  gullyUp_ = vec3f(0.0, 1.0, 0.0);
  let h: f32 = reliefOf(q, land, 0.0, 0.0);
  return footed(h, mean_);
}

// The same with its crests sharp and its feet whole, all of it, as on a ridge: what its slopes are judged by.
fn gateBare(q: vec3f, land: vec2f) -> f32 {
  round_ = 0.0;
  overBed_ = 1.0;
  bedUnder_ = 1000.0;
  gullyUp_ = vec3f(0.0, 1.0, 0.0);
  return reliefOf(q, land, 0.0, 0.0);
}

// Its finest bumps, held by nothing.
fn gateFine(q: vec3f) -> f32 {
  slopes_ = 0.0;
  return fineOf(q, 0.0);
}

// One of its lattices' noise.
fn gateNoise(q: vec3f, i: i32, n: i32) -> f32 {
  return lattice_(i, R_ALL_[i], q, n);
}

// How much its land is cut into hills and valleys at the gate, 0 to 1, its map so high over its sea there.
fn gateCut(over: f32) -> f32 {
  return ruggedAt(vec3f(0.0, 1.0, 0.0), vec4f(over, 0.0, 0.0, 0.0));
}

// What is drawn over its map, by how high that map has it: all it adds, its beaches with it; how much of its rolling land and of its bumps.
fn gateOver(over: f32, mid: f32, relief: f32, mean: f32) -> vec3f {
  return vec3f(shored(over, mid, relief, mean), rolled(over), bumped(over));
}

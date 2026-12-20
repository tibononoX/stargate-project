// The near land's colour from the packed picture: today's near program (made/pass_near), its numbers read from what `pack` laid (fromG, of made/pass_colour)
// in the place of what its triangles carried. Made from those two, so that it follows them: run by modules.mjs at its end, or alone, from rust/:
//   node tools/today/nearPacked.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const made = join(resolve(import.meta.dirname, '../..'), 'draw/shaders/made');
const near = readFileSync(join(made, 'pass_near.wgsl'), 'utf8').replaceAll('\r\n', '\n');
const colour = readFileSync(join(made, 'pass_colour.wgsl'), 'utf8').replaceAll('\r\n', '\n');

let s = near;
/** One text for another, which must be there once. */
const swap = (a, b) => {
  if (s.split(a).length !== 2) throw new Error(`nearPacked: not once in made/pass_near: ${a.slice(0, 80)}`);
  s = s.replace(a, () => b);
};
/** From where one text begins to where another does: cut out of `of`. */
const between = (of, from, to) => {
  const [a, b] = [of.indexOf(from), of.indexOf(to)];
  if (a < 0 || b < a) throw new Error(`nearPacked: not found: ${from.slice(0, 60)} ... ${to.slice(0, 60)}`);
  return [a, b];
};
const cut = (from, to, by) => {
  const [a, b] = between(s, from, to);
  s = s.slice(0, a) + by + s.slice(b);
};

swap(
  "// Made from the game's shaders by tools/today/modules.mjs.\n",
  "// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near land coloured from what `pack` laid, a pixel once. Its finer\n// slopes are those `pack` read from its pages; its squares are whole ones (those that cross an edge are drawn by their triangles still), so how fast\n// its ground's place changes from a pixel to the next is told rightly.\n",
);
const uses = (t) => /\/\/! uses: ([^\n]*)\n/.exec(t);
const all = [...new Set([...uses(s)[1].split(','), ...uses(colour)[1].split(',')].map((u) => u.trim()))].sort();
swap(uses(s)[0], `//! uses: ${all.join(', ')}\n`);
swap('fn main_() {\n  var n: vec3f = normalize(v_out);', 'fn main_() {\n  fromG();\n  var n: vec3f = normalize(v_out);');
swap('  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);', '  let px: f32 = max(g_L * 0.7, 0.0005);');
swap('  fireMask_ = v_fires;\n', '');
// (What the land is, rock or soil by how steep: by its big forms' slopes, which `pack` laid as its mesh's; the finer ones light it.)
cut('  var mesh: vec3f = n;', '  let mapRead: bool = false;', '  let mesh: vec3f = n;\n  n = g_n;\n');
// (Its craters as the far land has them, from the packed picture.)
const CRATERS = ['  if (isDry() > 0.5 && world_.craterRule_.x > 0.0) {', '  coversHere(q_, v_at.y, mesh, px);'];
const [ca, cb] = between(colour, ...CRATERS);
cut(...CRATERS, colour.slice(ca, cb));
// (Its pieces' grid shown: by what its triangles carried alone.)
cut('  if (fr.u_gridShown > 0.0 && v_slots.x >= 0) {', '  o = vec4f(dithered(c), 1.0);', '');
cut("// Its slopes' places (terrain.ts SLOPES)", 'fn main_() {', '');
const [fa, fb] = between(colour, 'fn fromG() {', 'const mapped_: f32 = 0.0;');
swap('var<private> o: vec4f;\n', `var<private> o: vec4f;\n\n${colour.slice(fa, fb)}`);
for (const gone of ['v_slots', 'v_abk', 'v_along', 'v_fires', 'pieceCraters_']) if (s.includes(gone)) throw new Error(`nearPacked: ${gone} is still read`);
writeFileSync(join(made, 'near_packed.wgsl'), s);

// The near ground painted from straight above, to be kept in rings round whoever walks (draw/src/rings.rs): the same program, drawn over a square of the
// land seen from above, which stops once the ground has its colour and tells that, with how its bumps tilt and stand: no light, no air, nothing that hangs on
// where the eye is. Its depth (the parallax) is left to who reads it back.
const near_ = s;
swap(
  '// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near land coloured from what `pack` laid, a pixel once.',
  '// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near ground painted from above, kept in rings (pass/ring.wgsl).',
);
swap('  let off: f32 = length(v_rel);', '  let off: f32 = 0.0;');
cut('    let gDeep: f32 = select(0.0, 1.0 - smoothstep(0.6 * fr.u_parallax, fr.u_parallax, off)', '\n    let gDown: f32', '    let gDeep: f32 = 0.0;');
const WET = '    c *= mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), gWet);\n';
swap(
  WET,
  `${WET}    // (Its two materials' heights there, by their shares as its depth has them; how deep they stand, m, by four.)
    var rB: f32 = select(0.0, gWb, gWb > 0.30);
    let rA: f32 = gWa / max(gWa + rB, 1e-6);
    rB = 1.0 - rA;
    var rH: f32 = groundHeight(gA, v_at.xz, px);
    if (rB > 0.0) {
      rH = rA * rH + rB * groundHeight(gB, v_at.xz, px);
    }
    ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), gWet);
    ring1 = vec4f(0.5 + 0.25 * gT.y, 0.5 + 0.25 * gT.w, rH, 4.0 * (rA * G_DEPTH[gA] + rB * G_DEPTH[gB]));
    ring2 = vec4f(gWet, ringWood_, 0.0, 0.0);
    return;
`,
);
swap(
  '  // (Its water over it, level: nearWaterPaint.ts.)\n',
  '  ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), 0.0);\n  ring1 = vec4f(0.5, 0.5, 0.5, 0.0);\n  ring2 = vec4f(0.0, ringWood_, 0.0, 0.0);\n  if (fr.u_zero == 0) {\n    return;\n  }\n  // (Its water over it, level: nearWaterPaint.ts.)\n',
);
swap('var<private> o: vec4f;\n', 'var<private> o: vec4f;\n\n// The ground as it is kept: its colour (the root of half of it) and how wet; how its bumps tilt it (x and z, by four, about a half), how high they stand\n// (0 to 1), how deep (m, by four).\nvar<private> ring0: vec4f;\n\nvar<private> ring1: vec4f;\n\n// How wet it is; how much of a wood stands over it.\nvar<private> ring2: vec4f;\n\nvar<private> ringWood_: f32 = 0.0;\n');
swap('    sky *= 1.0 - 0.28 * wood;\n', '    sky *= 1.0 - 0.28 * wood;\n    ringWood_ = wood;\n');
writeFileSync(join(made, 'ring_paint.wgsl'), s);
s = near_;

// The near land's colour where its ground is kept: the same again, which reads the rings where there is one for the place (rings.wgsl) and works the
// ground out as before where there is none: far off, on steep ground, round the gate's berm and the rocks' lips, before they are painted.
swap(
  '// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near land coloured from what `pack` laid, a pixel once.',
  '// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near land coloured from what `pack` laid, its ground read from\n// the rings it is kept in where there is one.',
);
swap(uses(s)[0], uses(s)[0].replace('//! uses: ', '//! uses: rings, '));
swap(
  '  coversHere(q_, v_at.y, mesh, px);\n',
  `  // (Kept: where a ring holds the place, on ground that lies flat enough to be seen from above, away from what stands up from it near the gate. Its
  // covers are in what is kept: they are worked out only where no ring is read.)
  kdx_ = dpdx(v_at.xz);
  kdy_ = dpdy(v_at.xz);
  let kNarrow: f32 = abs(kdx_.x * kdy_.y - kdx_.y * kdy_.x) / max(max(length(kdx_), length(kdy_)), 1e-6);
  let kGate: vec2f = v_at.xz - fr.u_gateAt;
  if (fr.u_groundOn > 0.5 && off < fr.u_nearGround.x && groundPlanes(mesh).x > 0.9 && length(kGate) > 3.4 && length(kGate - vec2f(-4.10, 4.60)) > 1.3 && moundsNear(v_at.xz).x <= 0) {
    ring_ = ringFor(v_at.xz, kNarrow);
  }
  if (ring_ < 0) {
    coversHere(q_, v_at.y, mesh, px);
  }
`,
);
// (Nor its ground's own tones, which only what is worked out reads.)
swap('    basesAt(q_, nrm, off, px);\n', '    if (ring_ < 0) {\n      basesAt(q_, nrm, off, px);\n    }\n');
swap(
  '    var wood: f32 = 0.0;\n    if (off < fr.u_nearGround.y) {',
  `    var wood: f32 = 0.0;
    if (ring_ >= 0) {
      wood = ringMore(ring_, v_at.xz).y;
    }
    if (ring_ < 0 && off < fr.u_nearGround.y) {`,
);
swap(
  '  if (fr.u_groundOn > 0.5 && px < 2.58) {\n',
  `  if (ring_ >= 0) {
    // Its depth, stepped through the height it is kept with: as below, one reading a step.
    var gAt: vec2f = v_at.xz;
    var gHollow: f32 = 0.0;
    var gShadow: f32 = 0.0;
    let gDeep: f32 = select(0.0, 1.0 - smoothstep(0.6 * fr.u_parallax, fr.u_parallax, off), fr.u_parallax > 0.0);
    let gDown: f32 = -dot(way, n);
    let kDepth: f32 = 0.25 * ringShape(ring_, v_at.xz, kdx_, kdy_).w;
    if (gDeep > 0.0 && gDown > 0.05 && kDepth > 0.0) {
      let gAlong: vec2f = way.xz / gDown;
      let gAmp: f32 = min(gDeep * kDepth, 0.50 / max(length(gAlong), 1e-4));
      let gSteps: i32 = min(i32(mix(14.0, 6.0, gDown)), 2 + i32(length(gAlong) * gAmp / px));
      let gStep: f32 = gAmp / f32(gSteps);
      let gSunUp: f32 = dot(fr.u_sunTo, n);
      let gSunAlong: vec2f = fr.u_sunTo.xz / max(gSunUp, 0.05);
      let gLong: f32 = min(gAmp, 0.50 / max(length(gSunAlong), 1e-4));
      let gSun: i32 = select(0, min(6, 1 + i32(length(gSunAlong) * gLong / px)), gSunUp > 0.05);
      let gRise: f32 = gLong / f32(max(gSun, 1));
      var gWas: f32 = 0.0;
      var gHit: f32 = gAmp;
      var gI: i32 = 0;
      var gLooking: bool = true;
      for (var j: i32 = 0; j <= gSteps + gSun + fr.u_zero; j++) {
        let t: f32 = select(-gHit + f32(j - gI) * gRise, f32(gI) * gStep, gLooking);
        let o: vec2f = select(gAt + gSunAlong * (f32(j - gI) * gRise), v_at.xz + gAlong * t, gLooking);
        let surface: f32 = -gAmp * (1.0 - ringHigh(ring_, o));
        if (gLooking) {
          let gap: f32 = t + surface;
          if (gap >= 0.0 || gI == gSteps) {
            gHit = select(select(t - gStep * gap / (gap - gWas), t, gI == 0), gAmp, gap < 0.0);
            gAt = v_at.xz + gAlong * gHit;
            gLooking = false;
            if (gSun == 0) {
              break;
            }
          } else {
            gWas = gap;
            gI++;
          }
        } else {
          gShadow = max(gShadow, clamp((surface - t) / max(0.25 * gAmp, 1e-4), 0.0, 1.0));
        }
      }
      gHollow = select(0.0, max(0.0, gHit) / gAmp, gAmp > 0.0);
      gShadow *= gDeep;
    }
    let kColour: vec4f = ringColour(ring_, gAt, kdx_, kdy_);
    let kShape: vec4f = ringShape(ring_, gAt, kdx_, kdy_);
    c = 2.0 * kColour.xyz * kColour.xyz * (1.0 - 0.15 * gHollow * gDeep);
    let gWet: f32 = ringMore(ring_, gAt).x;
    // (Their bumps: the light as on its finer slopes, R2.)
    let gFacing: f32 = dot(normalize(n - vec3f(4.0 * (kShape.x - 0.5), 0.0, 4.0 * (kShape.y - 0.5))), fr.u_sunTo);
    lit = max(0.0, lit + 1.10 * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
    lit *= 1.0 - 0.85 * gShadow;
    lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, n), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);
  } else if (fr.u_groundOn > 0.5 && px < 2.58) {
`,
);
swap('var<private> o: vec4f;\n', "var<private> o: vec4f;\n\n// The ring its ground is read from, none: -1; a pixel's steps on the chart, m.\nvar<private> ring_: i32 = -1;\n\nvar<private> kdx_: vec2f;\n\nvar<private> kdy_: vec2f;\n");
writeFileSync(join(made, 'near_kept.wgsl'), s);

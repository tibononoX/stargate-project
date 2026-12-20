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

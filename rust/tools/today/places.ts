// Today's shaders that draw no view, put together for modules.mjs: where trees and stones grow, how a piece of land is made, an air's tables, the sky's
// picture, the aurora, the ground's textures: worlds/places/. From the root:
//   npx tsx --conditions=development rust/tools/today/places.ts
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { MAKER_FS } from '../../../web/src/tuner/camera/terrainGlsl.ts';
import { RIBBONS } from '../../../web/src/tuner/camera/aurora.ts';
import { AIR_GLSL, MANY } from '../../../web/src/tuner/camera/globeGlsl.ts';
import { PAINT_FS } from '../../../web/src/tuner/camera/groundPaint.ts';
import { SKY_LIGHT_FS } from '../../../web/src/tuner/camera/skyLight.ts';
import { GROWN_FS, LIES_FS, ROOF_FS, UNDER_FS } from '../../../web/src/tuner/camera/treePlacesGlsl.ts';
import { WORLD_GLSL } from '../../../web/src/tuner/camera/worldGlsl.ts';

/** A shader its file keeps to itself: read from its text, with what it names there. */
function kept(file: string, name: string, names: Record<string, unknown>): string {
  const text = readFileSync(resolve(import.meta.dirname, '../../../web/src/tuner/camera', file), 'utf8');
  const from = text.indexOf(`const ${name} = \``) + `const ${name} = `.length;
  return new Function(...Object.keys(names), `return ${text.slice(from, text.indexOf('`;', from) + 1)}`)(...Object.values(names)) as string;
}
const sky = { AIR_GLSL, WORLD_GLSL, MANY, SKY_VIEW: { wide: 256, high: 128 } };

// (`u_origin` is the chart's for all the others.)
const to = resolve(import.meta.dirname, '../../worlds/places');
mkdirSync(to, { recursive: true });
/**
 * The ground as the game shows it: three of its cracks and gaps come out of the browser's Direct3D compiler with a factor less than is written (t (3 - 2 t), not
 * t t (3 - 2 t)), fainter. What players see is what is kept (desk/tests/whole.rs holds the pictures).
 */
function asSeen(paint: string): string {
  const out = paint.replace(/smoothstep\(0\.0, (0\.04|0\.05|0\.1), (c\.y - c\.x|g\.y - g\.x)\)/g, 'fainter_($1, $2)');
  if (out.split('fainter_(').length !== 4) throw new Error('paint: not its three cracks');
  return out.replace('vec3 cells(', 'float fainter_(float w, float x) { float t = clamp(x / w, 0.0, 1.0); return t * (3.0 - 2.0 * t); }\nvec3 cells(');
}
const all = {
  grown: GROWN_FS,
  roof: ROOF_FS,
  under: UNDER_FS,
  lies: LIES_FS,
  maker: MAKER_FS.replaceAll('u_origin', 'u_making'),
  many: kept('glSky360.ts', 'MANY_FS', sky),
  skylight: SKY_LIGHT_FS(AIR_GLSL),
  skyview: kept('glSky360.ts', 'VIEW_FS', sky),
  // (Some of the aurora's names are the sky's for something else.)
  aurora: kept('glAurora.ts', 'FS', { RIBBONS }).replace(/\bu_(night|eye|pole|oval|heights|state|time|main|top|low|steps)\b/g, 'u_aurora_$1'),
  paint: asSeen(
    PAINT_FS.replace(/\bu_(material|variant|seed)\b/g, 'u_paint_$1').replace(/\bpaint\(/g, 'painted(').replace(/\bstep_\b/g, 'edged_'),
  ),
};
for (const [name, text] of Object.entries(all)) writeFileSync(join(to, `${name}.frag`), text);

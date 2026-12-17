// Where trees and stones grow, and how a piece of land is made, today's shaders for it put together, for modules.mjs: worlds/places/. From the root:
//   npx tsx --conditions=development rust/tools/today/places.ts
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { MAKER_FS } from '../../../web/src/tuner/camera/terrainGlsl.ts';
import { GROWN_FS, LIES_FS, ROOF_FS, UNDER_FS } from '../../../web/src/tuner/camera/treePlacesGlsl.ts';

// (`u_origin` is the chart's for all the others.)
const to = resolve(import.meta.dirname, '../../worlds/places');
mkdirSync(to, { recursive: true });
for (const [name, text] of Object.entries({ grown: GROWN_FS, roof: ROOF_FS, under: UNDER_FS, lies: LIES_FS, maker: MAKER_FS.replaceAll('u_origin', 'u_making') })) writeFileSync(join(to, `${name}.frag`), text);

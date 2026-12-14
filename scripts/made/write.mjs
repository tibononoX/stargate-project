// For the made sounds' fitter (fit.mts): writes web/src/lib/ambience/craftMade.ts from made-<name>.json in the folder it runs from:
//   node scripts/made/write.mjs <path to craftMade.ts>
import { readFileSync, writeFileSync } from 'node:fs';
const SOUNDS = [
  ['HOVER', 'hoverLoop', 'jumperhoverloop.wav, its steady part (past its first 0.35 s) three times over, made to loop'],
  ['FLIGHT', 'flightLoop', 'jumperengineloop.wav, its steady part (past its first second) three times over, made to loop'],
  ['POWER_UP', 'startup', 'startup.mp3'],
  ['PODS_OUT', 'podsOutLong', "drivepods1.mp3, its steady part drawn out to its pods' 2.4 s"],
  ['PODS_IN', 'podsInLong', 'drivepods2.mp3, the same'],
  ['POWER_DOWN', 'powerDown', 'jumperpowerdown.wav'],
  ['RAMP_RUN', 'rampRun', "jumperreardoor.wav, up to its clunk, its steady part drawn out to its ramp's 3 s, faded at its end"],
  ['RAMP_CLUNK', 'rampClunk', 'jumperreardoor.wav, from its clunk on'],
];
let out = "// The puddle jumper's sounds as made sounds (madeSound.ts), each fitted to the Carter Addon Pack's own (named on each), not taken from it: written\n// by the fitter (scripts/made/, docs/jumper-plan/11-flown/02-then.md), not by hand. Data.\nimport type { Made } from './madeSound.ts';\n\n";
for (const [name, file, from] of SOUNDS) {
  const m = JSON.parse(readFileSync(`made-${file}.json`, 'utf8'));
  out += `/** After its ${from}. */\nexport const ${name}: Made = {\n  length: ${Number(m.length.toFixed(3))},\n  step: ${m.step},\n  top: ${m.top},\n${m.loop ? `  loop: ${m.loop},\n` : ''}  noise: [\n${m.noise.map((r) => `    '${r}',`).join('\n')}\n  ],\n  tones: [\n${m.tones.map((t) => `    { at: ${t.at}, f: [${t.f.map((v) => Number(v.toFixed(1))).join(', ')}], a: '${t.a}' },`).join('\n')}\n  ],\n};\n`;
}
writeFileSync(process.argv[2], out);
console.log('written', out.length, 'bytes');

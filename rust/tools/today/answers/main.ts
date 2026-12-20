// Today's answers, written from the TypeScript at one commit, for the Rust to be held to (docs/rust-plan/05): rust/answers/, kept out of the repository (it is
// large), made again by this:
//   npx tsx --conditions=development rust/tools/today/answers/main.ts [seeds: 1000] [folder: rust/answers] [--no-places]
import { execFileSync, spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { dialled } from './dial.ts';
import { facts, STORED, sums } from './facts.ts';
import { map, WHOLE } from './maps.ts';
import { more } from './more.ts';
import { Out } from './out.ts';

/** Today's game as the Rust is held to it. Its rules changed since: nothing is written. */
export const COMMIT = '0f9e809b76d2ca0af1520a8f846ebdb219740b72';
/** A world with air, one with craters. */
const KEPT = [3000, 107];
/** Worlds whose skies are told at hours: a giant's moon, two suns, three; without air; other planets and moons. */
const HOURS: readonly (readonly [number, number | string])[] = [
  [3000, '-'], [41, '-'], [66, '-'], [161, '-'], [114, '-'], [107, '-'], [4, '-'], [11, '-'], [2, '-'],
  [3000, 'planet-3000-3-moon-3'], [161, 3], [66, 'planet-66-4-1'], [107, 'planet-107-4-4'], [5, 0],
];
const RULES = ['packages/shared/src', 'web/src'];

const top = resolve(import.meta.dirname, '../../../..');
const [first = '1000', folder = 'rust/answers', seed, body] = process.argv.slice(2);

if (first === 'world') {
  // (A process a world: the page's world is read from its address as the modules load.)
  const search = `?seed=${seed}${body && body !== '-' ? `&body=${body}` : ''}&still`;
  (globalThis as { location?: unknown }).location = { search, href: `http://localhost/${search}` };
  const { samples } = await import('./samples.ts');
  const { rules } = await import('./rules.ts');
  if (folder && process.argv[6] === 'hours') {
    const { hours } = await import('./hours.ts');
    hours(new Out(folder));
    process.exit();
  }
  // (Another body of the system: its numbers alone, its planet made first.)
  if (body && body !== '-') (await import('../../../../web/src/tuner/camera/globe.ts')).planet();
  else samples(new Out(folder));
  rules(new Out(folder), body ? 400 : 4000);
  // (A few kept in the repository, for the tests where the rest is not: GitHub's.)
  if (!body && KEPT.includes(Number(seed))) rules(new Out(join(top, 'rust/world/tests/given/today')), 300);
} else if (first === 'trees') {
  // (The plants alone, again: `... main.ts trees [folder]`. Their code is the same since the commit, though other rules have changed.)
  const changed = spawnSync('git', ['diff', '--stat', COMMIT, '--', 'web/src/tuner/trees', 'web/src/tuner/camera/worldTrees.ts'], { cwd: top, encoding: 'utf8' }).stdout.trim();
  if (changed) throw new Error(`the trees are not those of ${COMMIT}:\n${changed}`);
  (await import('./trees.ts')).trees(new Out(resolve(top, folder)), 60);
} else if (first === 'meshed') {
  // (Its trees' meshes, from the species written whole: `... main.ts meshed [folder]`, after `trees`. Some minutes.)
  (await import('./meshed.ts')).meshed(new Out(resolve(top, folder)), resolve(top, folder));
} else if (first === 'plants') {
  // (The plants among its things, and the Rust's numbers for them: `... main.ts plants [folder]`. Some seconds.)
  await (await import('./plants.ts')).plants(new Out(resolve(top, folder)), top);
} else if (first === 'grass') {
  (await import('./grass.ts')).grass(new Out(resolve(top, folder)));
} else if (first === 'rig') {
  (await import('./rig.ts')).rig(new Out(resolve(top, folder)));
} else if (first === 'walk') {
  const walking = await import('./walk.ts');
  walking.walk(new Out(resolve(top, folder)));
  walking.rocksMet(new Out(resolve(top, folder)));
} else if (first === 'rocks') {
  // (Its rocks: `... main.ts rocks [folder]`. Some seconds.)
  (await import('./rocks.ts')).rocks(new Out(resolve(top, folder)));
} else if (first === 'gateDrawn') {
  // (What the card is told as Play in 3D draws its gate: `... main.ts gateDrawn [folder]`. Some seconds. Its modules read the page's world as they load.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  await (await import('./gateDrawn.ts')).gateDrawn(new Out(resolve(top, folder)));
} else if (first === 'horizonDrawn') {
  // (What the card is told as Play in 3D draws its gate's event horizon, its picture then its sheet: `... main.ts horizonDrawn [folder]`. Some seconds.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  await (await import('./horizonDrawn.ts')).horizonDrawn(new Out(resolve(top, folder)), top);
} else if (first === 'vortexDrawn') {
  // (What the card is told as Play in 3D draws its gate's kawoosh: `... main.ts vortexDrawn [folder]`. Some seconds.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  await (await import('./vortexDrawn.ts')).vortexDrawn(new Out(resolve(top, folder)), top);
} else if (first === 'personDrawn') {
  // (Today's character: his model, his recorded motion, his body in motion, and what the card is told as he is drawn: `... main.ts personDrawn [folder]`. A minute or so.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  await (await import('./personDrawn.ts')).personDrawn(new Out(resolve(top, folder)), top);
} else if (first === 'jumperCabin') {
  // (The puddle jumper's inside, its cockpit and its aft cabin, at its four levels of detail: `... main.ts jumperCabin [folder]`. Some seconds.)
  (await import('./jumperCabin.ts')).jumperCabin(new Out(resolve(top, folder)));
} else if (first === 'jumperPods') {
  // (The puddle jumper's side, its drive pods and its weapon bays, at its four levels of detail: `... main.ts jumperPods [folder]`. Some seconds.)
  (await import('./jumperPods.ts')).jumperPods(new Out(resolve(top, folder)));
} else if (first === 'tripDrawn') {
  // (A trip through the wormhole, moment by moment, and what the card is told as it is drawn: `... main.ts tripDrawn [folder]`. Some ten seconds.)
  (await import('./tripDrawn.ts')).tripDrawn(new Out(resolve(top, folder)));
} else if (first === 'dhdDrawn') {
  // (What the card is told as Play in 3D draws its DHD, on three worlds: `... main.ts dhdDrawn [folder]`. A process a world, some seconds each.)
  if (seed) {
    (globalThis as { location?: unknown }).location = { search: `?seed=${seed}&still`, href: `http://localhost/?seed=${seed}&still` };
    await (await import('./dhdDrawn.ts')).dhdDrawn(new Out(resolve(top, folder)), Number(seed));
    process.exit();
  }
  for (const s of [3000, 107, 41]) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'dhdDrawn', folder, String(s)], { cwd: top, stdio: 'inherit' });
} else if (first === 'jumperDrawn') {
  // (The puddle jumper as Play in 3D draws it, its model, its draw list, what one walks on in it: `... main.ts jumperDrawn [folder]`. Some ten seconds.)
  await (await import('./jumperDrawn.ts')).jumperDrawn(new Out(resolve(top, folder)));
} else if (first === 'aboard') {
  // (Walking aboard the puddle jumper, its parts used, its lamps, sitting in it: `... main.ts aboard [folder]`. Some seconds. Its modules read the page's world as they load.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  (await import('./aboard.ts')).aboard(new Out(resolve(top, folder)));
  await (await import('./seats.ts')).seats(new Out(resolve(top, folder)), top);
} else if (first === 'vortex') {
  // (The wormhole as it opens and closes, and its surface's pure parts: `... main.ts vortex [folder]`. Some seconds.)
  (await import('./vortex.ts')).vortex(new Out(resolve(top, folder)));
} else if (first === 'dhd') {
  // (The DHD, its keys, its mesh and its rules: `... main.ts dhd [folder]`. A second.)
  (await import('./dhd.ts')).dhd(new Out(resolve(top, folder)));
} else if (first === 'gating') {
  // (What the gate shows of its state and how its parts move, over whole dials: `... main.ts gating [folder]`. Some seconds.)
  (await import('./gating.ts')).gating(new Out(resolve(top, folder)));
} else if (first === 'dhdUse') {
  // (The DHD used by hand in Play in 3D: `... main.ts dhdUse [folder]`. A second.)
  (await import('./dhdUse.ts')).dhdUse(new Out(resolve(top, folder)));
} else if (first === 'gate3d') {
  // (Its gate's meshes: `... main.ts gate3d [folder]`. A second or two.)
  (await import('./gate3d.ts')).gate3d(new Out(resolve(top, folder)));
} else if (first === 'gateBack') {
  // (Its gate's side and back, a mesh each: `... main.ts gateBack [folder]`. A second.)
  (await import('./gateBack.ts')).gateBack(new Out(resolve(top, folder)));
} else if (first === 'gateLight') {
  // (The gate's own light on its world, the block's numbers and the eye's meter's: `... main.ts gateLight [folder]`. A second.)
  (globalThis as { location?: unknown }).location = { search: '?seed=3000&still', href: 'http://localhost/?seed=3000&still' };
  (await import('./gateLight.ts')).gateLight(new Out(resolve(top, folder)));
} else if (first === 'gateFoot') {
  // (The ground at its gate's foot and what its years laid on it, on the eight worlds whose places are kept: `... main.ts gateFoot [folder]`. A process a world, some ten seconds each.)
  if (seed) {
    (globalThis as { location?: unknown }).location = { search: `?seed=${seed}&still`, href: `http://localhost/?seed=${seed}&still` };
    (await import('./gateFoot.ts')).gateFoot(new Out(resolve(top, folder)));
    process.exit();
  }
  for (const s of STORED) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'gateFoot', folder, String(s)], { cwd: top, stdio: 'inherit' });
} else if (first === 'origin') {
  // (Some 200 gates' rings and points of origin, twenty rings' meshes: `... main.ts origin [folder]`. Some seconds.)
  (await import('./origin.ts')).origin(new Out(resolve(top, folder)));
} else if (first === 'ship') {
  const ships = await import('./ship.ts');
  ships.ship(new Out(resolve(top, folder)));
  ships.aloft(new Out(resolve(top, folder)));
  ships.views(new Out(resolve(top, folder)));
} else if (first === 'binds') {
  (await import('./binds.ts')).binds(new Out(resolve(top, folder)));
} else if (first === 'space') {
  (await import('./space.ts')).space(new Out(resolve(top, folder)));
} else if (first === 'grown') {
  // (Its trees' skeletons, from the species written whole: `... main.ts grown [folder]`, after `trees`. Some minutes.)
  (await import('./grown.ts')).grown(new Out(resolve(top, folder)), resolve(top, folder));
} else {
  const changed = spawnSync('git', ['diff', '--stat', COMMIT, '--', ...RULES], { cwd: top, encoding: 'utf8' }).stdout.trim();
  if (changed) throw new Error(`the rules are not those of ${COMMIT}:\n${changed}`);
  // (Only here: these load the page's world, which the other way reads from its address first.)
  const [{ bodies, LANDS, lands }, { discs, nights, skies }, { trees }] = await Promise.all([import('./bodies.ts'), import('./skies.ts'), import('./trees.ts')]);
  const out = new Out(resolve(top, folder));
  const from = performance.now();
  const done = (what: string) => console.log(`${((performance.now() - from) / 1000).toFixed(0)} s: ${what}`);
  sums(out);
  sums(new Out(join(top, 'rust/base/tests/given')));
  dialled(out);
  facts(out, Number(first));
  more(out, Math.min(300, Number(first)));
  done(`the facts of ${first} seeds`);
  bodies(out, 60);
  lands(out);
  for (const [s, which] of LANDS) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'world', out.folder, String(s), String(which)], { cwd: top, stdio: 'inherit' });
  done('the other worlds of 60 systems and more');
  skies(out, 60);
  discs(out);
  nights(out, 1200);
  done('the light, the bodies and the stars of 60 skies and more');
  trees(out, 60);
  done('the plants of 60 worlds and more');
  for (const s of STORED) map(out, s);
  map(out, STORED[0]!, WHOLE);
  done(`the maps of ${STORED.length} worlds`);
  if (process.argv.includes('--no-places')) process.exit();
  for (const s of STORED) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'world', out.folder, String(s)], { cwd: top, stdio: 'inherit' });
  done('their places');
  for (const [s, which] of HOURS) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'world', out.folder, String(s), String(which), 'hours'], { cwd: top, stdio: 'inherit' });
  done('fourteen worlds\' skies at hours');
  writeFileSync(join(out.folder, 'from.txt'), `${COMMIT}\n${process.version} ${process.arch}\n`);
}

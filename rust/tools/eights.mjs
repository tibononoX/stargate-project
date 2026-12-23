// The land's rules by eights in a page's engine (Node's is Chromium's): held to one at a time, to the bit, and timed (rust/docs/systems/numbers.md).
//   node tools/eights.mjs <eights.wasm> [places]     built by: cargo build --profile live --target wasm32-unknown-unknown -p desk --no-default-features --example eights
import { readFileSync } from 'node:fs';

const [file, places = '100000'] = process.argv.slice(2);
const module = new WebAssembly.Module(readFileSync(file));
// (It asks the page for nothing it uses here.)
const none = {};
for (const { module: m, name, kind } of WebAssembly.Module.imports(module)) (none[m] ??= {})[name] = kind === 'function' ? () => 0 : undefined;
const { made, apart, worked, words } = new WebAssembly.Instance(module, none).exports;

let wrong = words(20_000);
console.log(`its words, by eights against one: ${wrong} answers differ`);
for (const [kind, name] of ['living', 'living, with its ranges', 'airless'].entries()) {
  const h = made(kind, Number(places));
  const differ = [0.5, 20, 200].map((px) => apart(h, px));
  wrong += differ.reduce((a, b) => a + b);
  // (The best of five: the first are not compiled at their quickest yet.)
  const ns = (craters, eights) => {
    let best = Infinity;
    for (let k = 0; k < 5; k++) {
      const from = performance.now();
      worked(h, craters, eights);
      best = Math.min(best, performance.now() - from);
    }
    return ((best * 1e6) / Number(places)).toFixed(0);
  };
  console.log(`${name}: ${differ.join(', ')} of ${places} places differ; ns a point, one at a time and by eights: relief ${ns(0, 0)} and ${ns(0, 1)}, craters ${ns(1, 0)} and ${ns(1, 1)}`);
}
process.exit(wrong ? 1 : 0);

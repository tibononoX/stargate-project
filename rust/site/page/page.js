// The page round the game (docs/systems/the-page.md): Chromium alone, the game's code and its sound's clips fetched, then Play.
// The page's own words in its address, not the game's: ?faults (see below), ?play (started at once, its sound silent till a click).
const OWN = ['faults', 'play'];
// Each of its other threads' stack, bytes: as large as a computer's that makes a world.
const STACK = 8 << 20;
const $ = (id) => document.getElementById(id);
const state = (text) => { $('state').textContent = text; };
const firefox = /firefox|fxios/i.test(navigator.userAgent);

if (firefox) {
  state('Stargate Galaxy runs in Chromium browsers for now: Chrome, Edge.');
} else if (!navigator.gpu) {
  state('This browser has no WebGPU: Stargate Galaxy needs a recent Chrome or Edge.');
} else {
  load().catch((e) => state(`It could not be loaded: ${e}`));
}

// (The card's first faults kept, for who looks: ?faults lists them in window.faults, and in the console.)
if (new URLSearchParams(location.search).has('faults') && navigator.gpu) {
  window.faults = [];
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const d = await ask.apply(this, a);
    d.addEventListener('uncapturederror', (e) => { if (window.faults.length < 40) { window.faults.push(e.error.message); console.error(e.error.message); } });
    return d;
  };
  // (The game's own scopes too: a page answers them later than the game looks, so it never hears them.)
  const pop = GPUDevice.prototype.popErrorScope;
  GPUDevice.prototype.popErrorScope = function () {
    return pop.call(this).then((e) => { if (e && window.faults.length < 40) { window.faults.push(e.message); console.error(e.message); } return e; });
  };
}

// The game's other threads: Workers on its memory, each up before the game starts. None, if it was built without them (tools/web.ps1).
async function hands(site, many) {
  const told = { module_or_path: site.default.__wbindgen_wasm_module, memory: window.game.memory, thread_stack_size: STACK };
  await Promise.all(Array.from({ length: many }, () => new Promise((up, fails) => {
    const w = new Worker('hand.js', { type: 'module' });
    w.onmessage = up;
    w.onerror = (e) => { state(`One of its threads stopped: ${e.message}`); fails(new Error(e.message)); };
    w.postMessage(told);
  })));
}

async function load() {
  const from = performance.now();
  const [site, clips] = await Promise.all([
    // (Its memory left where whoever measures it finds it.)
    import('./site.js').then(async (m) => { window.game = { memory: (await m.default({ module_or_path: 'site_bg.wasm' })).memory }; return m; }),
    fetch('sounds/list.json').then((r) => r.json()).then((names) => Promise.all(names.map(async (n) => [n, new Uint8Array(await (await fetch(`sounds/${n}.mp3`)).arrayBuffer())]))),
  ]);
  const loaded = performance.now() - from;
  const bytes = performance.getEntriesByType('resource').reduce((sum, r) => sum + (r.transferSize || r.encodedBodySize || 0), 0);
  window.loaded = { ms: Math.round(loaded), bytes };
  $('took').textContent = `${(bytes / 1e6).toFixed(1)} MB in ${(loaded / 1000).toFixed(1)} s`;
  state('Ready.');
  $('play').hidden = false;
  const play = async () => {
    $('play').hidden = true;
    state('Making the world…');
    // (Its first frame painted before the game takes the page's thread for its world.)
    await new Promise((r) => setTimeout(r, 30));
    const starting = new site.Starting();
    for (const [name, mp3] of clips) starting.clip(name, mp3);
    const args = [...new URLSearchParams(location.search)].filter(([k]) => !OWN.includes(k)).map(([k, v]) => (v ? `--${k}=${v}` : `--${k}`));
    const begun = performance.now();
    try {
      window.game.hands = starting.hands(navigator.hardwareConcurrency || 4);
      await hands(site, window.game.hands);
      await site.start(starting, args, $('game'));
      window.started = { ms: Math.round(performance.now() - begun) };
      $('start').remove();
      $('game').focus();
    } catch (e) {
      state(`It could not start: ${e}`);
    }
  };
  if (new URLSearchParams(location.search).has('play')) play();
  else $('play').addEventListener('click', play, { once: true });
}

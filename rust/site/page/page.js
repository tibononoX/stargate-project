// The page round the game (docs/systems/the-page.md): Chromium alone, the game's code and its sound's clips fetched, then Play.
// (Its address says ?seed= as well as ?world=: the Star system viewer's links do, made for the 3D game that was there before.)
// The page's own words in its address, not the game's: ?faults (see below), ?play (started at once, its sound silent till a click).
const OWN = ['faults', 'play'];
// Where the names of the worlds' packs are kept, the last played first; how many bytes of packs are read before the game starts: some two places.
const PLAYED = 'stargate-galaxy/worlds';
const READ = 160e6;
// A file of the page's own folder, wherever the page itself is.
const file = (name) => new URL(name, import.meta.url);
// Each of its other threads' stack, bytes: as large as a computer's that makes a world.
const STACK = 8 << 20;
const $ = (id) => document.getElementById(id);
const state = (text) => { $('state').textContent = text; };
const firefox = /firefox|fxios/i.test(navigator.userAgent);

// What it holds is let go of as it is left: its threads, its card's memory, its open file. The browser did it in its own time, and the next page waited.
const leaving = [];
addEventListener('pagehide', (e) => { if (!e.persisted) leaving.splice(0).forEach((lets) => lets()); });
if (navigator.gpu) {
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const d = await ask.apply(this, a);
    leaving.push(() => d.destroy());
    return d;
  };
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
async function hands(site, lives) {
  const told = { module_or_path: site.default.__wbindgen_wasm_module, memory: window.game.memory, thread_stack_size: STACK };
  await Promise.all(Array.from(lives, (life) => new Promise((up, fails) => {
    const w = new Worker(file('hand.js'), { type: 'module' });
    leaving.push(() => w.terminate());
    w.onmessage = up;
    w.onerror = (e) => { state(`One of its threads stopped: ${e.message}`); fails(new Error(e.message)); };
    w.postMessage({ ...told, life });
  })));
}

// What was made of the worlds at the visits before, read while the page loads; then what is made at this one, written (kept.js).
const played = () => { try { return JSON.parse(localStorage.getItem(PLAYED)) ?? []; } catch { return []; } };
function keeper() {
  const files = new Worker(file('kept.js'), { type: 'module' });
  leaving.push(() => files.terminate());
  const had = new Promise((there) => {
    files.onmessage = ({ data }) => {
      if (data.wrong) console.info(`not kept: ${data.wrong}`);
      if (data.when) window.packs = data.when.map((ms) => Math.round(ms - performance.timeOrigin));
      there(data.had ?? []);
    };
    files.onerror = () => there([]);
    files.postMessage({ does: 'read', order: played(), most: READ });
  });
  const whole = (name, at) => files.postMessage({ does: 'whole', name, at });
  const keep = (making) => {
    const made = making.worlds();
    if (made.length) localStorage.setItem(PLAYED, JSON.stringify([...new Set([...made.reverse(), ...played()])].slice(0, 40)));
    const one = making.to_keep();
    if (!one) return;
    const [name, bytes] = [one.name(), one.bytes()];
    window.game.kept = (window.game.kept ?? 0) + bytes.byteLength;
    files.postMessage({ does: 'write', name, bytes }, [bytes.buffer]);
  };
  return { had, whole, keep };
}

async function load() {
  const from = performance.now();
  const files = keeper();
  const [site, clips] = await Promise.all([
    // (Its memory left where whoever measures it finds it.)
    import('./site.js').then(async (m) => { window.game = { memory: (await m.default({ module_or_path: file('site_bg.wasm') })).memory }; return m; }),
    fetch(file('sounds/list.json')).then((r) => r.json()).then((names) => Promise.all(names.map(async (n) => [n, new Uint8Array(await (await fetch(file(`sounds/${n}.mp3`))).arrayBuffer())]))),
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
    const packs = await files.had;
    window.loaded.had = Math.round(performance.now());
    for (const { name, bytes } of packs.splice(0)) {
      window.game.had = (window.game.had ?? 0) + bytes.byteLength;
      files.whole(name, starting.had(name, new Uint8Array(bytes)));
    }
    const args = [...new URLSearchParams(location.search)].filter(([k]) => !OWN.includes(k)).map(([k, v]) => [k === 'seed' ? 'world' : k, v]).map(([k, v]) => (v ? `--${k}=${v}` : `--${k}`));
    const begun = performance.now();
    try {
      const lives = starting.hands(navigator.hardwareConcurrency || 4);
      window.game.hands = lives.length;
      await hands(site, lives);
      const making = starting.making();
      await site.start(starting, args, $('game'));
      setInterval(() => files.keep(making), 500);
      window.started = { at: Math.round(begun), ms: Math.round(performance.now() - begun) };
      $('start').remove();
      $('game').focus();
    } catch (e) {
      state(`It could not start: ${e}`);
    }
  };
  if (new URLSearchParams(location.search).has('play')) play();
  else $('play').addEventListener('click', play, { once: true });
}

// (Last: all it calls is there by now.)
if (firefox) {
  state('Stargate Galaxy runs in Chromium browsers for now: Chrome, Edge.');
} else if (!navigator.gpu) {
  state('This browser has no WebGPU: Stargate Galaxy needs a recent Chrome or Edge.');
} else {
  load().catch((e) => state(`It could not be loaded: ${e}`));
}

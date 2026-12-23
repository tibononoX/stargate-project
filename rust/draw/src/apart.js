// The browser compiles a program on the card's own thread, all else waiting, unless it is asked for apart (create…PipelineAsync): then several at
// once. Our card's library (wgpu) has the first way alone. So its call, while one is `now`, begins the other; made again once that has come, it is
// given what came (making.rs).
let now = null;

// How many at a time: the browser would take a thread of the computer for each, all of them at once, and nothing else on it would move (the owner,
// 2026-12-23: "make sure it leave just enough room for the CPU to not be overwhelmed"). A quarter of its threads left free, one for the page, `jobs`
// for the game's own.
const most = (threads, jobs) => Math.max(1, threads - Math.max(1, threads >> 2) - 1 - jobs);

export function heard(device, jobs) {
  if (device.apart) return;
  device.apart = true;
  const atMost = most(navigator.hardwareConcurrency || 4, jobs);
  const waits = [];
  let busy = 0;
  // (In the order they were asked: the longest first, `Programs`.)
  const next = () => {
    while (busy < atMost && waits.length) {
      busy++;
      waits.shift()().finally(() => { busy--; next(); });
    }
  };
  const text = device.createShaderModule.bind(device);
  // (Of one that has come, nothing is compiled again: its texts neither.)
  device.createShaderModule = (d) => (now?.made ? {} : text(d));
  for (const kind of ['Render', 'Compute']) {
    const atOnce = device[`create${kind}Pipeline`].bind(device);
    const apart = device[`create${kind}PipelineAsync`].bind(device);
    device[`create${kind}Pipeline`] = (d) => {
      const one = now;
      if (!one) return atOnce(d);
      if (!one.made) {
        waits.push(() => apart(d).then((p) => { one.made = p; }, (e) => { one.wrong = `${d.label}: ${e?.message || 'refused'}`; }));
        next();
      }
      return one.made ?? {};
    };
  }
}
export const one = () => ({ made: null, wrong: '' });
export const during = (o) => { now = o ?? null; };
export const came = (o) => !!o.made;
export const wrong = (o) => o.wrong;

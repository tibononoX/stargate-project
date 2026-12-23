// The browser compiles a program on the card's own thread, all else waiting, unless it is asked for apart (create…PipelineAsync): then several at
// once. Our card's library (wgpu) has the first way alone. So its call, while one is `now`, begins the other; made again once that has come, it is
// given what came (making.rs).
let now = null;

export function heard(device) {
  if (device.apart) return;
  device.apart = true;
  const text = device.createShaderModule.bind(device);
  // (Of one that has come, nothing is compiled again: its texts neither.)
  device.createShaderModule = (d) => (now?.made ? {} : text(d));
  for (const kind of ['Render', 'Compute']) {
    const atOnce = device[`create${kind}Pipeline`].bind(device);
    const apart = device[`create${kind}PipelineAsync`].bind(device);
    device[`create${kind}Pipeline`] = (d) => {
      const one = now;
      if (!one) return atOnce(d);
      if (!one.made) apart(d).then((p) => { one.made = p; }, (e) => { one.wrong = `${d.label}: ${e?.message || 'refused'}`; });
      return one.made ?? {};
    };
  }
}
export const one = () => ({ made: null, wrong: '' });
export const during = (o) => { now = o ?? null; };
export const came = (o) => !!o.made;
export const wrong = (o) => o.wrong;

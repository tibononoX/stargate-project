// Our card's library (wgpu 31) leaves out, in a page, the set a pass counts into; the card then refuses what is counted, and all its frame with it: black
// or still, as soon as the sun was in sight. So the set made is caught here, and put in the pass that is told of it (sunseen.rs).
let [last, now, heard] = [null, null, false];

// A set made by `device` is caught from now on.
export function catches(device) {
  if (!heard) {
    heard = true;
    const begin = GPUCommandEncoder.prototype.beginRenderPass;
    GPUCommandEncoder.prototype.beginRenderPass = function (d) {
      if (now) d.occlusionQuerySet = now;
      now = null;
      return begin.call(this, d);
    };
  }
  if (device.caught) return;
  device.caught = true;
  const made = device.createQuerySet.bind(device);
  device.createQuerySet = (d) => (last = made(d));
}
export const caught = () => last;
// The next pass begun counts into it.
export const into = (set) => { now = set; };

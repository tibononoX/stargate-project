// A plant in the wind (plants.ts: what each kind sounds like, its loops), played live: the near ones' leaves, a branch here
// and there in a light air, the whole crown in a wind; those upwind, duller, each gust there first; the sough off needles,
// twigs and stems, upwind and downwind, its pitch climbing as the gust goes by. So a gust is heard coming from its side,
// passing and going on. Its highs end where the leaves' do; rain-soaked ones are limp: duller.
import type { BedPlayer, Graph, Outs } from './kit.ts';
import { byBlock, chain, clamp01, to } from './kit.ts';
import { PLANTS, inWind, rushing, soughPitch, thickness, type Plant, type PlantLayer } from './plants.ts';

/** The loops brought to -14 dB (RMS 0.2) at level 1: the leaves' (made at 0.08), the air's through a band an octave or so wide. */
const LEAVES = 2.5;
const SOUGH = 3.6;
/** How loud the upwind stand is against the near one. */
const FAR = 0.6;

export function plantBed(g: Graph, outs: Outs, at: number, plant: Plant): BedPlayer {
  const { kind, seed } = plant;
  const { sough, touch } = PLANTS[kind];
  const out = g.gain();
  out.connect(outs.dry);
  const top = Math.min(12000, 1.1 * (touch?.band[1] ?? 12000));
  const damp = g.filter('lowpass', top);
  damp.connect(out);
  const loop = (p: Graph, layer: PlantLayer, t: number) => p.play(`plant:${kind}:${seed}:${layer}`, { kind: 'plant', plant: kind, seed, layer, rate: g.ctx.sampleRate }, t);
  const near = (['stir', 'rush'] as const).map((layer) =>
    g.part((p, t) => {
      const gain = p.gain();
      chain(loop(p, layer, t), gain, damp);
      return gain;
    }),
  );
  const far = g.part((p, t) => {
    const gain = p.gain();
    const pan = p.panner(0);
    byBlock(pan.pan);
    chain(loop(p, 'rush', t), p.filter('lowpass', 0.55 * touch!.band[1], 0.5), gain, pan, out);
    return { gain, pan };
  });
  // (Two stands, their needles or twigs not quite as thick.)
  const mm = thickness(plant);
  const soughs = [0.9, 1.2].map((k) =>
    g.part((p, t) => {
      const band = p.filter('bandpass', 1000, sough?.q ?? 1);
      const gain = p.gain();
      const pan = p.panner(0);
      byBlock(pan.pan);
      chain(p.loop('air', t), band, gain, pan, out);
      return { band, gain, pan, mm: k * mm };
    }),
  );
  const whole = 1 / Math.sqrt(1 + FAR ** 2 + (sough?.share ?? 0) ** 2);
  const wide = plant.amount >= 0.5;
  return {
    set(level, p, t) {
      const v = p.speed ?? 0;
      const ahead = p.ahead ?? v;
      const past = p.past ?? v;
      const side = Math.max(-1, Math.min(1, p.upwind ?? 0));
      // (The bed's level is the loudest of the three places' just now.)
      const most = inWind(kind, Math.max(v, ahead, past)) || 1;
      to(out.gain, level * whole, t);
      to(damp.frequency, top * (1 - 0.5 * clamp01(p.wet ?? 0)), t);
      const x = (rushing(kind, v) * Math.PI) / 2;
      [Math.cos(x), Math.sin(x)].forEach((share, i) => {
        const gain = near[i]!.on(share > 0.02, t);
        if (gain) to(gain.gain, (LEAVES * share * inWind(kind, v)) / most, t);
      });
      const there = Math.sin((rushing(kind, ahead) * Math.PI) / 2);
      const f = far.on(wide && there > 0.02, t);
      if (f) {
        to(f.gain.gain, (LEAVES * FAR * there * inWind(kind, ahead)) / most, t);
        to(f.pan.pan, 0.8 * side, t);
      }
      [ahead, past].forEach((speed, i) => {
        const s = soughs[i]!.on(sough !== undefined && speed > PLANTS[kind].from, t);
        if (!s) return;
        to(s.band.frequency, soughPitch(speed, s.mm), t);
        to(s.gain.gain, (SOUGH * Math.sqrt(sough!.q) * sough!.share * inWind(kind, speed)) / most, t);
        to(s.pan.pan, (i === 0 ? 0.7 : -0.5) * (side || 0.5), t);
      });
    },
    stop: (t) => g.stop(t),
  };
}

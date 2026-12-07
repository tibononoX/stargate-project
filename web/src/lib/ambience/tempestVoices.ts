// A violent world's storm, live (tempest.ts: what it is made of): the roar, the howl climbing with the wind, the rain driven in
// sheets, following every gust and lull; and the sky's growl.
import type { BedPlayer, Graph, Outs } from './kit.ts';
import { chain, clamp01, to } from './kit.ts';
import { blowing } from './tempest.ts';

/** The loops (made at 0.08 RMS) brought to -14 dB at level 1. */
const LOOP = 2.5;

/**
 * The howl's voices: their pitch (Hz, in a 50 m/s wind), how narrow, where, how loud, and the wind (m/s) each joins from. Two so close
 * that they beat, one between any two notes, one a scream only the worst gusts bring.
 */
const HOWL = [
  { pitch: 335, q: 17, pan: -0.45, loud: 1, from: 22 },
  { pitch: 358, q: 17, pan: 0.5, loud: 0.9, from: 26 },
  { pitch: 506, q: 15, pan: 0.15, loud: 0.8, from: 32 },
  { pitch: 1040, q: 22, pan: -0.15, loud: 0.9, from: 46 },
] as const;
/**
 * The moan: what is left of the wind in a lull, low, three notes that don't belong together (a semitone and a tritone), sliding; drowned as soon as it
 * blows. The quiet before the next one is the worst of it.
 */
const MOAN = [
  { pitch: 104, pan: -0.35 },
  { pitch: 110, pan: 0.4 },
  { pitch: 147, pan: 0 },
] as const;
/** The howl's pitch against a 50 m/s wind's. */
export const howlAt = (speed: number) => Math.min(2.4, (Math.max(20, speed) / 50) ** 1.5);

export function tempestBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.storm?.() ?? outs.dry);
  const dark = g.filter('lowpass', 500, 0.6);
  const roar = g.gain(1.15 * LOOP);
  chain(g.loop('roar', at), dark, roar, out);
  // The air itself tearing past, over the roar.
  const air = g.loop('air', at);
  const tear = g.filter('bandpass', 700, 0.6);
  const torn = g.gain();
  chain(air, tear, torn, out);
  const howl = HOWL.map((voice, i) =>
    g.part((p, t) => {
      const first = p.filter('bandpass', voice.pitch, voice.q);
      const gain = p.gain();
      const pan = p.panner(voice.pan);
      p.feed(air, first);
      chain(first, gain, pan, out);
      const wet = p.gain(0.5);
      chain(pan, wet, outs.echo);
      return { first, gain, wet, wail: p.wander(first.frequency, 0.008 + 0.003 * i, 0, t), sway: p.wander(gain.gain, 0.011 + 0.002 * i, 0, t) };
    }),
  );
  const moan = MOAN.map((voice, i) => {
    const first = g.filter('bandpass', voice.pitch, 24);
    const gain = g.gain();
    const pan = g.panner(voice.pan);
    g.feed(air, first);
    chain(first, gain, pan, out);
    const wet = g.gain(0.6);
    chain(pan, wet, outs.echo);
    return { first, gain, slides: g.wander(first.frequency, 0.004 + 0.0015 * i, 0, at) };
  });
  const lash = g.part((p, t) => {
    const gain = p.gain();
    chain(p.loop('lash', t), gain, out);
    return gain;
  });
  return {
    set(level, p, t) {
      const now = p.speed ?? 0;
      // Every quarter of a second until the mixer's next: a squall strikes in half a second.
      const course = [now, p.v1 ?? now, p.v2 ?? now, p.v3 ?? now];
      const heard = howl.map((made, i) => made.on(Math.max(...course) > HOWL[i]!.from, t));
      const wet = clamp01(p.wet ?? 0);
      const driven = lash.on(wet > 0.05, t);
      course.forEach((v, k) => {
        const when = t + 0.25 * k;
        const hard = clamp01((v - 25) / 70);
        to(out.gain, level * 10 ** ((blowing(v) - blowing(now)) / 20), when, 0.25);
        to(dark.frequency, 190 + 820 * hard, when, 0.25);
        to(tear.frequency, 300 + 8 * v, when, 0.25);
        to(torn.gain, 0.45 + 1.25 * hard, when, 0.25);
        // (Against the wind's own loudness: as loud in a lull, gone in a squall.)
        const still = clamp01((38 - v) / 16);
        moan.forEach((m, i) => {
          const pitch = MOAN[i]!.pitch * (0.75 + 0.25 * (v / 28));
          to(m.first.frequency, pitch, when, 0.8);
          to(m.slides.gain, 0.12 * pitch, when, 0.8);
          to(m.gain.gain, 7.5 * still * still, when, 0.6);
        });
        heard.forEach((h, i) => {
          if (!h) return;
          const voice = HOWL[i]!;
          const joins = clamp01((v - voice.from) / 22);
          const pitch = voice.pitch * howlAt(v);
          const loud = 9 * voice.loud * joins;
          // (Each in its own time: never one machine.)
          to(h.first.frequency, pitch, when, 0.35 + 0.12 * i);
          to(h.wail.gain, 0.14 * pitch, when, 0.35);
          to(h.gain.gain, loud, when, 0.3 + 0.1 * i);
          to(h.sway.gain, 0.9 * loud, when, 0.3);
        });
        // (In sheets, as the gusts' fronts gather the rain: score.ts sheetOf.)
        if (driven) to(driven.gain, 0.36 * LOOP * Math.sqrt(wet) * (0.45 + 0.75 * hard) * 10 ** (((k < 2 ? p.sheet : p.next) ?? 0) / 20), when, 0.25);
      });
    },
    stop: (t) => g.stop(t),
  };
}

/** The sky's growl. */
export function growlBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  chain(g.loop('growl', at), out, outs.storm?.() ?? outs.dry);
  return { set: (level, _, t) => to(out.gain, LOOP * level, t), stop: (t) => g.stop(t) };
}

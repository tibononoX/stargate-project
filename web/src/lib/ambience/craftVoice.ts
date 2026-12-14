// A craft's drive as it sounds, steadily, while it runs (craft.ts: what it is made of and how it follows the craft): its layers, each a set of tones and
// of bands of noise a third of an octave wide (each band through two filters in a row: steep enough for a hum that falls 20 dB in an octave), each
// layer as loud and as high as it is asked, gliding there. One graph (kit.ts), taken down when it stops.
import { Graph, type Kit } from './kit.ts';
import type { DriveLayer, DriveMix } from './craft.ts';

/** How wide each band's filters are: two in a row, together about a third of an octave. */
export const BAND_Q = 3;
/** White noise through two such filters keeps about this share of its power per Hz of the band's middle: brought back by it. */
const fillOf = (centre: number) => Math.sqrt((48000 * BAND_Q) / centre);

type Built = { gain: GainNode; tones: { osc: OscillatorNode; f: number }[]; bands: { filters: BiquadFilterNode[]; c: number }[] };

export class CraftVoice {
  readonly out: GainNode;
  private readonly g: Graph;
  private readonly layers: Built[];

  constructor(ctx: BaseAudioContext, kit: Kit, layers: readonly DriveLayer[], at: number) {
    const g = (this.g = new Graph(ctx, kit));
    this.out = g.gain(1);
    this.layers = layers.map((layer) => {
      const gain = g.gain(0);
      gain.connect(this.out);
      const tones = layer.tones.map(([f, level]) => {
        const osc = g.oscillator('sine', f, at);
        const amp = g.gain(level);
        osc.connect(amp);
        amp.connect(gain);
        return { osc, f };
      });
      const noise = layer.noise.length ? g.loop('white', at) : null;
      const bands = layer.noise.map(([c, level]) => {
        const filters = [g.filter('bandpass', c, BAND_Q, true), g.filter('bandpass', c, BAND_Q, true)];
        const amp = g.gain(level * fillOf(c));
        noise!.connect(filters[0]!);
        filters[0]!.connect(filters[1]!);
        filters[1]!.connect(amp);
        amp.connect(gain);
        return { filters, c };
      });
      return { gain, tones, bands };
    });
  }

  /** Each layer as loud and as high as asked, reached over about `glide` s. */
  set(mix: DriveMix, at: number, glide = 0.12) {
    for (const [k, layer] of this.layers.entries()) {
      layer.gain.gain.setTargetAtTime(mix.levels[k] ?? 0, at, glide);
      const pitch = mix.pitches[k] ?? 1;
      for (const t of layer.tones) t.osc.frequency.setTargetAtTime(t.f * pitch, at, glide);
      for (const b of layer.bands) for (const f of b.filters) f.frequency.setTargetAtTime(b.c * pitch, at, glide);
    }
    this.out.gain.setTargetAtTime(mix.level, at, glide);
  }

  /** Faded out over `fade` s and taken down. */
  stop(at: number, fade = 0.3) {
    this.out.gain.setTargetAtTime(0, at, fade / 4);
    this.g.stop(at + fade);
  }
}

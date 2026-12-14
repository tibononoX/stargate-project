// A craft's drive as it sounds, steadily, while it runs (craft.ts: what it is made of and how it follows the craft): its layers, each a loop made once
// off the page's thread (madeSound.ts, render.ts 'made') and played round, as loud and as high as it is asked (its pitch its rate), gliding there. One
// graph (kit.ts), taken down when it stops.
import { Graph, type Kit } from './kit.ts';
import type { DriveLayer, DriveMix } from './craft.ts';

export class CraftVoice {
  readonly out: GainNode;
  private readonly g: Graph;
  private readonly layers: { gain: GainNode; source: AudioBufferSourceNode }[];

  constructor(ctx: BaseAudioContext, kit: Kit, layers: readonly DriveLayer[], at: number) {
    const g = (this.g = new Graph(ctx, kit));
    this.out = g.gain(1);
    this.layers = layers.map((layer, k) => {
      const gain = g.gain(0);
      gain.connect(this.out);
      const source = g.play(layer.key, { kind: 'made', made: layer.made, rate: ctx.sampleRate, seed: k + 1 }, at);
      source.connect(gain);
      return { gain, source };
    });
  }

  /** Each layer as loud and as high as asked, reached over about `glide` s. */
  set(mix: DriveMix, at: number, glide = 0.12) {
    for (const [k, layer] of this.layers.entries()) {
      layer.gain.gain.setTargetAtTime(mix.levels[k] ?? 0, at, glide);
      layer.source.playbackRate.setTargetAtTime(mix.pitches[k] ?? 1, at, glide);
    }
    this.out.gain.setTargetAtTime(mix.level, at, glide);
  }

  /** Faded out over `fade` s and taken down. */
  stop(at: number, fade = 0.3) {
    this.out.gain.setTargetAtTime(0, at, fade / 4);
    this.g.stop(at + fade);
  }
}

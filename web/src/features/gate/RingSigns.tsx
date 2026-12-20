// The old art's ring (art/Ring.tsx) with a gate's own symbols: the live app's drawings, each put where this gate has it (shared ring.ts), and the gate's own point of origin on top.
import { DEGREES_PER_SLOT, GLYPHS, ringOf, type GateSymbols } from '@stargate/shared';
import { Children, cloneElement, type ReactElement, type ReactNode } from 'react';
import { OwnOutline } from '../OwnSign.tsx';

/** `children`: the 39 drawings, by slot on Earth's ring, each turned there about the ring's centre. */
export function RingSigns({ symbols, children }: { symbols: GateSymbols | undefined; children: ReactNode }) {
  const drawn = Children.toArray(children) as ReactElement<{ transform?: string }>[];
  if (!symbols) return drawn;
  return ringOf(symbols).map((id, slot) => {
    const turn = `rotate(${(slot * DEGREES_PER_SLOT).toFixed(3)} 400 400)`;
    const art = id < GLYPHS[39]!.id ? drawn[id - 1] : undefined;
    if (art) return cloneElement(art, { key: id, transform: `${turn}${(art.props.transform ?? '').replace(/^rotate\([^)]*\)/, '')}` });
    return (
      <g key={id} transform={`${turn} translate(390.5 92) scale(0.19)`} color="#000">
        <OwnOutline address={symbols.address} line={3} />
      </g>
    );
  });
}

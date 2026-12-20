// The gate on the page: our own (GateModel.tsx, docs/GATE_PLAN.md) where the graphics card draws the scene, in the scene's canvas; else the live app's art (GateArt.tsx), loaded only then
// (the owner's choice, 2026-12-08: players without the graphics card keep the old gate for now).
import { Suspense, lazy, useContext, type ComponentProps, type ComponentType } from 'react';
import { CompositorContext } from '../useGlCanvas.ts';
import { GateModel } from './GateModel.tsx';

const GateArt = lazy(() => import('./GateArt.tsx').then((m) => ({ default: m.GateArt })));

type Props = ComponentProps<typeof GateModel> & {
  /** Ours; `model`: in its place (a tool's). */
  ours: boolean;
  model?: ComponentType<ComponentProps<typeof GateModel>> | undefined;
};

export function Gate({ ours, model: Model = GateModel, ...props }: Props) {
  const compositor = useContext(CompositorContext);
  if (ours) return compositor && <Model {...props} />;
  const { sky: _, footing: __, turned: ___, onLost: ____, ...art } = props;
  return (
    <Suspense fallback={null}>
      {/* (Another gate: its ring's pictures are its own.) */}
      <GateArt key={art.symbols?.address} {...art} />
    </Suspense>
  );
}

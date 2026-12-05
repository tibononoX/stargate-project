// A section of settings that opens and closes, left as it was the last time in this browser (lib/sections.ts): the
// planet editor's and the scene viewer's. Sections nest.
import type { ReactNode } from 'react';
import { useSectionOpen } from '../lib/sections.ts';

export function Section(props: { id: string; title: ReactNode; className: string; open?: boolean; children: ReactNode }) {
  const [open, setOpen] = useSectionOpen(props.id, props.open ?? true);
  return (
    <details
      className={props.className}
      open={open}
      onToggle={(e) => {
        const now = e.currentTarget.open;
        if (now !== open) setOpen(now);
      }}
    >
      <summary>{props.title}</summary>
      <div className="section-body">{props.children}</div>
    </details>
  );
}

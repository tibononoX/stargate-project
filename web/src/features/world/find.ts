// The search over the scene viewer's and the planet editor's panels: the controls whose name, section or choices have every word typed (lib/find.ts).
// The panel's own elements are marked (`data-hit`), and the styles show only those and the sections that hold them
// (world.css `.vw-finding`).
import { useEffect, useState, type RefObject } from 'react';
import { asked, finds } from '../../lib/find.ts';

/** A control's words: its name, its section's title, what it offers. */
function textOf(control: Element): string {
  const section = control.closest('.vw-group')?.querySelector(':scope > summary')?.firstChild?.textContent ?? '';
  const name = control.querySelector('.vw-slider-head > span, :scope > span')?.firstChild?.textContent ?? '';
  return [name, section, control.getAttribute('data-choices'), ...[...control.querySelectorAll('option')].map((o) => o.textContent)].join(' | ');
}

/** Marks what `query` finds in the panel, after each render (its controls come and go); returns how many, null when not searching. */
export function useFind(panel: RefObject<HTMLElement | null>, query: string): number | null {
  const [found, setFound] = useState<number | null>(null);
  useEffect(() => {
    if (!panel.current || !asked(query)) return setFound(null);
    let n = 0;
    for (const control of panel.current.querySelectorAll('.vw-group :is(.vw-row, .vw-slider)')) {
      const hit = finds(query, textOf(control));
      control.toggleAttribute('data-hit', hit);
      if (hit) n++;
    }
    setFound(n);
  });
  return found;
}

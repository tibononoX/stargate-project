// Which sections of the settings are open (the planet editor's, the scene viewer's): kept in this browser under one
// key (the owner's request, 2026-12-05), as section id -> open; said on /legal (privacy). Never sent anywhere.
import { useCallback, useState } from 'react';

export const SECTIONS_KEY = 'sectionsOpen';

/** The sections' states kept (a broken or foreign value: none). */
export function readSections(storage: Pick<Storage, 'getItem'>): Record<string, boolean> {
  try {
    const value: unknown = JSON.parse(storage.getItem(SECTIONS_KEY) ?? '{}');
    if (!value || typeof value !== 'object' || Array.isArray(value)) return {};
    return Object.fromEntries(Object.entries(value).filter((e): e is [string, boolean] => typeof e[1] === 'boolean'));
  } catch {
    return {};
  }
}

/** Keeps one section's state with the others'. */
export function writeSection(storage: Pick<Storage, 'getItem' | 'setItem'>, id: string, open: boolean): void {
  storage.setItem(SECTIONS_KEY, JSON.stringify({ ...readSections(storage), [id]: open }));
}

const storage = (): Storage | null => {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
};

/** A section's open state, as last left in this browser (`initial` the first time). */
export function useSectionOpen(id: string, initial: boolean): [boolean, (open: boolean) => void] {
  const [open, setOpen] = useState(() => {
    const kept = storage();
    return (kept && readSections(kept)[id]) ?? initial;
  });
  const change = useCallback(
    (next: boolean) => {
      setOpen(next);
      const kept = storage();
      if (kept) writeSection(kept, id, next);
    },
    [id],
  );
  return [open, change];
}

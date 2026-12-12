// What a key is called on this keyboard, where the browser says it (lib/character/useKey.ts): on an English one until it has.
import { useEffect, useReducer } from 'react';
import { keyName, readLayout } from '../lib/character/useKey.ts';

export function useKeyName(code: string): string {
  const [, named] = useReducer((n: number) => n + 1, 0);
  useEffect(() => readLayout(named), []);
  return keyName(code);
}

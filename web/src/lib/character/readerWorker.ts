// The worker that reads the characters' files (reader.ts).
import { readFile, type ReadJob } from './readFile.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ id: number; job: ReadJob }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { id, job } }) => {
  try {
    const { out, give } = readFile(job);
    scope.postMessage({ id, out }, give);
  } catch (e) {
    scope.postMessage({ id, error: String(e) }, []);
  }
};

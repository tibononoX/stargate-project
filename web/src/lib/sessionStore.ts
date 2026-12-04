// The session logs kept in the browser (lib/sessionLog.ts says what a log is): the last LOGS_KEPT sessions, each
// at most its last two hours, in IndexedDB (database `stargate-log`), so a slow evening can still be saved after its
// tab is closed. A session is written as it goes, a small piece (one CHUNK_SECONDS of it) at a time: no big write
// that would itself slow the game. A session is kept from its first piece: a page closed sooner takes no place. Never sent; /legal's privacy says what is kept. Any failure (no IndexedDB, a
// full disk) leaves the log in memory only.
import { LOGS_KEPT, sessionsToDrop, type Chunk, type Header } from './sessionLog.ts';

const DB = 'stargate-log';
const SESSIONS = 'sessions';
const CHUNKS = 'chunks';

/** A session as kept: when it started and was last written, its header, how many seconds of it there are. */
export type StoredSession = { id: number; started: number; updated: number; header: Header; seconds: number; marks: number };

const request = <T>(req: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
const finished = (tx: IDBTransaction) =>
  new Promise<void>((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error);
  });

let db: Promise<IDBDatabase | null> | null = null;
function open(): Promise<IDBDatabase | null> {
  db ??= new Promise((resolve) => {
    if (typeof indexedDB === 'undefined') return resolve(null);
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore(SESSIONS, { keyPath: 'id' });
      req.result.createObjectStore(CHUNKS, { keyPath: ['session', 'n'] });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => resolve(null);
    req.onblocked = () => resolve(null);
  });
  return db;
}

const chunksOf = (id: number, from = 0, to = Number.MAX_SAFE_INTEGER) => IDBKeyRange.bound([id, from], [id, to]);

/** Keeps a new session (at its first write), and lets go of the oldest beyond the last LOGS_KEPT. */
export async function beginStoredSession(session: StoredSession): Promise<void> {
  const d = await open();
  if (!d) return;
  const ids = (await request(d.transaction(SESSIONS).objectStore(SESSIONS).getAllKeys())) as number[];
  const tx = d.transaction([SESSIONS, CHUNKS], 'readwrite');
  for (const id of sessionsToDrop([...ids, session.id], LOGS_KEPT)) {
    tx.objectStore(SESSIONS).delete(id);
    tx.objectStore(CHUNKS).delete(chunksOf(id));
  }
  tx.objectStore(SESSIONS).put(session);
  await finished(tx);
}

/** Adds a piece of a session, updates its record, and lets go of its pieces up to `dropUpTo` (-1: none). */
export async function appendStoredChunk(session: StoredSession, chunk: Chunk, dropUpTo: number): Promise<void> {
  const d = await open();
  if (!d) return;
  const tx = d.transaction([SESSIONS, CHUNKS], 'readwrite');
  tx.objectStore(CHUNKS).put(chunk);
  if (dropUpTo >= 0) tx.objectStore(CHUNKS).delete(chunksOf(session.id, 0, dropUpTo));
  tx.objectStore(SESSIONS).put(session);
  await finished(tx);
}

/** The sessions kept, the newest first. */
export async function storedSessions(): Promise<StoredSession[]> {
  const d = await open();
  if (!d) return [];
  const all = (await request(d.transaction(SESSIONS).objectStore(SESSIONS).getAll())) as StoredSession[];
  return all.sort((a, b) => b.id - a.id);
}

/** A kept session with its pieces, in order (null: gone). */
export async function readStoredSession(id: number): Promise<{ session: StoredSession; chunks: Chunk[] } | null> {
  const d = await open();
  if (!d) return null;
  const tx = d.transaction([SESSIONS, CHUNKS]);
  const [session, chunks] = (await Promise.all([request(tx.objectStore(SESSIONS).get(id)), request(tx.objectStore(CHUNKS).getAll(chunksOf(id)))])) as [StoredSession | undefined, Chunk[]];
  if (!session) return null;
  return { session, chunks: chunks.sort((a, b) => a.n - b.n) };
}

/** Deletes a kept session. */
export async function deleteStoredSession(id: number): Promise<void> {
  const d = await open();
  if (!d) return;
  const tx = d.transaction([SESSIONS, CHUNKS], 'readwrite');
  tx.objectStore(SESSIONS).delete(id);
  tx.objectStore(CHUNKS).delete(chunksOf(id));
  await finished(tx);
}

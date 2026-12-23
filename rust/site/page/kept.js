// What the game made of its worlds, kept in this browser for the next visit (docs/systems/the-page.md): a file a world, in the browser's own files for this
// site. A Worker of its own: only there can a file be written at its end.
const MOST = 400e6;
const [ends, open] = [new Map(), new Map()];
let folder = null;
// (When it was up, and what it kept found and read: for who times a visit.)
const now = () => performance.timeOrigin + performance.now();
const when = [now()];

const does = {
  // The packs of `order`, the last played first, as many as `most` bytes hold, handed over; those past MOST let go.
  async read({ order, most }) {
    folder = await (await navigator.storage.getDirectory()).getDirectoryHandle('worlds', { create: true });
    const files = new Map();
    for await (const [name, handle] of folder.entries()) files.set(name, await handle.getFile());
    when.push(now());
    const names = [...order.filter((n) => files.has(n)), ...[...files.keys()].filter((n) => !order.includes(n))];
    let [all, room] = [0, most];
    const had = [];
    for (const name of names) {
      const { size } = files.get(name);
      all += size;
      if (all > MOST) {
        await folder.removeEntry(name);
      } else if (size <= room) {
        room -= size;
        had.push({ name, bytes: await files.get(name).arrayBuffer() });
      }
    }
    when.push(now());
    postMessage({ had, when }, had.map((h) => h.bytes));
  },
  // How much of a pack is whole: what comes next goes there. (One never told of was not read, and is begun again.)
  async whole({ name, at }) { ends.set(name, at); },
  async write({ name, bytes }) {
    if (!open.has(name)) {
      const file = await (await folder.getFileHandle(name, { create: true })).createSyncAccessHandle();
      file.truncate(ends.get(name) ?? 0);
      open.set(name, file);
    }
    const file = open.get(name);
    file.write(bytes, { at: ends.get(name) ?? 0 });
    file.flush();
    ends.set(name, (ends.get(name) ?? 0) + bytes.byteLength);
  },
};

// (One after the other. What cannot be kept, no room for it or the game open twice, is made again the next time.)
let last = Promise.resolve();
onmessage = ({ data }) => { last = last.then(() => does[data.does](data)).catch((e) => postMessage({ wrong: String(e) })); };

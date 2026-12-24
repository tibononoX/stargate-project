// The controllers of a page (paged.rs, docs/systems/the-page.md): as the browser's gamepads have them, 32 buttons each at most; and those the player picked
// once in the browser's own list, read whole, straight from what they send (WebHID, Chrome and Edge). The browser remembers what was picked for this site: it
// is there as the page opens, untouched, where a gamepad of the browser's is told of only once one of its buttons is pressed.
const whole = new Map();
let [begun, last, now] = [false, 0, []];

// A joystick, a gamepad, a multi-axis controller, of the generic desktop's kinds.
const KINDS = [4, 5, 8].map((usage) => ({ usagePage: 1, usage }));
const PAD = 5;
const numbers = (vendor, product) => [vendor, product].map((n) => n.toString(16).padStart(4, '0')).join(':');

// What it says of its reports, a part after the other: `Item::all` (whole.rs) reads it.
function told(collections, into = []) {
  for (const c of collections) {
    for (const { reportId, items } of c.inputReports ?? []) {
      for (const i of items ?? []) {
        const uses = i.isRange ? [i.usageMinimum ?? 0, i.usageMaximum ?? 0] : [...(i.usages ?? [])];
        into.push(reportId ?? 0, +!!i.isConstant, +!!i.isArray, +!!i.isRange, i.reportSize ?? 0, i.reportCount ?? 0, i.logicalMinimum ?? 0, i.logicalMaximum ?? 0, uses.length, ...uses);
      }
    }
    told(c.children ?? [], into);
  }
  return into;
}
async function take(d) {
  if (whole.has(d) || !d.collections.some((c) => KINDS.some((k) => k.usagePage === c.usagePage && k.usage === c.usage))) return;
  const it = { number: ++last, name: d.productName.trim(), numbers: numbers(d.vendorId, d.productId), kind: 2, told: told(d.collections), sent: new Map(), open: false, pad: d.collections.every((c) => c.usagePage !== 1 || c.usage === PAD) };
  whole.set(d, it);
  d.addEventListener('inputreport', (e) => { it.sent.set(e.reportId, new Uint8Array(e.data.buffer.slice(e.data.byteOffset, e.data.byteOffset + e.data.byteLength))); });
  try { if (!d.opened) await d.open(); it.open = true; } catch (e) { whole.delete(d); console.info(`${it.name} could not be read whole: ${e}`); }
}
function begin() {
  begun = true;
  const hid = navigator.hid;
  if (!hid) return;
  hid.getDevices().then((all) => all.forEach(take), () => {});
  hid.addEventListener('connect', (e) => take(e.device));
  hid.addEventListener('disconnect', (e) => whole.delete(e.device));
}

// Whether this browser lets a page read a device whole; the player asked which one (soon after a click: the browser shows its list).
export const can = () => !!navigator.hid;
export function ask() { navigator.hid?.requestDevice({ filters: KINDS }).then((all) => all.forEach(take), (e) => console.info(`no device picked: ${e}`)); }

const of = (g) => (/Vendor: ([0-9a-f]{4}) Product: ([0-9a-f]{4})/i.exec(g.id) ?? ['', '', '']).slice(1).join(':').toLowerCase();

// The devices as they are now: how many. The browser's own reading of one that is read whole is left out; but a pad it lays out as the standard one is left to
// it, and an Xbox one, which sends a page nothing, is no device of its own.
const pads = new Map();
export function look() {
  if (!begun) begin();
  const there = [...navigator.getGamepads()].filter(Boolean);
  const standard = there.filter((g) => g.mapping === 'standard').map(of);
  now = [...whole.values()].filter((it) => it.open && !standard.includes(it.numbers) && (!it.pad || it.sent.size));
  const apart = now.map((it) => it.numbers);
  for (const g of there) {
    const same = apart.indexOf(of(g));
    if (same >= 0) {
      apart.splice(same, 1);
      continue;
    }
    let it = pads.get(g.index);
    if (it?.id !== g.id) pads.set(g.index, it = { number: ++last, id: g.id, name: g.id.replace(/ *\([^()]*(STANDARD GAMEPAD|Vendor: )[^()]*\) *$/i, '').trim(), kind: +(g.mapping === 'standard') });
    it.gamepad = g;
    now.push(it);
  }
  return now.length;
}
// One of them: its number (its own while it is plugged in), its name; 0 a gamepad of the browser's, 1 a standard one, 2 read whole.
export const number = (i) => now[i].number;
export const name = (i) => now[i].name;
export const kind = (i) => now[i].kind;
export const layout = (i) => new Float64Array(now[i].told ?? []);
// Where it is. The browser's: how many axes, the axes, then each button, pressed and how far. Read whole: each report's number, its length, its bytes.
export function state(i) {
  const { gamepad, sent } = now[i];
  if (gamepad) return new Float64Array([gamepad.axes.length, ...gamepad.axes, ...gamepad.buttons.flatMap((b) => [+b.pressed, b.value])]);
  return new Float64Array([...sent].flatMap(([id, bytes]) => [id, bytes.length, ...bytes]));
}

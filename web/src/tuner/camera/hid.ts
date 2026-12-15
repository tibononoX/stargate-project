// Sticks, throttles and controllers read straight from what they send (WebHID, Chrome and Edge), not through the browser's gamepads (the owner, 2026-12-14:
// "Make sure the controllers can support more than the standard 32 buttons (some buttons on my virpil throttle don't work)"): each device's own layout read
// from what it says of itself (its report's items), all of its buttons by their own numbers, its axes in their order, each hat four buttons more after its
// buttons. Asked for once by a click (`connectHid`: the browser asks the player which device), then opened again as the page opens (`hidStart`). Read as
// binds.ts reads a gamepad (`hidPads`, binds.ts `padsNow`). The browser's own reading of the same device is set aside while this one has it.

/** What WebHID gives of a report's item (the parts read here). */
type Item = {
  isConstant?: boolean;
  isArray?: boolean;
  isRange?: boolean;
  usages?: number[];
  usageMinimum?: number;
  usageMaximum?: number;
  reportSize?: number;
  reportCount?: number;
  logicalMinimum?: number;
  logicalMaximum?: number;
};
type Collection = { inputReports?: { reportId?: number; items?: Item[] }[]; children?: Collection[] };
type HidDevice = {
  opened: boolean;
  vendorId: number;
  productId: number;
  productName: string;
  collections: Collection[];
  open(): Promise<void>;
  addEventListener(type: 'inputreport', f: (e: { reportId: number; data: DataView }) => void): void;
};
type Hid = {
  getDevices(): Promise<HidDevice[]>;
  requestDevice(o: { filters: { usagePage: number; usage: number }[] }): Promise<HidDevice[]>;
  addEventListener(type: 'connect' | 'disconnect', f: (e: { device: HidDevice }) => void): void;
};
const hid = (): Hid | null => (typeof navigator !== 'undefined' && (navigator as { hid?: Hid }).hid) || null;

/** A field of a report: where it is (bits), how it is read, what it is. */
export type Field = { at: number; size: number; signed: boolean; min: number; max: number } & ({ kind: 'button'; index: number } | { kind: 'axis'; index: number } | { kind: 'hat'; index: number } | { kind: 'array'; base: number; page: number });
/** A device's layout: each report's fields by its number; how many buttons (hats' four each after them), axes, hats. */
export type Layout = { reports: Map<number, Field[]>; buttons: number; axes: number; hats: number };

const BUTTONS = 0x09;
const DESKTOP = 0x01;
const SIMULATION = 0x02;
/** Generic desktop: X, Y, Z, Rx, Ry, Rz, a slider, a dial, a wheel; the hat. */
const isAxis = (page: number, id: number) => (page === DESKTOP && id >= 0x30 && id <= 0x38) || (page === SIMULATION && id >= 0xb0 && id <= 0xc8);
const HAT = 0x39;

/** A device's layout, from the items of its input reports (as WebHID gives them, in their order: each takes its bits after the last). */
export function layoutOf(collections: readonly Collection[]): Layout {
  const reports = new Map<number, Field[]>();
  const at = new Map<number, number>();
  let [buttons, axes, hats] = [0, 0, 0];
  const walk = (cs: readonly Collection[]) => {
    for (const c of cs) {
      for (const r of c.inputReports ?? []) {
        const id = r.reportId ?? 0;
        const fields = reports.get(id) ?? [];
        let bit = at.get(id) ?? 0;
        for (const item of r.items ?? []) {
          const size = item.reportSize ?? 0;
          const count = item.reportCount ?? 0;
          if (item.isConstant || !size || !count) {
            bit += size * count;
            continue;
          }
          const min = item.logicalMinimum ?? 0;
          const max = item.logicalMaximum ?? 1;
          const usage = (i: number) => (item.isRange ? (item.usageMinimum ?? 0) + i : (item.usages?.[Math.min(i, (item.usages?.length ?? 1) - 1)] ?? 0));
          for (let i = 0; i < count; i++) {
            const u = usage(i);
            const [page, n] = [u >>> 16, u & 0xffff];
            const base = { at: bit + i * size, size, signed: min < 0, min, max };
            if (item.isArray) fields.push({ ...base, kind: 'array', base: (item.usageMinimum ?? 0) & 0xffff, page: (item.usageMinimum ?? 0) >>> 16 || BUTTONS });
            else if (page === BUTTONS && n > 0) {
              fields.push({ ...base, kind: 'button', index: n - 1 });
              buttons = Math.max(buttons, n);
            } else if (page === DESKTOP && n === HAT) fields.push({ ...base, kind: 'hat', index: hats++ });
            else if (isAxis(page, n)) fields.push({ ...base, kind: 'axis', index: axes++ });
          }
          bit += size * count;
        }
        reports.set(id, fields);
        at.set(id, bit);
      }
      walk(c.children ?? []);
    }
  };
  walk(collections);
  // (Buttons given as an array of those pressed: as many as its usages can name.)
  for (const fields of reports.values()) for (const f of fields) if (f.kind === 'array' && f.page === BUTTONS) buttons = Math.max(buttons, f.base + f.max);
  return { reports, buttons, axes, hats };
}

/** So many bits from so far into a report, least significant first. */
export function bitsOf(data: DataView, at: number, size: number, signed: boolean): number {
  let v = 0;
  for (let i = 0; i < size; i++) {
    const bit = at + i;
    const byte = bit >> 3;
    if (byte >= data.byteLength) break;
    if ((data.getUint8(byte) >> (bit & 7)) & 1) v += 2 ** i;
  }
  return signed && size > 0 && v >= 2 ** (size - 1) ? v - 2 ** size : v;
}

/** Where a device is now, as binds.ts reads a gamepad. */
export type HidState = { axes: number[]; buttons: { pressed: boolean; value: number }[] };
/** A report read into a device's state: its buttons, its axes (-1 to 1 over its range), its hats as four buttons each (up, right, down, left). */
export function readReport(layout: Layout, state: HidState, reportId: number, data: DataView): void {
  const fields = layout.reports.get(reportId);
  if (!fields) return;
  const press = (i: number, on: boolean) => void (state.buttons[i] = { pressed: on, value: on ? 1 : 0 });
  const arrays = fields.filter((f) => f.kind === 'array');
  if (arrays.length) for (let i = 0; i < layout.buttons; i++) press(i, false);
  for (const f of fields) {
    const v = bitsOf(data, f.at, f.size, f.signed);
    if (f.kind === 'button') press(f.index, v !== 0);
    else if (f.kind === 'axis') state.axes[f.index] = f.max > f.min ? Math.max(-1, Math.min(1, ((v - f.min) / (f.max - f.min)) * 2 - 1)) : 0;
    else if (f.kind === 'array') {
      if (f.page === BUTTONS && v >= f.min && v <= f.max && v > 0) press(f.base + v - 1, true);
    } else {
      // (A hat: eight ways round from up, its range; outside it, at rest.)
      const steps = f.max - f.min + 1;
      const way = v - f.min;
      const on = way >= 0 && way < steps;
      const angle = on ? (way / steps) * 360 : -1;
      const first = layout.buttons + f.index * 4;
      const near = (to: number) => on && Math.abs(((angle - to + 540) % 360) - 180) < 67.5;
      [0, 90, 180, 270].forEach((to, k) => press(first + k, near(to)));
    }
  }
}

const hex = (n: number) => n.toString(16).padStart(4, '0');
/** A device as it is known when read so: its name, and its numbers (not the browser's gamepad's, which reads it otherwise). */
export const hidId = (d: Pick<HidDevice, 'productName' | 'vendorId' | 'productId'>) => `${d.productName || 'Device'} (HID ${hex(d.vendorId)}:${hex(d.productId)})`;

/** Whether a device's name (`hidId`) is of one read so. */
export const readDirectly = (id: string) => / \(HID [0-9a-f]{4}:[0-9a-f]{4}\)$/.test(id);

/** Those opened; `heard`: once one has told where it is (it does as it changes: till then its axes are not known, and a lever was taken as half way). */
const open = new Map<HidDevice, { id: string; vendor: string; product: string; layout: Layout; state: HidState; heard: boolean }>();
/** Its reports read from now on (it opened, if it was not). */
async function take(d: HidDevice): Promise<void> {
  if (open.has(d)) return;
  if (!d.opened) await d.open();
  const layout = layoutOf(d.collections);
  if (!layout.buttons && !layout.axes && !layout.hats) return;
  const state: HidState = { axes: Array.from({ length: layout.axes }, () => 0), buttons: Array.from({ length: layout.buttons + layout.hats * 4 }, () => ({ pressed: false, value: 0 })) };
  const it = { id: hidId(d), vendor: hex(d.vendorId), product: hex(d.productId), layout, state, heard: false };
  open.set(d, it);
  d.addEventListener('inputreport', (e) => {
    readReport(layout, state, e.reportId, e.data);
    it.heard = true;
  });
}
/** What it may be: a joystick, a gamepad, a multi-axis controller (generic desktop's). */
const KINDS = [0x04, 0x05, 0x08].map((usage) => ({ usagePage: DESKTOP, usage }));
let started = false;
/** The devices the player gave the page before, opened again; those plugged in later, as they come. */
export function hidStart(): void {
  const h = hid();
  if (!h || started) return;
  started = true;
  void h.getDevices().then((ds) => Promise.all(ds.map((d) => take(d).catch(() => undefined))));
  h.addEventListener('connect', (e) => void take(e.device).catch(() => undefined));
  h.addEventListener('disconnect', (e) => void open.delete(e.device));
}
/** Asks the player for a device (from a click: the browser shows its list), and reads it. Whether any was given. */
export async function connectHid(): Promise<boolean> {
  const h = hid();
  if (!h) return false;
  hidStart();
  const ds = await h.requestDevice({ filters: KINDS }).catch(() => [] as HidDevice[]);
  await Promise.all(ds.map((d) => take(d).catch(() => undefined)));
  return ds.length > 0;
}
/** Whether this browser reads devices so. */
export const hidHere = () => !!hid();
/** The devices read so and heard from, as binds.ts reads a gamepad; and the numbers of each, to set the browser's own reading of them aside. */
export function hidPads(): { pads: { id: string; standard: false; axes: number[]; buttons: { pressed: boolean; value: number }[] }[]; numbers: string[] } {
  const heard = [...open.values()].filter((o) => o.heard);
  const pads = heard.map((o) => ({ id: o.id, standard: false as const, axes: [...o.state.axes], buttons: o.state.buttons.map((b) => ({ ...b })) }));
  return { pads, numbers: heard.map((o) => `${o.vendor}:${o.product}`) };
}

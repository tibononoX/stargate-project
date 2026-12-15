// Sticks, throttles and controllers read straight from what they send (WebHID: web/src/tuner/camera/hid.ts, "Read a device directly" in Play in 3D's
// controls), all of their buttons where a browser's gamepad stops at 32. Chrome shows its own list of devices and keeps what was picked; Electron shows
// none: the page's asking came to nothing here, "Pick…" did nothing (the owner, 2026-12-15: "on the dev build .exe at least, the virpil's base buttons
// aren't recognized"). Here: that list, a menu under the mouse, and what was picked kept in the profile's devices.json, given to our pages alone.

import { Menu, app } from 'electron';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const FILE = () => path.join(app.getPath('userData'), 'devices.json');
/** A device by its maker's and its product's numbers: plugged elsewhere or again, still the same. */
const numbers = (d) => `${d.vendorId.toString(16).padStart(4, '0')}:${d.productId.toString(16).padStart(4, '0')}`;
let picked = null;
function kept() {
  if (picked) return picked;
  try {
    const list = JSON.parse(readFileSync(FILE(), 'utf8'));
    picked = new Set(Array.isArray(list) ? list.filter((x) => typeof x === 'string') : []);
  } catch {
    picked = new Set();
  }
  return picked;
}
function keep(d) {
  if (kept().has(numbers(d))) return;
  kept().add(numbers(d));
  try {
    writeFileSync(FILE(), JSON.stringify([...kept()], null, 2));
  } catch (error) {
    console.error('The device picked could not be kept:', error.message);
  }
}

const ready = new WeakSet();
/**
 * A session's pages given the devices picked (`ours`: whether an origin is one of our pages; `window`: where the list is shown). `auto`: no list, the
 * device of these numbers picked (a driven copy's --hid=3344:8196: a script can't click a menu).
 */
export function devicesFor(session, { ours, window, auto }) {
  if (ready.has(session)) return;
  ready.add(session);
  session.setDevicePermissionHandler(({ deviceType, origin, device }) => deviceType === 'hid' && ours(origin) && kept().has(numbers(device)));
  session.on('select-hid-device', (event, { deviceList, frame }, callback) => {
    event.preventDefault();
    let done = false;
    const answer = (d) => {
      if (done) return;
      done = true;
      if (d) keep(d);
      callback(d?.deviceId ?? null);
    };
    if (!frame || !ours(frame.origin)) return answer(null);
    // (One of each: a device may be there several times over, a part of it each.)
    const each = [...new Map(deviceList.map((d) => [`${numbers(d)} ${d.serialNumber ?? ''}`, d])).values()];
    if (auto) return answer(each.find((d) => numbers(d) === auto));
    const items = each.length ? each.map((d) => ({ label: d.name || numbers(d), click: () => answer(d) })) : [{ label: 'No stick, throttle or controller found', enabled: false }];
    // (Shut without a click: none. Its click comes after it shuts.)
    Menu.buildFromTemplate(items).popup({ window: window(), callback: () => setTimeout(() => answer(null), 200) });
  });
}

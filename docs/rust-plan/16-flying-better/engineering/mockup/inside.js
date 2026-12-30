// The inside of each ship, for the engineering screen's mockup (../mockup.html): its doors, its groups of lamps and where they are, in metres from its floor's middle line, x to port, y up,
// z to its nose. Its rooms themselves are the game's own model of them (rooms.bin, told by rooms.js, written out by the models of rust/forms); its lamps as its shaders have them
// (rust/draw/shaders/teltak_room.wgsl, rust/forms/src/jumper/cabin.rs).
(() => {
  'use strict';
  window.LAND ??= { clamp: (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix: (a, b, t) => a + (b - a) * t };
  const V = { add: (a, b) => a.map((v, i) => v + b[i]), sub: (a, b) => a.map((v, i) => v - b[i]), mul: (a, k) => a.map((v) => v * k), dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unit: (a) => V.mul(a, 1 / (Math.hypot(...a) || 1)) };
  window.SOLIDS ??= { V };
  // (The jumper's headlight is the strip in its nose's slot, `hull::measures::headlight`; the Tel'tak has none modelled yet: its light comes from the tip of its nose, `craft/teltak.rs`.)
  const both = (f) => [f(1), f(-1)];
  // (A lamp: where, how strong, how it falls off; its glow on the map, as wide (across, along) as it is.)
  const JUMPER = (() => {
    const hinge = -2.623, wall = -0.263, bays = [hinge + 0.24, hinge + 0.85, hinge + 1.56, wall + 0.9, wall + 1.6], over = (z, k = 1) => ({ at: [0, 1.9, z], k, soft: 0.7, fall: 0.6 }), spot = (x, z) => ({ at: [x, 1.9, z], k: 0.25, soft: 0.1, fall: 1 });
    return { key: 'jumper', name: 'THE JUMPER', floor: 0.169, cut: 1.32, wide: 1.2, wall: { z: -0.02, half: 0.37 }, order: ['cockpit', 'aft', 'sides', 'dash'],
      groups: {
        cockpit: { name: 'Cockpit', icon: 'overhead', says: 'Overhead, between the seats and the door.', out: 1, lamps: [over(0.694)], glows: [[0, 0.694, 0.4, 0.28], ...both((w) => [w * 0.318, 0.134, 0.05, 0.05])] },
        aft: { name: 'Aft cabin', icon: 'overhead', says: 'Overhead, over the benches and the ramp.', lamps: [over(-1.417), ...both((w) => spot(w * 0.36, -3.0))], glows: [[0, -1.417, 0.4, 0.3], ...both((w) => [w * 0.36, -3.0, 0.05, 0.05])] },
        sides: { name: 'Side lamps', icon: 'side', says: 'In the walls of both rooms.', out: 1, tint: 'warm', lamps: bays.flatMap((z) => both((w) => ({ at: [w * 0.85, 1.6, z], k: 0.10, soft: 0.10, fall: 1.2 }))), glows: bays.flatMap((z) => both((w) => [w * 1.0, z, 0.05, 0.16])) },
        dash: { name: 'Dashboard', icon: 'desk', says: 'The desks and the console before the seats.', out: 0.45, tint: 'cool', lamps: both((w) => ({ at: [w * 0.6, 1.1, 2.1], k: 0.26, soft: 0.12, fall: 1.2 })), glows: both((w) => [w * 0.62, 2.17, 0.34, 0.42]) },
      },
      doors: { door: { name: 'Cabin door', icon: 'door', says: 'Between the cockpit and the aft cabin.', open: 1, time: 1.1, at: [0, 1.0, 0.02], half: [0.46, 0.13] }, ramp: { name: 'Ramp', icon: 'ramp', says: 'Off the ground, asked for twice.', open: 0, time: 3, at: [0, 0.4, -3.35], half: [0.75, 0.45], openAt: [0, 0, -3.85], openHalf: [0.75, 1.2], ask: 1 } },
      head: { at: [0, 0.1, 3.84], half: 0.62 }, spans: [[-1.95, -5.15], [1.95, 6.1]], you: [-0.56, 1.44 + 0.1] };
  })();
  const TELTAK = (() => {
    const S = 1.296, FL = 1.944, Z = (z) => (z + 1.15) * S, lamp = (x, y, z, k, soft = 0.5) => ({ at: [x, y - FL, z], k: k * 0.42, soft, fall: 1 });
    return { key: 'teltak', name: 'THE TEL\u2019TAK', floor: FL, cut: 1.72, wide: 9, wall: { z: Z(-1), half: 0.46 }, order: ['cockpit', 'console', 'pods', 'pod', 'way', 'hold'],
      groups: {
        cockpit: { name: 'Cockpit', icon: 'overhead', says: 'Overhead, behind the seats.', out: 1, lamps: [lamp(0, 4.39, 7.13, 8.7)], glows: [[0, 7.13, 0.42, 0.22]] },
        console: { name: 'Console', icon: 'desk', says: 'The red balls and the strip under the glass.', out: 0.45, tint: 'red', lamps: [lamp(0, 2.63, 8.9, 1.6), lamp(0.4, 3.149, 9.5, 0.6, 0.2), lamp(-0.4, 3.149, 9.5, 0.6, 0.2)], glows: [[0, 9.72, 0.85, 0.05], ...both((w) => [w * 0.61, Z(6.32), 0.1, 0.1])] },
        pods: { name: 'Pod room', icon: 'overhead', says: 'Overhead, from the pods to the hatch.', lamps: [lamp(0, 4.2, 1.207, 3.44), lamp(0, 4.95, 3.236, 5.67)], glows: [...both((w) => [w * 0.55, 1.207, 0.25, 0.1]), ...both((w) => [w * 0.55, 3.24, 0.2, 0.2])] },
        pod: { name: 'Pods', icon: 'pod', says: 'The blue light on the four pods.', tint: 'blue', lamps: [-2.217, -1.1, 1.1, 2.217].map((x) => lamp(x, 3.9, 0.95, 0.9, 0.3)), glows: [-2.217, -1.1, 1.1, 2.217].map((x) => [x, 0.75, 0.16, 0.16]) },
        way: { name: 'Hatchway', icon: 'overhead', says: 'In the passage to the hatch.', lamps: [lamp(-2.566, 3.836, 2.89, 0.96, 0.3)], glows: [[-2.7, 2.89, 0.12, 0.26]] },
        hold: { name: 'Hold', icon: 'side', says: 'The barrels on its walls, the lamps at its ends.', lamps: [lamp(1.475, 4.424, -2.261, 6.95), lamp(-1.475, 4.424, -2.261, 6.95)], glows: [...both((w) => [w * 2.3, -2.3, 0.14, 1.2]), ...both((w) => [w * 0.912, -0.05, 0.07, 0.07]), ...both((w) => [w * 1.359, -4.2, 0.07, 0.07])] },
      },
      doors: { door: { name: 'Hold door', icon: 'door', says: 'Between the pod room and the hold.', open: 1, time: 1.2, at: [0, 1.0, Z(-1)], half: [0.6, 0.18] }, ramp: { name: 'Hatch', icon: 'hatch', says: 'To starboard. In flight its wings keep it shut.', open: 0, time: 3, at: [-3.0, 1.0, Z(1.08)], half: [0.4, 1.05], ask: 1 } },
      head: { at: [0, 0.06, 11.72], half: 0.22 }, spans: [[-3.7, -5.6], [2.9, 13.2]], you: [-0.61, Z(5.6)] };
  })();
  window.INSIDE = { jumper: JUMPER, teltak: TELTAK, V };
})();

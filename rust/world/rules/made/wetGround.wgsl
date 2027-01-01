// Made from the game's shaders by tools/today/modules.mjs.

// What a place's wet ground goes by, set before its covers are chosen (wetGround.ts WetHere; dry as it is here).
var<private> wetLow_: f32 = 1000.0;

var<private> wetSoft_: f32 = 0.0;

var<private> wetTan_: f32 = 10.0;

// How steep its ground goes on under its water, where that is told (a pixel's big slope is its bed's already, pass_pack.wgsl): by its water's top, always level, every warm coast was a mangrove's at its very edge however steep, its black mud in a flat
// band with a hard rim, and in teeth up a side of 40 degrees (tickets 307, 308).
var<private> wetBed_: f32 = 0.0;

var<private> wetFloor_: f32 = 0.0;

var<private> wetTide_: f32 = 0.0;

var<private> wetRun_: f32 = 0.0;

fn tideOf(country: f32, low: f32) -> f32 {
  return max(smoothstep(0.5, 0.56, country), 1.0 - smoothstep(2.0, 5.0, low));
}

fn seasOwn(low: f32, above: f32) -> bool {
  return abs(low - above) < 0.15;
}

fn wateredBy(wets: f32, share: f32) -> f32 {
  return wets + share * max(0.0, 3.0 - wets);
}

fn poolOf(groves: f32, tops: f32, tan_: f32) -> f32 {
  return smoothstep(0.658, 0.678, mix(tops, groves, 0.6)) * (1.0 - smoothstep(0.05, 0.08, tan_));
}

fn wetTrees(cover: i32, low: f32) -> f32 {
  return select(select(1.0, 1.0 - 0.7 * smoothstep(0.4, 1.5, -low), cover == 25), smoothstep(0.75, 0.95, low), cover == 24);
}

fn treeStands(cover: i32, deep: f32, over: f32, shore: f32, bar: f32) -> bool {
  return select(over >= shore && deep <= select(bar, 1.5, cover == 25), over > -0.6, cover == 27);
}

fn wetKind(cover: i32, low: f32, k: f32, still: bool, hot: bool, pool: f32) -> i32 {
  if (low < -2.0 || (cover == 26 && pool > 0.5)) {
    return -1;
  }
  if (cover == 24) {
    if (low < -1.0) {
      return select(select(-1, 37, k < 0.45), -1, !still);
    }
    if (low < 0.05) {
      return select(select(select(-1, 39, k < 0.92), 38, k < 0.6), select(select(-1, 38, k < 0.9), 40, k < 0.4), hot);
    }
    if (low < 0.3) {
      return select(select(select(-1, 41, k < 0.78), 39, k < 0.68), 25, k < 0.6);
    }
    if (low < 99.0) {
      return select(select(select(select(-1, 13, k < 0.7), 16, k < 0.34), 14, k < 0.26), 41, k < 0.12);
    }
  }
  if (cover == 25) {
    if (low < -0.35) {
      return select(select(-1, 37, k < 0.3), -1, !still);
    }
    if (low < 0.1) {
      return select(select(-1, 41, k < 0.18), 38, k < 0.12);
    }
    if (low < 99.0) {
      return select(select(-1, 41, k < 0.46), 10, k < 0.4);
    }
  }
  if (cover == 26) {
    if (low < 0.0) {
      return select(-1, 38, k < 0.2);
    }
    if (low < 99.0) {
      return select(select(select(select(-1, 20, k < 0.78), 31, k < 0.68), 34, k < 0.56), 29, k < 0.32);
    }
  }
  if (cover == 27) {
    // (Its breathing roots, a hand or two high: none where they would not reach the air, nor on a shore that slopes: seen through the water as they fade, they were dots in rows, ticket 307.)
    if (low > -0.3 && low < 99.0 && wetBed_ < 0.03) {
      return select(-1, 42, k < 0.25);
    }
  }
  if (cover == 28) {
    if (low < 0.35) {
      return select(-1, 36, k < 0.45);
    }
    if (low < 99.0) {
      return select(select(select(-1, 36, k < 0.5), 21, k < 0.43), 13, k < 0.35);
    }
  }
  if (cover == 29) {
    if (low < 0.0) {
      return select(-1, 38, k < 0.6);
    }
    if (low < 0.6) {
      return select(select(-1, 13, k < 0.6), 38, k < 0.3);
    }
    if (low < 99.0) {
      return select(select(-1, 14, k < 0.44), 13, k < 0.4);
    }
  }
  return -1;
}

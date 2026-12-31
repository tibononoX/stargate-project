// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, suns, northern, swift, made/air, made/blocks, made/globe, made/inputs, made/sky, relief, rim

var<private> v_at: vec2f;

// What the air before the eye leaves of what is beyond, that high a way. (Far out, where the planet is a disc among the others, all of it: its own air is
// on its disc, space.ts HOME_DISC.)
fn airBefore_(rises: f32) -> vec3f {
  if (fr.u_globe.y < 199.0) { return sunThrough(max(0.0, fr.u_globe.y), rises); }
  return vec3f(1.0);
}

// A way of the window's as the stars have it.
fn amongStars_(v: vec3f) -> vec3f { return fr.u_starTurn * (fr.u_frame * vec3f(v.x, v.y, -v.z)); }

fn main_() {
  let d: vec3f = normalize(fr.u_way * vec3f(v_at, 1.0));
  let up: vec3f = vec3f(d.x, max(d.y, 0.0), d.z);
  // (As the planet has it: the stars and the moons stay where they are as the eye goes round it.)
  let way: vec3f = fr.u_frame * vec3f(d.x, d.y, -d.z);
  let px: f32 = max(length(fwidth(d)), 1e-5);
  // (The stars stay where they are in the window while the rest is moved a hair each frame to be smoothed: `u_light` here is that hair, draw/src/frame.rs
  // `aside`. What a pixel aside and one down add to a way, too.)
  let still_: vec3f = normalize(fr.u_way * vec3f(v_at + fr.u_light, 1.0));
  let across_: vec3f = dpdx(still_);
  let down_: vec3f = dpdy(still_);
  let through: vec3f = airBefore_(d.y);
  var star_: vec4f = vec4f(0.0);
  // What shines beyond the air (docs/REAL_SKY_PLAN.md phase 4), its light per steradian as a share of the star's own at the planet: the stars and the Milky Way,
  // still among the bodies (the planet turns under them), behind the sun and the moons; the sun; the moons in front.
  var beyond: vec3f = vec3f(0.0);
  // (Past a black hole near the eye, or the one that stands in a sky beside its sun, where the look ends: close.wgsl.)
  var hole_: Bent_ = Bent_(d, vec3f(0.0), 0.0, false);
  var holeIs: i32 = -1;
  var holeWay: vec3f = fr.u_sunway;
  // (Turned by the air as the suns are, or its disc and its glare came up apart from orbit.)
  var truly_: vec3f = d;
  if (suns_.sun[0].close.w > 0.0) {
    holeIs = 0;
  }
  for (var i: i32 = 0; i < min(2, fr.u_sunCount); i++) {
    if (suns_.sun[i + 1].close.w > 0.0) {
      holeIs = i + 1;
      holeWay = fr.u_suns[i].xyz;
    }
  }
  if (holeIs >= 0) {
    truly_ = rimTruly_(d);
    hole_ = holeNear_(holeIs, truly_, holeWay, px);
  }
  if (fr.u_stars > 0.0 && hole_.hides < 1.0) {
    let s: vec3f = normalize(amongStars_(hole_.way - truly_ + still_));
    // (The depth of the air before it, by its blue, which its gas takes first.)
    star_ = starsAt(s, amongStars_(across_), amongStars_(down_), -log(clamp(through.z, 1e-4, 1.0)));
    beyond = fr.u_stars * (star_.xyz + milkyAt(s) + galaxiesAt(s));
  }
  // Its system's other planets (docs/real-sky-plan/08 phases 1 to 3), each where it is, as bright as its own world and its phase make it: a point as a star is
  // while its disc is under a pixel or two, a ball lit by its sun from where it is once bigger, its light laid over the face it shows and round its limb by
  // its air (planetAir.ts), its ground on it; hiding the stars behind it; one before its sun hiding it where they meet (planetOver). A way far from every
  // planet and its air costs a test each.
  var planetOver: f32 = 0.0;
  for (var i: i32 = 0; i < 17; i++) {
    if (i >= fr.u_planetCount) {
      break;
    }
    let p_: vec4f = fr.u_planets[i];
    // (One whose land is drawn beside, its radius told below nought: drawn there, its air round it, by `pass/others.wgsl`.)
    if (p_.w < 0.0) {
      continue;
    }
    let along_: f32 = dot(way, p_.xyz);
    let t_: vec3f = way - p_.xyz * along_;
    let off_: f32 = length(t_);
    let r_: f32 = p_.w;
    if (along_ <= 0.0 || off_ > r_ * fr.u_planetLight[i].w + 4.0 * px) {
      continue;
    }
    let light_: vec3f = fr.u_sun.xyz * fr.u_planetLight[i].xyz;
    // (Smaller than a pixel or two: as a star's point, all its light over the eye's spread; bigger, its disc, the same light on the whole.)
    let sigma_: f32 = 0.4 * px;
    let point_: vec3f = light_ * exp(-off_ * off_ / (2.0 * sigma_ * sigma_)) / (6.2831853 * sigma_ * sigma_);
    let shown_: f32 = smoothstep(0.75 * px, 2.0 * px, r_);
    // (A ball as wide as it looks, its sum exact however near: a moon filling the view as round as it is, docs/real-sky-plan/11 phase 1. Its radius's
    // sine over its middle's distance, its way's off the middle's sine against it.)
    let sr_: f32 = sin(r_);
    let q_: f32 = off_ / max(sr_, 1e-9);
    let disc_: f32 = (1.0 - smoothstep(1.0 - 1.5 * px / max(r_, 1e-9), 1.0, q_)) * shown_;
    let n_: vec3f = normalize(way * (along_ - sr_ * sqrt(max(0.0, 1.0 - q_ * q_))) - p_.xyz);
    var face_: vec3f = vec3f(0.0);
    var limb_: vec3f = vec3f(0.0);
    if (shown_ > 0.0) {
      let a0_: vec4f = fetch_u_planetAirs(vec2i(0, i), 0);
      let a1_: vec4f = fetch_u_planetAirs(vec2i(1, i), 0);
      let a2_: vec4f = fetch_u_planetAirs(vec2i(2, i), 0);
      let a3_: vec4f = fetch_u_planetAirs(vec2i(3, i), 0);
      let a4_: vec4f = fetch_u_planetAirs(vec2i(4, i), 0);
      let a5_: vec4f = fetch_u_planetAirs(vec2i(5, i), 0);
      let a6_: vec4f = fetch_u_planetAirs(vec2i(6, i), 0);
      // (All its light over its disc and round it as its air lays it, by its phase: its whole, a share of each place's.)
      let whole_: vec3f = light_ / (3.1415927 * r_ * r_ * max(a4_.xyz, vec3f(1e-12)));
      let s_: vec3f = fr.u_planetSun[i].xyz;
      let c_: f32 = dot(s_, way);
      if (disc_ > 0.0) {
        // (Its ground there once baked, else its mean: read as fine as a pixel covers of it.)
        var g_: vec3f = a3_.xyz;
        // (In the sun as much as its ground there is turned to it: its relief, close.)
        var lit_: f32 = 1.0;
        if (a4_.w >= 0.0 || a5_.w > 0.5) {
          let at_: vec3f = cubeAt(planetTurned(fr.u_planetTurn[i], n_));
          let lod_: f32 = log2(max(1.0, px * 128.0 / (2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01)))));
          if (a5_.w > 0.5) {
            let fine_: f32 = log2(max(1.0, px * 512.0 / (2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01)))));
            let f_: vec4f = look_u_planetNear(at_, fine_);
            g_ = f_.xyz;
            // (Its slopes as steep as they are (never steeper from space: TERRAIN_RULES section 9), from its heights a texel apart at the pixel's own
            // scale, as the sun lights them: Lambert's, over what level ground there would have.)
            if (i == fr.u_near && fr.u_nearClose.x > 0.0) {
              let m_: vec3f = normalize(planetTurned(fr.u_planetTurn[i], n_));
              let sm_: vec3f = planetTurned(fr.u_planetTurn[i], s_);
              let e1_: vec3f = normalize(cross(m_, select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), abs(m_.y) < 0.9)));
              let e2_: vec3f = cross(m_, e1_);
              let step_: f32 = 1.5707963 / 512.0 * exp2(max(fine_, 0.0));
              let h1_: f32 = look_u_planetNear(cubeAt(normalize(m_ + step_ * e1_)), fine_).w;
              let h2_: f32 = look_u_planetNear(cubeAt(normalize(m_ + step_ * e2_)), fine_).w;
              let nr_: vec3f = normalize(m_ - fr.u_nearClose.x * ((h1_ - f_.w) * e1_ + (h2_ - f_.w) * e2_) / step_);
              let level_: f32 = dot(m_, sm_);
              if (level_ > 0.0) {
                lit_ = clamp(max(0.0, dot(nr_, sm_)) / max(level_, 0.02), 0.0, 3.0);
              }
            }
          } else {
            g_ = look_u_planetGrounds(vec3f(at_.xy, a4_.w * 6.0 + at_.z), lod_).xyz;
          }
        }
        let mu_: f32 = clamp(-dot(n_, way), 0.0, 1.0);
        // (Its moons' shadows on it, close: how much of the sun each hides from there.)
        var shade_: f32 = 0.0;
        if (i == fr.u_near) {
          for (var k: i32 = 0; k < 6; k++) {
            if (f32(k) >= fr.u_nearClose.z) {
              break;
            }
            let v_: vec3f = fr.u_nearMoons[k].xyz - n_;
            let t: f32 = dot(v_, s_);
            if (t <= 0.0) {
              continue;
            }
            let far_: f32 = length(v_);
            shade_ = max(shade_, discCover(fr.u_nearClose.y, asin(min(0.9999, fr.u_nearMoons[k].w / far_)), atan2(length(v_ - s_ * t), t)));
          }
        }
        face_ = whole_ * planetFace(a0_, a1_, a2_, a3_.w, g_ * lit_, mu_, dot(n_, s_), c_) * (1.0 - shade_);
        // (And the light of the planet it goes by on it (planetshine), from where that one is: its dark side's glow, on the half turned there; its light per light on it.)
        face_ += fr.u_sun.xyz * a5_.xyz * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, dot(n_, a6_.xyz), dot(a6_.xyz, way));
        // (Close: its moons' light on it, each from where it is (its night side lit as the Moon lights the Earth's); its air's own glow, through its layer.)
        if (i == fr.u_near) {
          for (var k: i32 = 0; k < 6; k++) {
            if (f32(k) >= fr.u_nearClose.z) {
              break;
            }
            let w_: vec3f = normalize(fr.u_nearMoons[k].xyz);
            face_ += fr.u_sun.xyz * fr.u_nearMoonLight[k] * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, dot(n_, w_), dot(w_, way));
          }
          face_ += fr.u_nearGlow * fr.u_nearGlowAt.y * 1.7724539 / max(mu_, 0.05);
        }
      }
      // (Its air round its limb: what a way grazing it meets, lit as it is there: where that way touches it, on this side of its middle by as much as it is near. Told square to
      // the way of its middle, as from without end, its rim was lit far round into its night.)
      if (a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) {
        let edge_: vec3f = t_ / max(off_, 1e-12) * cos(r_) - p_.xyz * sr_;
        limb_ = whole_ * planetLimb(a0_, a1_, a2_, max(q_, 1.0), dot(edge_, s_), c_);
      }
      // (Close, its air's glow along its limb: the band seen edge on from space.)
      if (i == fr.u_near && a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) {
        limb_ += nearGlowPast(max(1.0, off_ / sin(r_)));
      }
    }
    beyond = beyond * (1.0 - disc_) + point_ * (1.0 - shown_) + face_ * disc_ + limb_ * (1.0 - disc_) * shown_;
    if (fr.u_planetSun[i].w > 0.5) {
      planetOver = max(planetOver, disc_);
    }
  }
  // How much a moon's disc covers there: what is behind it (the stars, the sun) hidden; the moons' own light.
  var cover: f32 = 0.0;
  var moons: vec3f = vec3f(0.0);
  var moonsOld: vec4f = vec4f(0.0);
  // (What its air lets through of a sun setting behind it.)
  var limb_: vec3f = vec3f(1.0);
  var ringed_: f32 = 0.0;
  // The giant it goes round: its clouds lit by the sun as a Lambert ball's, its bands by latitude, its storm, its rings' shadow and the planet's on it; its
  // rings round it in its equator's plane, lit or seen from their dark side, its shadow on them, hidden behind it; hiding what is beyond, the moons before it.
  if (fr.u_giant.w > 0.0) {
    let m: vec3f = fr.u_giant.xyz;
    let r: f32 = fr.u_giant.w;
    let along: f32 = dot(d, m);
    let q: f32 = length((d - m * along) / r);
    var hit: f32 = 1e9;
    let airy: bool = fr.u_giantAir.y > 0.0;
    let chap: f32 = sqrt(1.5707963 / max(fr.u_giantAir.x, 1e-6));
    var disc: f32 = 0.0;
    if (q < 1.05 && along > 0.0) {
      hit = along - r * sqrt(max(0.0, 1.0 - q * q));
      let n: vec3f = normalize(d * hit - m);
      let north: vec3f = fr.u_giantAxis;
      let lat: f32 = dot(n, north);
      let prime: vec3f = normalize(fr.u_giantMeridian - north * dot(fr.u_giantMeridian, north));
      let lon: f32 = atan2(dot(n, cross(north, prime)), dot(n, prime));
      var albedo: vec3f = fr.u_bands[0].yzw;
      for (var i: i32 = 1; i < 12; i++) {
        if (i >= fr.u_bandCount) {
          break;
        }
        albedo = mix(albedo, fr.u_bands[i].yzw, smoothstep(fr.u_bands[i].x + 0.01, fr.u_bands[i].x - 0.01, lat));
      }
      if (fr.u_spot.z > 0.0) {
        let t1_: f32 = lon - fr.u_spot.y + 3.1415927;
        let dl: f32 = (t1_ - 6.2831853 * floor(t1_ / 6.2831853)) - 3.1415927;
        let e: f32 = length(vec2f(dl / fr.u_spot.z, (lat - fr.u_spot.x) / fr.u_spot.w));
        albedo = mix(albedo, fr.u_spotAlbedo, 0.85 * (1.0 - smoothstep(0.75, 1.0, e)));
      }
      let facing: f32 = dot(n, fr.u_sunway);
      var lit: f32 = max(0.0, facing);
      // (Its rings' shadow on it: the way to the sun through their plane.)
      let s: f32 = dot(fr.u_sunway, north);
      if (fr.u_rings.y > 0.0 && lit > 0.0 && abs(s) > 1e-4) {
        let t: f32 = -lat / s;
        if (t > 0.0) {
          lit *= 1.0 - ringsAt(length(n + fr.u_sunway * t)).x;
        }
      }
      // (The planet's shadow on it where the planet is before the sun from there: a dark spot crossing it, soft as the sun is wide.)
      let p: vec3f = m + n * r;
      let tp: f32 = dot(fr.u_giantHome.xyz - p, fr.u_sunway);
      if (tp > 0.0) {
        lit *= smoothstep(fr.u_giantHome.w - fr.u_seen.x * tp, fr.u_giantHome.w + fr.u_seen.x * tp, length(p + fr.u_sunway * tp - fr.u_giantHome.xyz));
      }
      disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
      // (Its clouds seen through its air, the sunlight down to them through it too; its air's own light over them: thicker towards its limb, its bands veiled
      // in its haze there; past its terminator its high haze still lit a while.)
      var through_: vec3f = vec3f(1.0);
      var air: vec3f = vec3f(0.0);
      var down: vec3f = vec3f(1.0);
      if (airy) {
        var lit_: f32;
        air = giantAirAt(n, 0.0, min(chap, 1.0 / max(dot(n, -d), 1e-3)), d, &through_);
        down = giantSunAt(n, 0.0, &lit_);
        if (tp > 0.0) {
          air *= smoothstep(fr.u_giantHome.w - fr.u_seen.x * tp, fr.u_giantHome.w + fr.u_seen.x * tp, length(p + fr.u_sunway * tp - fr.u_giantHome.xyz));
        }
      }
      moons = (fr.u_sun.xyz * albedo / 3.1415927 * lit * down * through_ + air) * disc;
      cover = disc;
      let old: f32 = smoothstep(-0.03, 0.06, facing);
      moonsOld = vec4f(albedo * mix(1.0, old, fr.u_globe.x), disc * mix(old * fr.u_moonShows, 1.0, fr.u_globe.x));
    }
    // (Its air round its limb, a scale height and more over its clouds: what a way grazing it meets, lit as it is there (lib/limbAir.ts's rim in three
    // dimensions): lit from behind, an arc bright on the sun's side; from the front, a faint blue edge; none where its air is in its shadow.)
    if (airy && along > 0.0 && q > 1.0 - 2.0 * px / r && q < 1.0 + 9.0 * fr.u_giantAir.x) {
      let qq: f32 = max(q, 1.0);
      let p: vec3f = normalize(d * along - m) * qq;
      let z: f32 = (qq - 1.0) / fr.u_giantAir.x;
      var th: vec3f;
      moons += giantAirAt(p, z, 2.0 * chap * exp(-z), d, &th) * (1.0 - smoothstep(7.0, 9.0, z)) * (1.0 - disc);
      limb_ = mix(th, vec3f(1.0), smoothstep(7.0, 9.0, z));
    }
    // (Its rings: where the way meets its equator's plane, before it or beside it, not behind it; never near the eye: seen edge on from its equator, a line.)
    let dn: f32 = dot(d, fr.u_giantAxis);
    if (fr.u_rings.y > 0.0 && abs(dn) > 1e-5) {
      let t: f32 = dot(m, fr.u_giantAxis) / dn;
      var t2_: vec2f;
      if (t > 0.2 && t < hit) {
        t2_ = ringsAt(length(d * t - m) / r);
      } else {
        t2_ = vec2f(0.0);
      }
      let ring: vec2f = t2_;
      if (ring.x > 0.0) {
        let mu0: f32 = abs(dot(fr.u_sunway, fr.u_giantAxis));
        // (Lit from the side one sees, as dust is (Lommel and Seeliger's); from the other, a little of the light through them; the giant's shadow on them.)
        let side: f32 = select(0.15, 1.0, sign(dot(fr.u_sunway, fr.u_giantAxis)) == sign(-dn));
        let h: vec3f = d * t;
        let tg: f32 = dot(m - h, fr.u_sunway);
        let shade: f32 = select(1.0, smoothstep(r * 0.98, r * 1.02, length(h + fr.u_sunway * tg - m)), tg > 0.0);
        let own: vec3f = fr.u_sun.xyz * fr.u_ringAlbedo * ring.y / 3.1415927 * 2.0 * mu0 / max(mu0 + abs(dn), 1e-4) * side * shade;
        moons = mix(moons, own, ring.x);
        ringed_ = ring.x;
        cover = 1.0 - (1.0 - cover) * (1.0 - ring.x);
        moonsOld = vec4f(mix(moonsOld.xyz, fr.u_ringAlbedo * ring.y, ring.x), 1.0 - (1.0 - moonsOld.w) * (1.0 - ring.x * mix(fr.u_moonShows, 1.0, fr.u_globe.x)));
      }
    }
  }
  // The moons, each lit by the sun from where it is.
  for (var i: i32 = 0; i < 4; i++) {
    if (i >= fr.u_moonCount) {
      break;
    }
    let m: vec3f = fr.u_moons[i].xyz;
    let r: f32 = fr.u_moons[i].w;
    let along: f32 = dot(d, m);
    let off: vec3f = (d - m * along) / r;
    let q: f32 = length(off);
    if (q > 1.05 || along < 0.0) {
      continue;
    }
    // (A ball, seen from as near as one likes.)
    let n: vec3f = normalize((d * (along - r * sqrt(max(0.0, 1.0 - q * q))) - m) / r);
    let facing: f32 = dot(n, fr.u_sunway);
    var disc: f32 = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
    var ground: vec3f = fr.u_tints[i].xyz;
    if (fr.u_globe.x > 0.0) {
      // Its plains and its craters, the same side of it always to the planet.
      let face: vec3f = carried(fr.u_frame * vec3f(n.x, n.y, -n.z), normalize(fr.u_frame * vec3f(m.x, m.y, -m.z)), vec3f(0.0, 1.0, 0.0)) + f32(i) * 9.0;
      let fine: f32 = px / r;
      let plains: f32 = smoothstep(0.42, 0.6, 0.65 * same3(face * 2.3, 61) + 0.35 * same3(face * 5.7, 62));
      var bumps: f32 = 0.0;
      var k: f32 = 6.0;
      for (var j: i32 = 0; j < 5; j++) {
        bumps += (abs(2.0 * same3(face * k, 63 + j) - 1.0) - 0.5) * (1.0 - smoothstep(0.2, 0.7, fine * k));
        k *= 2.4;
      }
      ground *= mix(1.0, mix(0.72, 1.0, plains) * (1.0 + 0.16 * bumps), fr.u_globe.x);
    }
    // Its light: the sun's on its dust (Lommel and Seeliger's: a moon's face as bright to its rim as it is full), as much of the sun as reaches it; in its world's
    // shadow, the red of all its sunsets at once, dim (none without air).
    var lit: f32 = max(0.0, facing) * 2.0 / (max(0.0, facing) + max(0.05, -dot(n, d)));
    // (Its light on the whole as the Moon's is by its phase (heavens.ts moonPhase over dustPhase): its rough dust's shadows darken it away from full, a
    // quarter to 0.09 of its full where Lommel and Seeliger's alone had 0.38. Its phase angle: between the sun from it and the eye from it.)
    let phase_: f32 = clamp(acos(clamp(-dot(fr.u_sunway, m), -1.0, 1.0)), 1e-3, 3.1405927);
    let deg_: f32 = phase_ * 57.29578;
    let dust_: f32 = 1.0 - sin(0.5 * phase_) * tan(0.5 * phase_) * log(1.0 / tan(0.25 * phase_));
    lit *= pow(10.0, -0.4 * (fr.u_laws[i].xy.x * deg_ + fr.u_laws[i].xy.y * deg_ * deg_ * deg_ * deg_)) / max(dust_, 1e-4);
    // (And the planet's light on all the face the eye sees (planetshine: earthshine on our Moon), its dark side's glow: lit from where the eye nearly is,
    // its face as bright to its rim, at its brightest by its phase law.)
    let own: vec3f = ground * fr.u_tints[i].w / 3.1415927 * (fr.u_sun.xyz * (lit * fr.u_moonLit[i] + fr.u_umbra * (1.0 - fr.u_moonLit[i]) * smoothstep(-0.2, 0.3, facing + 0.3) * 1e-3) + fr.u_shine[i] * shineSeen_(m, r));
    moons = mix(moons, own, disc);
    cover = 1.0 - (1.0 - cover) * (1.0 - disc);
    // (Without the sky's light as it is (an old card): as it was drawn, its dark side the sky's by day.)
    let old: f32 = smoothstep(-0.03, 0.06, facing) * fr.u_moonLit[i];
    let there: f32 = disc * mix(old * fr.u_moonShows, 1.0, fr.u_globe.x);
    moonsOld = vec4f(mix(moonsOld.xyz, ground * mix(1.0, old, fr.u_globe.x), there), 1.0 - (1.0 - moonsOld.w) * (1.0 - there));
  }
  beyond *= 1.0 - cover;
  star_ *= 1.0 - cover;
  // (The gas it draws off the sun: stream.wgsl.)
  if (holeIs > 0) {
    let gas: vec4f = holeStream_(holeIs, truly_, fr.u_sunway, holeWay, fr.u_seen.x, px);
    if (gas.w > 0.0) {
      let shows: f32 = bodiesLeave_(d, px) * (1.0 - ringed_) * (1.0 - planetOver);
      beyond = beyond * (1.0 - gas.w * shows) + fr.u_sun.xyz * gas.xyz * shows * limb_;
    }
  }
  // (What is seen of the suns, through the air already.)
  var sunny_: vec3f = vec3f(0.0);
  // The sun: its disc darker to its rim (limb darkening: Hestroffer and Magnan's), as bright as all its light over it; raised, pressed flat and
  // reddened by the air, the light's own way through it from wherever the eye is (rim.wgsl), hidden by a moon before it.
  if (fr.u_sun.w > 0.0) {
    // (From orbit it comes as a lens some six times as wide as high: there a pixel is several looks, one over another.)
    let e_: f32 = degrees(asin(clamp(d.y, -1.0, 1.0)));
    let rows_: f32 = degrees(0.7 * px);
    let looks_: i32 = rimLooks_(e_, d);
    // (Low from out there, none of it past the edge the world has as it looks; from the ground the land hides it.)
    let edge_: f32 = degrees(rimEdge_());
    let behind_: vec3f = beyond;
    var kept_: f32 = 0.0;
    for (var look_: i32 = 0; look_ < looks_; look_++) {
      beyond = vec3f(0.0);
      var keeps_: f32 = 1.0;
      let e: f32 = e_ + rows_ * ((f32(look_) + 0.5) / f32(looks_) - 0.5);
      let lifted: f32 = degrees(rimTurn_(e));
      let t: vec3f = normalize(vec3f(d.x, 0.0, d.z) * cos(radians(e - lifted)) / max(1e-6, length(d.xz)) + vec3f(0.0, sin(radians(e - lifted)), 0.0));
      let off: f32 = sunOff_(t, fr.u_sunway);
      let rs: f32 = sunWide_(fr.u_seen.x, px);
      // (Its other suns, each as bright as all its light over its disc, a point one over a pixel: one before the sun hides it where they meet, one behind it
      // is hidden.)
      let sunDisc: f32 = 1.0 - smoothstep(rs - px, rs + px, off);
      var before: f32 = 0.0;
      for (var i: i32 = 0; i < 2; i++) {
        if (i >= fr.u_sunCount) {
          break;
        }
        let rs2: f32 = max(fr.u_suns[i].w, 0.7 * px);
        let off2: f32 = sunOff_(t, fr.u_suns[i].xyz);
        // (As it truly is: suns.wgsl.)
        var its: vec4f = vec4f(0.0);
        if (holeIs == i + 1) {
          its = vec4f(hole_.light * suns_.sun[i + 1].disc.xyz / max(hole_.hides, 1e-4), hole_.hides);
        } else {
          its = sunDisc_(i + 1, t, fr.u_suns[i].xyz, off2, rs2, px);
        }
        let gas_ = sunThrown_(i + 1, t, fr.u_suns[i].xyz, rs2, px);
        let light_: vec3f = (its.xyz * its.w + sunCorona_(i + 1, t, fr.u_suns[i].xyz, off2, rs2, px)) * gas_.leaves + gas_.light + sunRain_(i + 1, t, fr.u_suns[i].xyz, rs2, px) + sunArches_(i + 1, t, fr.u_suns[i].xyz, off2, rs2, px) + sunDead_(i + 1, t, fr.u_suns[i].xyz, rs2, px);
        if (its.w > 0.0 || any(light_ > vec3f(0.0))) {
          let shows: f32 = select(1.0, 1.0 - sunDisc, fr.u_sunsLight[i].w > 0.5) * bodiesLeave_(t, px) * (1.0 - ringed_) * (1.0 - planetOver);
          keeps_ *= 1.0 - its.w * shows;
          beyond = beyond * (1.0 - its.w * shows) + fr.u_sun.xyz * fr.u_sunsLight[i].xyz * light_ * shows * limb_ / (3.1415927 * rs2 * rs2);
        }
        if (fr.u_sunsLight[i].w < 0.5) {
          before = max(before, its.w);
        }
      }
      var its: vec4f = vec4f(0.0);
      if (holeIs == 0 && hole_.met) {
        its = vec4f(hole_.light * suns_.sun[0].disc.xyz / max(hole_.hides, 1e-4), hole_.hides);
      } else {
        its = sunDisc_(0, t, fr.u_sunway, off, rs, px);
      }
      let gas_ = sunThrown_(0, t, fr.u_sunway, rs, px);
      let light_: vec3f = (its.xyz * its.w + sunCorona_(0, t, fr.u_sunway, off, rs, px)) * gas_.leaves + gas_.light + sunRain_(0, t, fr.u_sunway, rs, px) + sunArches_(0, t, fr.u_sunway, off, rs, px) + sunDead_(0, t, fr.u_sunway, rs, px);
      if (its.w > 0.0 || any(light_ > vec3f(0.0))) {
        let shows: f32 = bodiesLeave_(t, px) * (1.0 - ringed_) * (1.0 - before) * (1.0 - planetOver);
        keeps_ *= 1.0 - its.w * shows;
        beyond = beyond * (1.0 - its.w * shows) + fr.u_sun.xyz * fr.u_sun.w * light_ * shows * limb_ / (3.1415927 * rs * rs);
      }
      kept_ += keeps_ / f32(looks_);
      if (any(beyond > vec3f(0.0))) {
        sunny_ += beyond * rimLeaves_(e) * mix(1.0, clamp((e - edge_) * f32(looks_) / rows_ + 0.5, 0.0, 1.0), fr.u_globe.x) / f32(looks_);
      }
    }
    beyond = behind_ * kept_;
  }
  // (And the aurora, in front of them all, over the air: laid over all, seen through the air from under its floor.)
  var t3_: vec3f;
  if (fr.u_auroraOn.x > 0.0) {
    t3_ = look_u_aurora(v_at * 0.5 + 0.5, 0.0).xyz * fr.u_auroraOn.x;
  } else {
    t3_ = vec3f(0.0);
  }
  let aurora: vec3f = t3_;
  // (What is still in the sun over an eclipse's dusk: suns.wgsl.)
  moons = heldEach_(moons * fr.u_globe.z, suns_.glow.z, suns_.glow.w) / fr.u_globe.z;
  beyond += moons;
  // Seen through all of the air that way (as much as the sun's light comes down that way: the same air), with the sky's own light, as the eye takes them.
  var c: vec3f;
  // (Through the weather's fog and dust that way, up to where they thin out, their light with them: glsl.ts airAt, as the land.)
  let mist_: vec2f = mistAlong(1.0, 0.0) * vec2f(fr.u_mist.y, fr.u_mist.w) / max(d.y, 0.004);
  let veiled_: f32 = exp(-mist_.x - mist_.y);
  let mistLight_: vec3f = (fr.u_mistFog * mist_.x + fr.u_mistDust * mist_.y) / max(mist_.x + mist_.y, 1e-7) * (1.0 - veiled_);
  if (fr.u_skyHdr.x > 0.5) {
    let light_: vec3f = (heldPast_(fr.u_skyHdr.y * look_u_skyView(skyAt(normalize(up)), 0.0).xyz, suns_.glow.x, suns_.glow.y) + fr.u_globe.z * (through * beyond + sunny_)) * veiled_ + mistLight_;
    c = asSeen(light_);
    // (By day, or behind what is brighter, no star shows: its pixel is as the others.)
    let shows_: f32 = fr.u_stars * fr.u_globe.z * veiled_ * dot(star_.xyz * through, vec3f(1.0));
    star_.w *= select(0.0, 1.0, shows_ > 0.05 * dot(light_, vec3f(1.0)));
  } else {
    // (An old card: the sky as the eye sees it already, the bodies as they were drawn over it.)
    var body: vec4f = vec4f(shown(fr.u_globe.z * (beyond - moons + sunny_)), 0.0);
    body = vec4f(mix(body.xyz, moonsOld.xyz, moonsOld.w), moonsOld.w);
    c = 1.0 - (1.0 - min(body.xyz * mix(vec3f(dot(through, vec3f(0.2126, 0.7152, 0.0722))), through, 0.25), vec3f(1.0))) * (1.0 - skyAlong(normalize(up)));
    c = painted(mix(c, shown(mistLight_ / max(1.0 - veiled_, 1e-4)), 1.0 - veiled_));
  }
  // (No clouds in Play in 3D for now: the 2D game's, drawn into two pictures ahead and behind, taken out, the owner's request, 2026-12-11.)
  // (Its ball from space, till it is drawn as its system's other planets are, far out: space.ts HOME_DISC.)
  if (fr.u_globe.x > 0.0 && fr.u_globe.y < 199.0) {
    c = mix(c, rimOver_(asSeen(fr.u_globe.z * beyond), normalize(way), px) + asSeen(fr.u_globe.z * sunny_), fr.u_globe.x);
    let ground_: vec2f = meets(fr.u_frame[1], normalize(way), world_.globeUnder_ + min(fr.u_globe.y, 0.0));
    if (ground_.x <= ground_.y && ground_.x > 0.0) { star_.w = 0.0; }
  }
  if (fr.u_auroraOn.x > 0.0) {
    c += northernSeen_(fr.u_globe.z * aurora * mix(through * veiled_, vec3f(1.0), fr.u_auroraOn.y));
  }
  // (The sun's glare in the eye, over all: the last pass lays it, pass/tone.wgsl.)
  // (Where a star's point is the smoothing leaves the pixel as it is: `starOf_`, swift.wgsl.)
  // (And nothing there else, 0: how much a windshield laid over it covers is then read off it, `clearTo_`, clearing.wgsl.)
  o = vec4f(dithered(c), select(0.0, STAR_IS_, star_.w > 0.5));
}

var<private> o: vec4f;

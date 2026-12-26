//! uses: made/ring_paint

// The near ground painted from straight above, a tile of 512 points at a time, into the rings kept round whoever walks (draw/src/rings.rs).
var<private> gl_FragCoord: vec4f;

struct Kept { @location(0) colour: vec4f, @location(1) shape: vec4f, @location(2) more: vec4f }

@fragment
fn pixels(@builtin(position) at: vec4f) -> Kept {
  // (What `pack` laid for its tile is read by its place in that tile.)
  gl_FragCoord = vec4f(at.xy - 512.0 * floor(at.xy / 512.0), at.zw);
  // (A wide ring twice: as at one's feet, then as from afar; one loop, so that the paint is in the program once. What it sums anew each time begins again.)
  var kept: Kept;
  for (var j = 0; j < 2 + fr.u_zero; j++) {
    gFar_ = j == 1;
    iceInto_ = 0.0;
    fireGlow_ = vec3f(0.0);
    main_();
    if (gFar_) {
      let own = 2.0 * ring0.xyz * ring0.xyz;
      let grass = clamp(own * gGrass_, vec3f(0.0), vec3f(2.0));
      let far = sqrt(0.5 * grass);
      kept.colour.w = far.x;
      kept.shape = vec4f(ringGrassKept_(grass, own), far.yz);
      kept.more.y = max(kept.more.y, ring2.y);
    } else {
      kept = Kept(ring0, ring1, ring2);
      if (!ringWidth_(length(dpdx(v_at.xz)))) { break; }
    }
  }
  return kept;
}

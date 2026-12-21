//! uses: bound, tufts, made/pass_tufts_corners

// One tuft's numbers: which band it is of by its place in the run, which patch and which of the table's tufts by its place in its band.
@compute @workgroup_size(64)
fn work(@builtin(global_invocation_id) id: vec3u) {
  var n: u32 = id.x;
  var band: u32 = 3u;
  for (var b: u32 = 0u; b < 3u; b++) {
    let many: u32 = bands.count[b] * bands.each[b];
    if (n < many) {
      band = b;
      break;
    }
    n -= many;
  }
  if (band == 3u) { return; }
  let p: Patch = patchesOf[bands.first[band] + n / bands.each[band]];
  a_tuft = tuftTable[n % bands.each[band]];
  a_patch = p.corner;
  a_toGrid = p.toGrid;
  a_g0 = p.g[0];
  a_g1 = p.g[1];
  a_g2 = p.g[2];
  a_g3 = p.g[3];
  a_g4 = p.g[4];
  a_g5 = p.g[5];
  a_g6 = p.g[6];
  a_g7 = p.g[7];
  a_g8 = p.g[8];
  a_g9 = p.g[9];
  tf.u_far = 0.0;
  main_();
  tuftsOf[bands.from_[band] + n] = Tuft(t_root, t_form, t_tone, t_lie);
}

// One far card's numbers: of the cells to be worked out this frame, which by its place in the run (256 a cell at the most), which card of it.
@compute @workgroup_size(64)
fn far(@builtin(global_invocation_id) id: vec3u) {
  let cell: u32 = id.x / 256u;
  if (cell >= faring.cells) { return; }
  let its: vec2u = farWork[cell];
  let t: u32 = id.x % 256u;
  if (t >= its.y) { return; }
  let c: Card = cardsOf[its.x + t];
  // (Its card is laid on the grass's own chart: worked out where it is on the chart now, its chances by where it is on its own, as the near tufts'
  // (`u_unrolled`, world::moment `Under::grass`); kept on its own, and moved as it is drawn: cards_corners.wgsl.)
  a_far0 = vec4f(c.far0.xy - fr.u_unrolled, c.far0.zw);
  a_far1 = c.far1;
  tf.u_far = 1.0;
  main_();
  farTuftsOf[its.x + t] = Tuft(vec4f(t_root.x + fr.u_unrolled.x, t_root.y, t_root.z + fr.u_unrolled.y, t_root.w), t_form, t_tone, t_lie);
}

//! uses: beds, ranAt, topped

// Its top's depth in the frame's, once what is under it is read: what is laid over the view after (the clouds, the smoothing of its edges, the marks on the land) goes by the water one sees, not
// by its bed 40 m down.
@fragment
fn pixels(in: Topped) {
  let bed: Bed_ = bedAt_(in.rel.xz);
  let ran: Ran_ = ranAt_(in.laid.xy);
  if (!bed.is_ || bed.sunk * 255.0 < 0.5 || (bed.here < -1.0 && ran.keep >= 1.0)) { discard; }
  if (ran.keep < 1.0 && mix(ran.deep, bed.here + in.laid.z, ran.keep) < 0.004) { discard; }
}

//! uses: bound, horizon, made/pass_puffs

@fragment
fn pixels(in: PuffSeen) -> PuffOut {
  v_at = in.v_at;
  v_dome = in.v_dome;
  v_out = in.v_out;
  v_foam = in.v_foam;
  v_tuft = in.v_tuft;
  v_spike = in.v_spike;
  v_side = in.v_side;
  v_streaks = in.v_streaks;
  v_clumps = in.v_clumps;
  v_in_puffs = in.v_in;
  v_air_puffs = in.v_air;
  v_shine_puffs = in.v_shine;
  v_world = in.v_world;
  main_();
  return PuffOut(cover_puffs, o);
}

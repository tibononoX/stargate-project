//! uses: far_alone

// In the place of the land's colour, where a tile holds nothing but open sea (pass/sort.wgsl): the sea's own rules (`openSea`), lit as the planet's ground is
// (`litBy`), through the same air as the land's (made/pass_colour.wgsl's end, as it is there). Before, each of its pixels worked out all of its near land, then
// all of the planet's, and the sea was laid over both: 24 ms a frame over open sea, 2560 by 1440, for twice a view of hills (the speed pass, 2026-12-23).
// Or nothing but what the pages baked for afar hold whole: from orbit their pixels worked out the same near land, all of it hidden under them.
var<private> v_at: vec3f;

var<private> o: vec4f;


fn main_() { o = farAloneSeen_(); }

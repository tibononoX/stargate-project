//! Where `land_given` left the rules it made.
fn main() {
    println!("cargo::rustc-env=MADE={}", std::env::var("DEP_LAND_RULES_OUT").expect("land_given's"));
}

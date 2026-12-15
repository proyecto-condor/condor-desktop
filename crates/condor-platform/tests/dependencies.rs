//! The layer rule: the platform crate knows the operating system, not the rest of the app.
#![allow(clippy::unwrap_used)]

#[test]
fn depends_on_no_other_crate_of_the_app() {
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("condor-resolver"));
    assert!(!manifest.contains("condor-service"));
}
